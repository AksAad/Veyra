//! Local read-only status for the companion. No requests, executable paths or
//! free-form data cross this boundary. The handle dies with the publisher.
use std::{
    ptr::null_mut,
    sync::atomic::{AtomicU32, Ordering},
};
use windows_sys::{
    Win32::{
        Foundation::*,
        Security::{Authorization::*, *},
        System::Memory::*,
    },
    core::w,
};
const CHANNEL: *const u16 = w!("Local\\Veyra.ModuleStatus.v1");
const VERSION: u32 = 0x5602_0000;
pub struct Publisher {
    handle: HANDLE,
    view: MEMORY_MAPPED_VIEW_ADDRESS,
}
impl Publisher {
    pub fn create() -> Option<Self> {
        unsafe {
            let mut descriptor = null_mut();
            if ConvertStringSecurityDescriptorToSecurityDescriptorW(
                w!("D:P(A;;GA;;;OW)"),
                1,
                &mut descriptor,
                null_mut(),
            ) == 0
            {
                return None;
            }
            let sa = SECURITY_ATTRIBUTES {
                nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
                lpSecurityDescriptor: descriptor,
                bInheritHandle: 0,
            };
            let handle =
                CreateFileMappingW(INVALID_HANDLE_VALUE, &sa, PAGE_READWRITE, 0, 4, CHANNEL);
            let exists = GetLastError() == ERROR_ALREADY_EXISTS;
            LocalFree(descriptor);
            if handle.is_null() {
                return None;
            }
            // Refuse to publish into a pre-created mapping.
            if exists {
                CloseHandle(handle);
                return None;
            }
            let view = MapViewOfFile(handle, FILE_MAP_WRITE, 0, 0, 4);
            if view.Value.is_null() {
                CloseHandle(handle);
                return None;
            }
            Some(Self { handle, view })
        }
    }
    pub fn publish(&self, profile: usize, seconds: u64) {
        let value = VERSION | ((profile.min(4) as u32) << 14) | seconds.min(10800) as u32;
        unsafe { AtomicU32::from_ptr(self.view.Value.cast()).store(value, Ordering::Release) }
    }
}
impl Drop for Publisher {
    fn drop(&mut self) {
        unsafe {
            UnmapViewOfFile(self.view);
            CloseHandle(self.handle);
        }
    }
}
pub fn read() -> Option<(usize, u32)> {
    unsafe {
        let handle = OpenFileMappingW(FILE_MAP_READ, 0, CHANNEL);
        if handle.is_null() {
            return None;
        }
        let view = MapViewOfFile(handle, FILE_MAP_READ, 0, 0, 4);
        CloseHandle(handle);
        if view.Value.is_null() {
            return None;
        }
        // A single aligned 32-bit load is atomic on Windows x64.
        let word = view.Value.cast::<u32>().read_volatile();
        UnmapViewOfFile(view);
        decode(word)
    }
}
fn decode(word: u32) -> Option<(usize, u32)> {
    let profile = ((word >> 14) & 7) as usize;
    let time = word & 0x3fff;
    (word & 0xfffe_0000 == VERSION && profile < 5 && time <= 10800).then_some((profile, time))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_invalid() {
        assert!(decode(u32::MAX).is_none());
        assert!(decode(VERSION | 11000).is_none())
    }
    #[test]
    #[ignore = "Requires an isolated desktop without VEYRA"]
    fn shared_status() {
        let link = Publisher::create().unwrap();
        for i in 0..5 {
            link.publish(i, 900);
            assert_eq!(read(), Some((i, 900)));
        }
        assert!(Publisher::create().is_none());
        drop(link);
        assert!(read().is_none())
    }
}
