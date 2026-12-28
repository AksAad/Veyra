use super::*;
use veyra_renderer::Paint;
use windows_sys::Win32::Graphics::Gdi::{
    COLOR_HIGHLIGHT, COLOR_HIGHLIGHTTEXT, COLOR_WINDOW, COLOR_WINDOWTEXT, GetSysColor,
};

struct Palette {
    bg: u32,
    edge: u32,
    ink: u32,
    muted: u32,
    hover: u32,
    accent: u32,
    selected: u32,
}
impl Palette {
    fn new(state: &State) -> Self {
        let (light, _, hc) = state.system;
        if hc {
            let system = |key| {
                let c = unsafe { GetSysColor(key) };
                0xff000000 | ((c & 255) << 16) | (c & 0xff00) | (c >> 16)
            };
            return Self {
                bg: system(COLOR_WINDOW),
                edge: system(COLOR_WINDOWTEXT),
                ink: system(COLOR_WINDOWTEXT),
                muted: system(COLOR_WINDOWTEXT),
                hover: system(COLOR_HIGHLIGHT),
                accent: system(COLOR_WINDOWTEXT),
                selected: system(COLOR_HIGHLIGHTTEXT),
            };
        }
        let light = match state.prefs.theme {
            Theme::System => light,
            Theme::Dark => false,
            Theme::Light => true,
        };
        let mut p = if light {
            Self {
                bg: 0xfbfbfbfc,
                edge: 0x420e1621,
                ink: 0xff20232b,
                muted: 0xff5a606d,
                hover: 0xffe6eaef,
                accent: 0xff187364,
                selected: 0xff101b22,
            }
        } else {
            Self {
                bg: 0xf8202228,
                edge: 0x72b1b8c5,
                ink: 0xfff5f5f6,
                muted: 0xffb5bbc6,
                hover: 0xff383c44,
                accent: 0xff97e2c6,
                selected: 0xffffffff,
            }
        };
        if let Some(color) = state.prefs.color() {
            p.accent = color
        }
        p
    }
    fn island(&self, c: &Surface, [x, y, w, h]: [f32; 4], r: f32) {
        c.rect([x, y + 2., w, h], r, 0x20000000);
        c.rect([x, y, w, h], r, self.edge);
        c.rect([x + 1., y + 1., w - 2., h - 2.], r - 1., self.bg);
    }
}
impl Bar<'_> {
    pub(super) fn render(&mut self, s: &State) -> Result<(), &'static str> {
        self.hidden = os::fullscreen(self.screen);
        if self.hidden {
            unsafe {
                KillTimer(self.hwnd, 2);
                ShowWindow(self.hwnd, SW_HIDE);
            }
            return Ok(());
        }
        let r = self.screen.work;
        let scale = self.screen.scale;
        let available = ((r.right - r.left) as f32 / scale) as i32 - 12;
        let apps: Vec<_> = s
            .running
            .iter()
            .enumerate()
            .filter(|(_, (w, _))| s.prefs.primary_only || w.monitor == self.screen.id)
            .collect();
        let layout = Layout::new(available, s.prefs.memory, s.pins.len() + apps.len());
        let panel_h = match self.panel {
            Panel::Closed => 0,
            Panel::Home => 236,
            Panel::Quick => 318,
            Panel::Apps => 362,
        };
        let width = layout.width.max(if panel_h > 0 { 360 } else { 0 }) + 2;
        let height = 56 + panel_h;
        if self.surface.as_ref().is_none_or(|v| {
            v.dimensions()
                != (
                    (width as f32 * scale).ceil() as i32,
                    (height as f32 * scale).ceil() as i32,
                )
        }) {
            self.surface = Some(Surface::new(self.engine, width, height, scale)?);
        }
        let c = self.surface.as_ref().unwrap();
        c.clear();
        let (cx, cy) = c.dimensions();
        let x0 = r.left + (r.right - r.left - cx) / 2;
        let y0 = if s.prefs.top {
            r.top + (6. * scale) as i32
        } else {
            r.bottom - cy - (6. * scale) as i32
        };
        let y = if s.prefs.top { 4. } else { panel_h as f32 + 4. };
        let mut x = (width - layout.width) as f32 / 2.;
        let p = Palette::new(s);
        self.targets.clear();
        let mut anim = false;
        let now = Instant::now();
        let dt = now
            .duration_since(self.last)
            .as_secs_f32()
            .clamp(0.001, 0.016);
        self.last = now;
        let remaining = s.focus.remaining(now);
        let context = remaining
            .map(|n| format!("{:02}:{:02}", n / 60, n % 60))
            .unwrap_or_else(|| s.stats.date.clone());
        let app_width = 60. + 44. * layout.slots as f32;
        p.island(c, [x, y, app_width, 46.], 22.);
        let mut focus = |a: Action, b: [f32; 4]| {
            let selected = if self.keyboard {
                self.panel == Panel::Closed && self.selected == self.targets.len()
            } else {
                self.hover == Some(a)
            };
            self.targets.push((b, a));
            selected
        };
        for i in 0..=layout.slots as usize {
            let u = x + 8. + 44. * i as f32;
            let (action, icon, running) = if i == 0 {
                (Action::Apps, None, false)
            } else if i == layout.slots as usize && i < s.pins.len() + apps.len() {
                (Action::Overflow, None, false)
            } else if let Some(pin) = s.pins.get(i - 1) {
                (Action::Pin(i - 1), pin.icon.as_ref(), false)
            } else {
                let (j, (_, icon)) = apps[i - 1 - s.pins.len()];
                (Action::Switch(j), icon.as_ref(), true)
            };
            let hot = focus(action, [u, y, 44., 46.]);
            anim |= self.springs[i].update(
                if hot { 1. } else { 0. },
                dt,
                s.prefs.motion && s.system.1 && !s.system.2,
            );
            let lift = self.springs[i].value;
            if hot {
                c.rect([u + 3., y + 4., 38., 38.], 15., p.hover)
            }
            let size = 24. + lift * 3.;
            let mid = u + 22.;
            let center = y + 22. - lift;
            if i == 0 {
                for (dx, dy) in [(-10., -10.), (1.5, -10.), (-10., 1.5), (1.5, 1.5)] {
                    c.rect(
                        [mid + dx, center + dy, 8.5, 8.5],
                        if dx > 0. && dy < 0. { 4.25 } else { 2.5 },
                        if dx > 0. && dy < 0. {
                            p.accent
                        } else if hot {
                            p.selected
                        } else {
                            p.ink
                        },
                    );
                }
            } else if action == Action::Overflow {
                c.glyph(
                    [u, y, 44., 46.],
                    "\u{E712}",
                    18.,
                    if hot { p.selected } else { p.ink },
                )
            } else if let Some(ic) = icon {
                unsafe { c.icon(ic.raw(), mid - size / 2., center - size / 2., size) }
            } else {
                c.glyph([u, y, 44., 42.], "\u{E8A5}", 19., p.ink)
            }
            if running {
                c.rect([mid - 3., y + 38., 6., 3.], 1.5, p.accent)
            }
        }
        x += app_width + 8.;
        p.island(c, [x, y - 2., 132., 50.], 25.);
        let home = focus(Action::Home, [x, y - 2., 132., 50.]);
        if home {
            c.rect([x + 4., y + 2., 124., 42.], 21., p.hover)
        }
        c.glyph(
            [x + 10., y, 27., 46.],
            if remaining.is_some() {
                "\u{E916}"
            } else {
                "\u{E787}"
            },
            16.,
            p.accent,
        );
        c.text(
            [x + 34., y, 90., 46.],
            &context,
            Paint(13., if home { p.selected } else { p.ink }, true),
        );
        x += 140.;
        if layout.memory {
            p.island(c, [x, y, 104., 46.], 22.);
            let hot = focus(Action::Memory, [x, y, 104., 46.]);
            if hot {
                c.rect([x + 4., y + 4., 96., 38.], 19., p.hover)
            }
            let mem = s
                .stats
                .memory
                .map(|v| format!("{v}%"))
                .unwrap_or_else(|| "—".to_owned());
            c.text(
                [x + 8., y, 38., 46.],
                "RAM",
                Paint(11., if hot { p.selected } else { p.muted }, true),
            );
            c.text(
                [x + 44., y, 52., 46.],
                &mem,
                Paint(14., if hot { p.selected } else { p.ink }, true),
            );
            x += 112.;
        }
        let w = if layout.time { 168. } else { 80. };
        p.island(c, [x, y, w, 46.], 22.);
        let hot = focus(Action::Quick, [x, y, w, 46.]);
        if hot {
            c.rect([x + 4., y + 4., w - 8., 38.], 19., p.hover)
        }
        let ink = if hot { p.selected } else { p.ink };
        c.glyph(
            [x + 9., y, 30., 46.],
            if s.stats.online {
                "\u{E774}"
            } else {
                "\u{EB55}"
            },
            16.,
            ink,
        );
        if let Some(level) = s.stats.battery {
            c.text(
                [x + 35., y, 47., 46.],
                &format!("{level}%"),
                Paint(12., ink, true),
            )
        } else {
            c.glyph([x + 40., y, 30., 46.], "\u{E713}", 16., ink)
        }
        if layout.time {
            c.rect([x + 87., y + 14., 1., 18.], 0.5, p.edge);
            c.text([x + 90., y, 70., 46.], &s.stats.time, Paint(15., ink, true));
        }
        if self.panel != Panel::Closed {
            let start = self.targets.len();
            let px = (width as f32 - 356.) / 2.;
            let py = if s.prefs.top { 58. } else { 2. };
            p.island(c, [px, py, 356., panel_h as f32 - 10.], 22.);
            let mut row = |idx: usize,
                           dy: f32,
                           action: Action,
                           glyph: &str,
                           label: &str,
                           icon: Option<&os::Icon>| {
                let b = [px + 12., py + dy, 332., 40.];
                self.targets.push((b, action));
                let hot = if self.keyboard {
                    self.selected == idx
                } else {
                    self.hover == Some(action)
                };
                if hot {
                    c.rect(b, 11., p.hover)
                }
                let ink = if hot { p.selected } else { p.ink };
                if let Some(ic) = icon {
                    unsafe { c.icon(ic.raw(), px + 25., py + dy + 9., 22.) }
                } else {
                    c.glyph(
                        [px + 16., py + dy, 40., 40.],
                        glyph,
                        16.,
                        if hot { ink } else { p.muted },
                    )
                }
                c.text(
                    [px + 60., py + dy, 246., 40.],
                    label,
                    Paint(14., ink, false),
                );
                if hot {
                    c.glyph([px + 304., py + dy, 32., 40.], "\u{E974}", 13., ink)
                }
            };
            match self.panel {
                Panel::Home => {
                    c.text(
                        [px + 17., py + 11., 172., 56.],
                        &s.stats.time,
                        Paint(32., p.ink, false),
                    );
                    c.text(
                        [px + 204., py + 14., 138., 52.],
                        &s.stats.date,
                        Paint(15., p.muted, true),
                    );
                    c.rect([px + 22., py + 70., 312., 1.], 0.5, p.edge);
                    let timer = if remaining.is_some() {
                        format!("End focus   ·   {context}")
                    } else {
                        format!("Start focus   ·   {} min", s.prefs.focus_minutes)
                    };
                    row(0, 84., Action::Focus, "\u{E916}", &timer, None);
                    row(
                        1,
                        128.,
                        Action::Customize,
                        "\u{E713}",
                        "Customize bar",
                        None,
                    );
                    row(2, 172., Action::Quit, "\u{E8BB}", "Quit Veyra", None);
                }
                Panel::Quick => {
                    c.text(
                        [px + 20., py + 8., 312., 48.],
                        "Windows settings",
                        Paint(18., p.ink, false),
                    );
                    for (i, (glyph, name, _)) in QUICK.iter().enumerate() {
                        row(
                            i,
                            54. + 40. * i as f32,
                            Action::Setting(i),
                            glyph,
                            name,
                            None,
                        );
                    }
                }
                Panel::Apps => {
                    c.glyph([px + 15., py + 11., 42., 42.], "\u{E721}", 17., p.muted);
                    c.text(
                        [px + 60., py + 11., 268., 42.],
                        if s.query.is_empty() {
                            "Search Start shortcuts"
                        } else {
                            &s.query
                        },
                        Paint(16., if s.query.is_empty() { p.muted } else { p.ink }, false),
                    );
                    c.rect([px + 22., py + 57., 312., 1.], 0.5, p.edge);
                    for (i, a) in s.results.iter().enumerate() {
                        row(
                            i,
                            68. + 40. * i as f32,
                            Action::Launch(i),
                            "\u{E8A5}",
                            &a.name,
                            a.icon.as_ref(),
                        );
                    }
                    if s.results.is_empty() {
                        c.text(
                            [px + 12., py + 92., 332., 60.],
                            if s.loading {
                                "Reading shortcuts…"
                            } else if s.safe {
                                "Search is off in safe mode"
                            } else {
                                "No matching shortcuts"
                            },
                            Paint(14., p.muted, true),
                        );
                    } else {
                        c.text(
                            [px + 12., py + 310., 332., 32.],
                            "PgUp / PgDn   ·   Right-click to pin",
                            Paint(12., p.muted, true),
                        );
                    }
                }
                _ => {}
            }
            self.targets.rotate_left(start);
        }
        unsafe {
            if anim {
                SetTimer(self.hwnd, 2, 15, None);
            } else {
                KillTimer(self.hwnd, 2);
            }
            if !c.present(self.hwnd, x0, y0) {
                return Err("Could not present the taskbar");
            }
            if IsWindowVisible(self.hwnd) == 0 {
                ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
            }
        }
        Ok(())
    }
}
