use super::*;
use std::time::Instant;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Playback,
};
use windows::Win32::{
    Media::Audio::{Endpoints::IAudioEndpointVolume, *},
    System::Com::{CLSCTX_ALL, CoCreateInstance},
    UI::Shell::{IVirtualDesktopManager, VirtualDesktopManager},
};
use windows_sys::Win32::{
    Devices::Display::*,
    NetworkManagement::IpHelper::*,
    Security::Cryptography::*,
    Storage::FileSystem::GetDiskFreeSpaceExW,
    System::{DataExchange::*, Memory::*},
};

pub fn protect(bytes: &[u8], encrypt: bool) -> std::io::Result<Vec<u8>> {
    if bytes.is_empty() || bytes.len() > 4_194_304 {
        return Err(std::io::ErrorKind::InvalidData.into());
    }
    unsafe {
        let input = CRYPT_INTEGER_BLOB {
            cbData: bytes.len() as u32,
            pbData: bytes.as_ptr().cast_mut(),
        };
        let mut output = CRYPT_INTEGER_BLOB::default();
        let ok = if encrypt {
            CryptProtectData(
                &input,
                null(),
                null(),
                null(),
                null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )
        } else {
            CryptUnprotectData(
                &input,
                null_mut(),
                null(),
                null(),
                null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )
        };
        if ok == 0 {
            return Err(std::io::Error::last_os_error());
        }
        let value = std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec();
        LocalFree(output.pbData.cast());
        Ok(value)
    }
}
struct Clipboard;
impl Drop for Clipboard {
    fn drop(&mut self) {
        unsafe {
            CloseClipboard();
        }
    }
}
pub enum ClipboardItem {
    Text(String),
    Files(Vec<String>),
    Image(Vec<u8>, bool, u32, u32),
}
pub fn read_clipboard(automatic: bool) -> Option<ClipboardItem> {
    unsafe {
        if OpenClipboard(null_mut()) == 0 {
            return None;
        }
        let _lock = Clipboard;
        let owner = GetClipboardOwner();
        if !owner.is_null() {
            let mut pid = 0;
            GetWindowThreadProcessId(owner, &mut pid);
            if automatic && pid == std::process::id() {
                return None;
            }
            if let Some(path) = process_image(pid) {
                let name = path.file_name()?.to_string_lossy().to_lowercase();
                if [
                    "1password",
                    "bitwarden",
                    "keepass",
                    "lastpass",
                    "dashlane",
                    "protonpass",
                    "enpass",
                    "nordpass",
                ]
                .iter()
                .any(|k| name.contains(k))
                {
                    return None;
                }
            }
        }
        for key in [
            w!("ExcludeClipboardContentFromMonitorProcessing"),
            w!("CanIncludeInClipboardHistory"),
            w!("CanUploadToCloudClipboard"),
            w!("Clipboard Viewer Ignore"),
            w!("Clipboard History Exclusion"),
            w!("org.nspasteboard.ConcealedType"),
        ] {
            if IsClipboardFormatAvailable(RegisterClipboardFormatW(key)) != 0 {
                return None;
            }
        }
        if IsClipboardFormatAvailable(15) != 0 {
            let h = GetClipboardData(15);
            if h.is_null() {
                return None;
            }
            let n = DragQueryFileW(h, u32::MAX, null_mut(), 0);
            if !(1..=32).contains(&n) {
                return None;
            }
            let mut files = Vec::new();
            for i in 0..n {
                let size = DragQueryFileW(h, i, null_mut(), 0);
                if !(1..=4096).contains(&size) {
                    return None;
                }
                let mut path = vec![0; size as usize + 1];
                if DragQueryFileW(h, i, path.as_mut_ptr(), size + 1) != size {
                    return None;
                }
                files.push(String::from_utf16(&path[..size as usize]).ok()?);
            }
            return Some(ClipboardItem::Files(files));
        }
        if IsClipboardFormatAvailable(13) != 0 {
            let raw = clipboard_bytes(13, 16386)?;
            let units = raw
                .as_chunks::<2>()
                .0
                .iter()
                .map(|v| u16::from_le_bytes([v[0], v[1]]))
                .take_while(|v| *v != 0)
                .collect::<Vec<_>>();
            let text = String::from_utf16(&units).ok()?;
            let digits = text.trim().chars().filter(|ch| ch.is_ascii_digit()).count();
            if automatic
                && (4..=8).contains(&digits)
                && text
                    .trim()
                    .chars()
                    .all(|c| c.is_ascii_digit() || c == ' ' || c == '-')
            {
                return None;
            }
            return Some(ClipboardItem::Text(text));
        }
        let png = RegisterClipboardFormatW(w!("PNG"));
        for format in [png, 8] {
            if format == 0 || IsClipboardFormatAvailable(format) == 0 {
                continue;
            }
            if let Some(bytes) = clipboard_bytes(format, 8 * 1024 * 1024)
                && let Some((x, y)) = image_size(&bytes, format == png)
            {
                return Some(ClipboardItem::Image(bytes, format == png, x, y));
            }
        }
        None
    }
}
fn image_size(bytes: &[u8], png: bool) -> Option<(u32, u32)> {
    let read = |i| bytes.get(i..i + 4)?.try_into().ok();
    let (width, height) = if png {
        if !bytes.starts_with(b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR") {
            return None;
        }
        (u32::from_be_bytes(read(16)?), u32::from_be_bytes(read(20)?))
    } else {
        let offset = u32::from_le_bytes(read(0)?);
        let width = u32::from_le_bytes(read(4)?);
        let height = i32::from_le_bytes(read(8)?).unsigned_abs();
        let bits = u16::from_le_bytes(bytes.get(14..16)?.try_into().ok()?);
        if !(40..=124).contains(&offset)
            || !matches!(bits, 24 | 32)
            || u32::from_le_bytes(read(16)?) != 0
        {
            return None;
        }
        let row = (width as usize * bits as usize).div_ceil(32) * 4;
        if row
            .checked_mul(height as usize)?
            .checked_add(offset as usize)?
            > bytes.len()
        {
            return None;
        }
        (width, height)
    };
    (width > 0 && height > 0 && width as u64 * height as u64 <= 32_000_000)
        .then_some((width, height))
}
unsafe fn clipboard_bytes(format: u32, max: usize) -> Option<Vec<u8>> {
    unsafe {
        let h = GetClipboardData(format);
        if h.is_null() {
            return None;
        }
        let len = GlobalSize(h);
        if !(1..=max).contains(&len) {
            return None;
        }
        let ptr = GlobalLock(h);
        if ptr.is_null() {
            return None;
        }
        let bytes = std::slice::from_raw_parts(ptr.cast::<u8>(), len).to_vec();
        GlobalUnlock(h);
        Some(bytes)
    }
}
/// # Safety
/// The handle must refer to a live window on the calling thread.
pub unsafe fn copy_files(owner: HWND, files: &[String]) -> bool {
    // CF_HDROP stores a DROPFILES header followed by a double-NUL terminated UTF-16 list.
    let mut buf = vec![0u8; 20];
    buf[0] = 20;
    buf[16] = 1;
    for file in files {
        if file.contains('\0') || file.is_empty() {
            return false;
        }
        for unit in wide(file) {
            buf.extend_from_slice(&unit.to_le_bytes())
        }
    }
    buf.extend_from_slice(&[0, 0]);
    unsafe { copy_format(owner, 15, &buf) }
}
/// # Safety
/// The handle must refer to a live window on the calling thread.
pub unsafe fn copy_image(owner: HWND, data: &[u8], png: bool) -> bool {
    if image_size(data, png).is_none() {
        return false;
    }
    unsafe {
        let format = if png {
            RegisterClipboardFormatW(w!("PNG"))
        } else {
            8
        };
        format != 0 && copy_format(owner, format, data)
    }
}
/// # Safety
/// The handle must refer to a live window on the calling thread.
pub unsafe fn copy_text(owner: HWND, text: &str) -> bool {
    let bytes = wide(text)
        .into_iter()
        .flat_map(u16::to_le_bytes)
        .collect::<Vec<_>>();
    unsafe { copy_format(owner, 13, &bytes) }
}
unsafe fn copy_format(owner: HWND, format: u32, data: &[u8]) -> bool {
    unsafe {
        if OpenClipboard(owner) == 0 {
            return false;
        }
        let _guard = Clipboard;
        let h = GlobalAlloc(GMEM_MOVEABLE, data.len());
        if h.is_null() {
            return false;
        }
        let p = GlobalLock(h);
        if p.is_null() {
            GlobalFree(h);
            return false;
        }
        std::ptr::copy_nonoverlapping(data.as_ptr(), p.cast(), data.len());
        GlobalUnlock(h);
        if EmptyClipboard() == 0 || SetClipboardData(format, h).is_null() {
            GlobalFree(h);
            return false;
        }
        true
    }
}
#[derive(Default)]
pub struct Metrics {
    pub cpu: Vec<u32>,
    last: Option<(u64, u64)>,
    pub ram_used: f64,
    pub ram_total: f64,
    pub disk: Option<(f64, f64)>,
    pub network: Vec<(String, u64, u64)>,
    pub rates: Option<(f64, f64)>,
    at: Option<Instant>,
}
impl Metrics {
    pub fn sample(&mut self) {
        unsafe {
            let (mut idle, mut kernel, mut user) = (
                FILETIME::default(),
                FILETIME::default(),
                FILETIME::default(),
            );
            let ticks = |t: FILETIME| ((t.dwHighDateTime as u64) << 32) + t.dwLowDateTime as u64;
            if GetSystemTimes(&mut idle, &mut kernel, &mut user) != 0 {
                let total = ticks(kernel) + ticks(user);
                let idle = ticks(idle);
                if let Some((i, t)) = self.last.replace((idle, total))
                    && total > t
                {
                    let busy = (total - t).saturating_sub(idle.saturating_sub(i));
                    self.cpu.push((100 * busy / (total - t)) as u32);
                    if self.cpu.len() > 40 {
                        self.cpu.remove(0);
                    }
                }
            }
            let gb = 1073741824.;
            let mut mem = MEMORYSTATUSEX {
                dwLength: size_of::<MEMORYSTATUSEX>() as u32,
                ..Default::default()
            };
            if GlobalMemoryStatusEx(&mut mem) != 0 {
                self.ram_used = (mem.ullTotalPhys - mem.ullAvailPhys) as f64 / gb;
                self.ram_total = mem.ullTotalPhys as f64 / gb;
            }
            let (mut free, mut total) = (0, 0);
            self.disk = (GetDiskFreeSpaceExW(
                wide(builtin("explorer.exe").parent().unwrap()).as_ptr(),
                &mut free,
                &mut total,
                null_mut(),
            ) != 0
                && total > 0)
                .then_some((free as f64 / gb, total as f64 / gb));
            let mut table = null_mut();
            if GetIfTable2(&mut table) == 0 {
                let entries = std::slice::from_raw_parts(
                    (*table).Table.as_ptr(),
                    (*table).NumEntries as usize,
                );
                let mut next = vec![];
                let mut rates = None;
                for row in entries.iter().filter(|v| v.OperStatus == 1 && v.Type != 24) {
                    let alias = String::from_utf16_lossy(
                        &row.Alias[..row.Alias.iter().position(|v| *v == 0).unwrap_or(257)],
                    );
                    if let Some((_, down, up)) = self.network.iter().find(|(a, _, _)| a == &alias)
                        && let Some(at) = self.at
                    {
                        let dt = at.elapsed().as_secs_f64().max(0.001);
                        let (rx, tx) = rates.get_or_insert((0., 0.));
                        *rx += row.InOctets.saturating_sub(*down) as f64 / dt;
                        *tx += row.OutOctets.saturating_sub(*up) as f64 / dt;
                    }
                    next.push((alias, row.InOctets, row.OutOctets));
                }
                FreeMibTable(table.cast());
                self.network = next;
                self.rates = rates;
                self.at = Some(Instant::now());
            }
        }
    }
}
pub fn current_desktop(windows: &mut Vec<Window>) {
    unsafe {
        if let Ok(manager) =
            CoCreateInstance::<_, IVirtualDesktopManager>(&VirtualDesktopManager, None, CLSCTX_ALL)
        {
            windows.retain(|w| {
                manager
                    .IsWindowOnCurrentVirtualDesktop(windows::Win32::Foundation::HWND(w.handle))
                    .map(|b| b.as_bool())
                    .unwrap_or(true)
            });
        }
    }
}
pub fn brightness(display: usize, set: Option<u32>) -> Option<u32> {
    use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};
    let displays = screens();
    let screen = displays.iter().find(|s| s.id as usize == display)?;
    if displays.len() == 1 && unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok() {
        let level = internal::brightness(set);
        unsafe { CoUninitialize() };
        if level.is_some() {
            return level;
        }
    }
    physical(*screen, set)
}
fn physical(screen: Screen, set: Option<u32>) -> Option<u32> {
    unsafe {
        let mut count = 0;
        if GetNumberOfPhysicalMonitorsFromHMONITOR(screen.id, &mut count) == 0 || count != 1 {
            return None;
        }
        let mut dev = PHYSICAL_MONITOR::default();
        if GetPhysicalMonitorsFromHMONITOR(screen.id, 1, &mut dev) == 0 {
            return None;
        }
        let (mut low, mut value, mut high) = (0, 0, 0);
        let result = if GetMonitorBrightness(dev.hPhysicalMonitor, &mut low, &mut value, &mut high)
            != 0
            && high > low
        {
            if let Some(percentage) = set {
                value = low + (((high - low) as u64 * percentage.min(100) as u64) / 100) as u32;
                if SetMonitorBrightness(dev.hPhysicalMonitor, value) == 0 {
                    DestroyPhysicalMonitor(dev.hPhysicalMonitor);
                    return None;
                }
            }
            Some(((value.saturating_sub(low) as u64 * 100) / (high - low) as u64).min(100) as u32)
        } else {
            None
        };
        DestroyPhysicalMonitor(dev.hPhysicalMonitor);
        result
    }
}
pub fn volume(set: Option<u32>) -> Option<u32> {
    unsafe {
        let device: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
        let speakers = device.GetDefaultAudioEndpoint(eRender, eMultimedia).ok()?;
        let audio: IAudioEndpointVolume = speakers.Activate(CLSCTX_ALL, None).ok()?;
        if let Some(v) = set {
            audio
                .SetMasterVolumeLevelScalar(v.min(100) as f32 / 100., null())
                .ok()?;
        }
        Some((audio.GetMasterVolumeLevelScalar().ok()? * 100.).round() as u32)
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Transport {
    Read,
    Previous,
    Toggle,
    Next,
    Seek(u32),
}
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Track {
    pub title: String,
    pub artist: String,
    pub playing: bool,
    pub pos: i64,
    pub duration: i64,
    pub prev: bool,
    pub next: bool,
    pub toggle: bool,
    pub seek: bool,
}
pub fn media(command: Transport) -> Option<Track> {
    use windows::Win32::System::WinRT::*;
    unsafe { RoInitialize(RO_INIT_MULTITHREADED).ok()? };
    struct Apartment;
    impl Drop for Apartment {
        fn drop(&mut self) {
            unsafe { RoUninitialize() }
        }
    }
    let _apt = Apartment;
    let manager = Manager::RequestAsync().ok()?.join().ok()?;
    let player = manager.GetCurrentSession().ok()?;
    let timeline = player.GetTimelineProperties().ok()?;
    let start = timeline.StartTime().ok()?.Duration;
    let length = timeline.EndTime().ok()?.Duration.saturating_sub(start);
    let change = match command {
        Transport::Previous => Some(player.TrySkipPreviousAsync()),
        Transport::Next => Some(player.TrySkipNextAsync()),
        Transport::Toggle => Some(player.TryTogglePlayPauseAsync()),
        Transport::Seek(percent) => Some(player.TryChangePlaybackPositionAsync(
            start.saturating_add((length / 100).saturating_mul(percent.min(100) as i64)),
        )),
        Transport::Read => None,
    };
    if let Some(op) = change
        && !op.ok()?.join().ok()?
    {
        log("Media action unavailable")
    }
    let info = player.GetPlaybackInfo().ok()?;
    let controls = info.Controls().ok()?;
    let tags = player.TryGetMediaPropertiesAsync().ok()?.join().ok()?;
    Some(Track {
        title: tags.Title().ok()?.to_string_lossy(),
        artist: tags.Artist().ok()?.to_string_lossy(),
        playing: info.PlaybackStatus().ok()? == Playback::Playing,
        pos: timeline.Position().ok()?.Duration.saturating_sub(start) / 10000000,
        duration: length / 10000000,
        prev: controls.IsPreviousEnabled().unwrap_or(false),
        next: controls.IsNextEnabled().unwrap_or(false),
        toggle: controls.IsPlayPauseToggleEnabled().unwrap_or(false),
        seek: controls.IsPlaybackPositionEnabled().unwrap_or(false),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn encryption_round_trip() {
        let data = b"private";
        let encrypted = protect(data, true).unwrap();
        assert_ne!(encrypted, data);
        assert_eq!(protect(&encrypted, false).unwrap(), data);
        assert!(protect(&[], false).is_err())
    }
    #[test]
    fn resources() {
        let mut m = Metrics::default();
        m.sample();
        assert!(m.ram_total > 0. && m.ram_used <= m.ram_total);
        assert!(m.disk.is_some());
    }
}
