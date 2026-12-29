use super::*;
use windows_sys::Win32::System::DataExchange::*;
impl State {
    pub(super) fn listen(&mut self, window: HWND) {
        if self.safe {
            self.notice = "History is unavailable in safe mode".into();
            return;
        }
        unsafe {
            if self.watching {
                RemoveClipboardFormatListener(window);
                self.watching = false;
            } else {
                self.sequence = GetClipboardSequenceNumber();
                self.watching = AddClipboardFormatListener(window) != 0;
                if !self.watching {
                    self.notice = "History unavailable".into()
                }
            }
        }
    }
    pub(super) fn capture(&mut self, auto: bool) -> bool {
        if auto {
            if !self.watching {
                return false;
            }
            let current = unsafe { GetClipboardSequenceNumber() };
            if current == self.sequence {
                return false;
            }
            self.sequence = current;
        }
        let Some(item) = os::read_clipboard(auto) else {
            return false;
        };
        let mut clip = veyra_core::Clip::default();
        match item {
            os::ClipboardItem::Text(text) => {
                clip.text = text;
                clip.saved = !auto
            }
            os::ClipboardItem::Files(files) => {
                clip.text = std::path::Path::new(&files[0])
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned();
                if files.len() > 1 {
                    clip.text.push_str(&format!("  +{}", files.len() - 1))
                }
                clip.files = files;
                clip.saved = !auto;
            }
            os::ClipboardItem::Image(bytes, png, x, y) => {
                clip.text = format!(
                    "{}   ·   {x} × {y}   ·   {} KB",
                    if png { "PNG" } else { "Bitmap" },
                    bytes.len().div_ceil(1024)
                );
                clip.image = bytes;
                clip.png = png;
            }
        }
        if !self.journal.capture(clip, self.prefs.history_limit) {
            return false;
        }
        if !auto {
            self.store()
        }
        self.scroll = 0;
        true
    }
    pub(super) fn filtered(&self) -> impl Iterator<Item = (usize, &veyra_core::Clip)> {
        let q = if self.input == Input::Filter {
            self.draft.trim().to_lowercase()
        } else {
            String::new()
        };
        self.journal
            .clips
            .iter()
            .enumerate()
            .filter(move |(_, c)| c.matches(self.kind, &q))
    }
    pub(super) fn copy_item(&self, h: HWND, index: usize) -> bool {
        let Some(c) = self.journal.clips.get(index) else {
            return false;
        };
        unsafe {
            if !c.image.is_empty() {
                os::copy_image(h, &c.image, c.png)
            } else if !c.files.is_empty() {
                os::copy_files(h, &c.files)
            } else {
                os::copy_text(h, &c.text)
            }
        }
    }
}
