use super::*;
use veyra_core::Popup;
use veyra_renderer::Paint;
use windows_sys::Win32::Graphics::Gdi::{
    COLOR_HIGHLIGHT, COLOR_HIGHLIGHTTEXT, COLOR_WINDOW, COLOR_WINDOWTEXT, GetSysColor,
};
type Box2 = [f32; 4];
type Color = u32;
#[derive(Clone, Copy)]
struct Palette {
    base: Color,
    end: Color,
    edge: Color,
    ink: Color,
    secondary: Color,
    fade: Color,
    hot: Color,
    accent: Color,
    contrast: Color,
}
impl Palette {
    fn new(s: &State) -> Self {
        let (light, _, hc) = s.system;
        if hc {
            let color = |key| {
                let c = unsafe { GetSysColor(key) };
                0xff000000 | ((c & 255) << 16) | (c & 0xff00) | (c >> 16)
            };
            return Self {
                base: color(COLOR_WINDOW),
                end: color(COLOR_WINDOW),
                edge: color(COLOR_WINDOWTEXT),
                ink: color(COLOR_WINDOWTEXT),
                secondary: color(COLOR_WINDOWTEXT),
                fade: color(COLOR_WINDOW),
                hot: color(COLOR_HIGHLIGHT),
                accent: color(COLOR_HIGHLIGHT),
                contrast: color(COLOR_HIGHLIGHTTEXT),
            };
        }
        let light = match s.prefs.theme {
            Theme::System => light,
            Theme::Dark => false,
            Theme::Light => true,
        };
        let mut p = if light {
            Self {
                base: 0xf4f7f1f4,
                end: 0xf0dfdfee,
                edge: 0xd8ffffff,
                ink: 0xff191822,
                secondary: 0xff555462,
                fade: 0x65ffffff,
                hot: 0xbfffffff,
                accent: 0xff7759e9,
                contrast: 0xffffffff,
            }
        } else {
            Self {
                base: 0xec171922,
                end: 0xeb0a101b,
                edge: 0x71f4f5ff,
                ink: 0xfff7f5ff,
                secondary: 0xffc3c1d0,
                fade: 0x15ffffff,
                hot: 0x2effffff,
                accent: 0xff9180ff,
                contrast: 0xff10111c,
            }
        };
        if let Some(a) = s.prefs.color() {
            p.accent = a
        }
        p
    }
}
struct Ui<'a, 'e> {
    c: &'a Surface<'e>,
    p: Palette,
    s: &'a State,
    keys: bool,
    selected: usize,
    hover: Option<Action>,
    hits: Vec<(Box2, Action)>,
    origin: [f32; 3],
}
impl Ui<'_, '_> {
    fn move_to(&mut self, x: f32, y: f32, k: f32) {
        self.origin = [x, y, k];
        self.c.transform(x, y, k)
    }
    fn shell(&self, b: Box2, r: f32) {
        let [x, y, w, h] = b;
        for j in (1..=6).rev() {
            let v = j as f32 * 1.35;
            self.c.rect(
                [x - v, y - v + 2., w + 2. * v, h + 2. * v],
                r + v,
                0x09060917,
            )
        }
        self.c
            .gradient(b, r, self.p.edge, (self.p.edge & 0x00ffffff) | 0x2c000000);
        self.c.glass_fill(
            [x + 0.8, y + 0.8, w - 1.6, h - 1.6],
            r - 0.8,
            self.p.base,
            self.p.end,
        );
    }
    fn text(&self, b: Box2, s: &str, n: f32, color: Color) {
        self.c.text(b, s, Paint(n, color, false))
    }
    fn strong(&self, b: Box2, s: &str, n: f32, color: Color) {
        self.c.strong(b, s, Paint(n, color, false))
    }
    fn center(&self, b: Box2, s: &str, n: f32, color: Color) {
        self.c.text(b, s, Paint(n, color, true))
    }
    fn glyph(&self, b: Box2, s: &str, n: f32, color: Color) {
        self.c.glyph(b, s, n, color)
    }
    fn hit(&mut self, b: Box2, a: Action) -> bool {
        let [x, y, k] = self.origin;
        let hot = if self.keys {
            self.selected == self.hits.len()
        } else {
            self.hover == Some(a)
        };
        self.hits
            .push(([x + b[0] * k, y + b[1] * k, b[2] * k, b[3] * k], a));
        hot
    }
    fn button(&mut self, b: Box2, a: Action, glyph: &str) {
        let hot = self.hit(b, a);
        if hot {
            self.c.rect(b, 10., self.p.hot)
        }
        self.glyph(b, glyph, 16., self.p.ink)
    }
    fn ring(&self, x: f32, y: f32, value: f32, icon: &str, tint: Color) {
        self.c.arc([x, y, 22.], 1., 2., self.p.hot);
        self.c.arc([x, y, 22.], value, 2., tint);
        self.glyph([x, y, 22., 22.], icon, 11., self.p.ink)
    }
    fn app(&self, b: Box2, app: &App, size: f32) {
        let [x, y, w, h] = b;
        if let Some(ic) = &app.icon {
            unsafe {
                self.c
                    .icon(ic.raw(), x + (w - size) / 2., y + (h - size) / 2., size)
            }
        } else {
            self.glyph(b, "\u{E8A5}", size * 0.72, self.p.ink)
        }
    }
    fn chart(&self, [x, y, w, h]: Box2) {
        let v = &self.s.metrics.cpu;
        let line: Vec<_> = v
            .iter()
            .enumerate()
            .map(|(i, n)| {
                [
                    x + i as f32 * w / (v.len().max(2) - 1) as f32,
                    y + h * (1. - *n as f32 / 100.),
                ]
            })
            .collect();
        if line.len() > 1 {
            self.c.stroke(&line, 1.6, self.p.accent)
        }
    }
    fn bar(
        &mut self,
        layout: Layout,
        apps: &[dock::Slot],
        springs: &mut [Spring; 10],
        dt: f32,
    ) -> bool {
        let s = self.s;
        let c = self.c;
        let p = self.p;
        let mut x = 0.;
        let mut anim = false;
        if layout.tasks {
            let hot = self.hit([x, 0., 124., 40.], Action::Open(Panel::Profiles));
            self.glyph(
                [x + 3., 0., 31., 40.],
                ["\u{E77B}", "\u{E943}", "\u{E821}", "\u{E82D}", "\u{E7FC}"][s.profiles.current],
                15.,
                if hot { p.accent } else { p.secondary },
            );
            self.strong(
                [x + 32., 0., 72., 40.],
                profiles::NAMES[s.profiles.current],
                12.,
                p.ink,
            );
            self.glyph([x + 96., 0., 24., 40.], "\u{E70D}", 10., p.secondary);
            x += 132.;
        }
        if layout.disk {
            self.hit([x, 0., 128., 40.], Action::Open(Panel::System));
            if let Some((free, total)) = s.metrics.disk {
                self.ring(
                    x + 10.,
                    9.,
                    (1. - free / total) as f32,
                    "\u{EDA2}",
                    p.accent,
                );
                self.center(
                    [x + 35., 0., 88., 40.],
                    &format!("{free:.0} GB free"),
                    11.,
                    p.ink,
                );
            } else {
                self.glyph([x, 0., 128., 40.], "\u{EDA2}", 16., p.ink)
            }
            x += 136.;
        }
        if layout.memory {
            self.hit([x, 0., 132., 40.], Action::Open(Panel::System));
            self.ring(
                x + 11.,
                9.,
                s.stats.memory.unwrap_or(0) as f32 / 100.,
                "\u{E950}",
                0xffedac5e,
            );
            let text = s
                .stats
                .memory
                .map_or_else(|| "—".into(), |v| format!("{v}%"));
            self.center([x + 35., 0., 39., 40.], &text, 12., p.ink);
            self.center(
                [x + 73., 0., 54., 40.],
                &format!("{:.1} GB", s.metrics.ram_used),
                10.,
                p.secondary,
            );
            x += 140.;
        }
        if layout.cpu {
            self.hit([x, 0., 134., 40.], Action::Open(Panel::System));
            self.glyph([x + 4., 0., 28., 40.], "\u{EEA1}", 15., p.secondary);
            self.center(
                [x + 28., 0., 41., 40.],
                &s.metrics
                    .cpu
                    .last()
                    .map_or_else(|| "—".into(), |n| format!("{n}%")),
                12.,
                p.ink,
            );
            self.chart([x + 72., 11., 49., 18.]);
            x += 142.;
        }
        if layout.network {
            self.hit([x, 0., 168., 40.], Action::Open(Panel::System));
            for (i, icon) in ["\u{E74B}", "\u{E74A}"].iter().enumerate() {
                let u = x + 84. * i as f32;
                let rate = s.metrics.rates.map_or_else(
                    || "—".to_string(),
                    |(down, up)| {
                        let v = if i == 0 { down } else { up };
                        if v >= 1000000. {
                            format!("{:.1} MB/s", v / 1000000.)
                        } else {
                            format!("{:.0} KB/s", v / 1000.)
                        }
                    },
                );
                self.glyph([u + 3., 0., 22., 40.], icon, 13., p.accent);
                self.strong([u + 26., 0., 60., 40.], &rate, 10., p.ink);
            }
            x += 176.;
        }
        if layout.active_time {
            self.hit([x, 0., 112., 40.], Action::Open(Panel::System));
            self.glyph([x + 5., 0., 29., 40.], "\u{E823}", 15., p.secondary);
            let t = s.active_time.as_secs() / 60;
            self.strong(
                [x + 36., 0., 72., 40.],
                &format!("{}h {:02}m", t / 60, t % 60),
                12.,
                p.ink,
            );
            x += 120.;
        }
        let wide = layout.wide;
        let sw = if wide { 292. } else { 100. };

        if wide {
            self.hit([x, 0., 70., 40.], Action::Open(Panel::Weather));
            let temp = s
                .forecast
                .as_ref()
                .map_or_else(|| "—°".into(), |f| format!("{}°", f.temp));
            self.sky([x + 8., 0., 30., 40.], s.forecast.as_ref().map(|f| f.code));
            self.strong([x + 38., 0., 34., 40.], &temp, 12., p.ink);
            self.hit([x + 70., 0., 105., 40.], Action::Open(Panel::Quick));
            self.glyph(
                [x + 72., 0., 25., 40.],
                if s.stats.online {
                    "\u{E701}"
                } else {
                    "\u{EB55}"
                },
                13.,
                p.ink,
            );
            self.glyph(
                [x + 96., 0., 24., 40.],
                match s.volume {
                    Some(0) => "\u{E74F}",
                    Some(1..=33) => "\u{E993}",
                    Some(34..=66) => "\u{E994}",
                    _ => "\u{E995}",
                },
                13.,
                p.ink,
            );
            if let Some(level) = s.stats.battery {
                self.glyph(
                    [x + 119., 0., 20., 40.],
                    s.stats.battery_icon(),
                    17.,
                    if level <= 10 && !s.stats.plugged {
                        0xffef6048
                    } else {
                        p.ink
                    },
                );
                self.text(
                    [x + 139., 0., 35., 40.],
                    &format!("{level}%"),
                    10.,
                    p.secondary,
                );
            } else {
                self.glyph([x + 126., 0., 36., 40.], "\u{E945}", 14., p.ink)
            }
            self.hit([x + 175., 0., 117., 40.], Action::Open(Panel::Home));
            self.center(
                [x + 172., 0., 60., 40.],
                &format!("{} {}", &s.stats.date[..3], s.stats.day),
                11.,
                p.secondary,
            );
            self.c.strong(
                [x + 232., 0., 52., 40.],
                &s.stats.time,
                Paint(13., p.ink, true),
            );
        } else {
            self.hit([x, 0., sw, 40.], Action::Open(Panel::Quick));
            self.glyph([x + 5., 0., 30., 40.], "\u{E713}", 15., p.ink);
            self.center([x + 33., 0., 58., 40.], &s.stats.time, 13., p.ink);
        }
        x += sw + 8.;
        let pw = if wide { 146. } else { 90. };

        let hot = self.hit([x, 0., pw, 40.], Action::Open(Panel::Home));
        if hot {
            c.rect([x + 3., 0., pw - 6., 40.], 11., p.hot)
        }
        if let Some(rem) = s.focus.remaining(Instant::now()) {
            self.glyph([x + 7., 0., 27., 40.], "\u{E916}", 15., p.accent);
            self.center([x + 29., 0., pw - 33., 40.], &clock(rem), 13., p.ink);
        } else if let Some(track) = &s.track {
            self.glyph([x + 6., 0., 28., 40.], "\u{E8D6}", 15., p.accent);
            self.text([x + 35., 0., pw - 44., 40.], &track.title, 11., p.ink);
        } else {
            if wide {
                c.rect([x + 12., 16.5, 7., 7.], 3.5, p.accent);
                let greeting = match s.stats.hour {
                    0..=11 => "Good morning",
                    12..=17 => "Good afternoon",
                    _ => "Good evening",
                };
                self.strong([x + 25., 0., pw - 30., 40.], greeting, 12., p.ink);
            } else {
                self.glyph([x + 4., 0., 32., 40.], "\u{E916}", 15., p.ink);
                self.text([x + 36., 0., 54., 40.], "Home", 12., p.ink)
            }
        }
        x += pw + 8.;
        let app_w = 52. + 42. * layout.slots as f32;

        let hovered = (0..=layout.slots).find(|&i| {
            let action = if i == 0 {
                Action::Open(Panel::Apps)
            } else if i == layout.slots && i < apps.len() {
                Action::Open(Panel::Windows)
            } else {
                apps[i - 1].action
            };
            if self.keys {
                self.selected == self.hits.len() + i
            } else {
                self.hover == Some(action)
            }
        });
        for (i, spring) in springs.iter_mut().enumerate().take(layout.slots + 1) {
            let u = x + 5. + 42. * i as f32;
            let action = if i == 0 {
                Action::Open(Panel::Apps)
            } else if i == layout.slots && i < apps.len() {
                Action::Open(Panel::Windows)
            } else {
                apps[i - 1].action
            };
            let hot = self.hit([u, 0., 42., 40.], action);
            anim |= spring.update(
                if hot {
                    1.
                } else if hovered.is_some_and(|h| h.abs_diff(i) == 1)
                    && s.prefs.motion
                    && s.system.1
                    && !s.system.2
                {
                    0.28
                } else {
                    0.
                },
                dt,
                s.prefs.motion && s.system.1 && !s.system.2,
            );
            let smooth = s.prefs.motion && s.system.1 && !s.system.2;
            let lift = if smooth { spring.value * 10. } else { 0. };
            if hot && !smooth {
                c.rect([u + 3., 2., 36., 36.], 13., p.hot)
            }
            let size = 26. + lift * 1.25;
            let u = u + if let Some(h) = hovered.filter(|_| smooth) {
                if i < h {
                    -4. * spring.value
                } else if i > h {
                    4. * spring.value
                } else {
                    0.
                }
            } else {
                0.
            };
            match action {
                Action::Open(Panel::Apps) => {
                    for j in 0..4 {
                        c.rect(
                            [
                                u + 12. + (j % 2) as f32 * 10.,
                                11. + (j / 2) as f32 * 10. - lift,
                                8.,
                                8.,
                            ],
                            if j == 1 { 4. } else { 3. },
                            if j == 1 || j == 2 { p.ink } else { p.accent },
                        )
                    }
                }
                Action::Pin(j) => self.app([u, -lift, 42., 40.], &s.pins[j], size),
                Action::Group(j) => {
                    if let Some(ic) = &s.running[j].1 {
                        unsafe {
                            c.icon(ic.raw(), u + 21. - size / 2., 20. - size / 2. - lift, size)
                        }
                    } else {
                        self.glyph([u, -lift, 42., 40.], "\u{E8A5}", 18., p.ink)
                    }
                }
                _ => self.glyph([u, 0., 42., 40.], "\u{E712}", 18., p.ink),
            }
            if matches!(action, Action::Pin(_) | Action::Group(_)) {
                let group = &apps[i - 1];
                if !group.windows.is_empty() {
                    let width = if group.active {
                        16.
                    } else if group.windows.len() > 1 {
                        10.
                    } else {
                        5.
                    };
                    c.rect(
                        [u + 21. - width / 2., 35., width, 3.],
                        1.5,
                        if group.active { p.accent } else { p.secondary },
                    );
                }
            }
        }
        x += app_w + 8.;
        if layout.desktop {
            let hot = self.hit([x, 0., 40., 40.], Action::ShowDesktop);
            self.glyph(
                [x, 0., 40., 40.],
                "\u{E770}",
                17.,
                if hot { p.accent } else { p.ink },
            );
            x += 48.;
        }
        if layout.settings {
            self.hit([x, 0., 40., 40.], Action::Open(Panel::Options));
            self.glyph(
                [x, 0., 40., 40.],
                "\u{E713}",
                18.,
                if self.hover == Some(Action::Open(Panel::Options)) {
                    p.accent
                } else {
                    p.ink
                },
            );
        }
        anim
    }
}
fn clock(t: u64) -> String {
    format!("{:02}:{:02}", t / 60, t % 60)
}
impl Bar<'_> {
    pub(super) fn render(&mut self, s: &State) -> Result<(), &'static str> {
        self.hidden = os::fullscreen(self.screen);
        if self.hidden {
            if let Some(glass) = &mut self.glass {
                glass.hide();
            }
            unsafe {
                KillTimer(self.hwnd, 2);
                ShowWindow(self.hwnd, SW_HIDE);
            }
            return Ok(());
        }
        let r = self.screen.work;
        let scale = self.screen.scale;
        let w = (r.right - r.left) as f32 / scale;
        let h = (r.bottom - r.top) as f32 / scale;
        let apps = s.dock(self.screen);
        let k = 0.86f32;
        let layout = Layout::new(((w - 32.) / k) as i32, &s.prefs, apps.len());
        let bar_x = (w - k * layout.width as f32) / 2.;
        let bar_y = if s.prefs.top { 12. } else { h - 12. - 40. * k };
        let open = self.panel != Panel::Closed;
        let popup = Popup::place([w, h], self.anchor, self.panel.size(), s.prefs.top);
        let tip = if open || self.drag.is_some() {
            None
        } else {
            (if self.keyboard {
                self.targets.get(self.selected).map(|x| x.1)
            } else {
                self.hover
            })
            .and_then(|a| match a {
                Action::ShowDesktop => Some("Show desktop"),
                Action::Open(Panel::Apps) => Some("Start · type to search"),
                Action::Open(Panel::System) => Some("System monitor"),
                Action::Open(Panel::Options) => Some("Customize"),
                Action::Open(Panel::Quick) => Some("Quick settings"),
                Action::Open(Panel::Weather) => Some("Weather"),
                Action::Open(Panel::Home) => Some("Home · clipboard & tasks"),
                Action::Open(Panel::Profiles) => Some("Workspaces"),
                Action::Open(Panel::Windows) => Some("Open windows"),
                Action::Pin(i) => s.pins.get(i).map(|p| p.name.as_str()),
                Action::Group(i) => s.running.get(i).map(|(w, _)| w.title.as_str()),
                _ => None,
            })
        };
        let (left, right, up, down) = if open {
            (
                bar_x.min(popup.left),
                (w - bar_x).max(popup.left + popup.width),
                bar_y.min(popup.top),
                (bar_y + 40.).max(popup.top + popup.height),
            )
        } else {
            let ext = if tip.is_some() { 52. } else { 0. };
            (
                bar_x,
                w - bar_x,
                if s.prefs.top { bar_y } else { bar_y - ext },
                bar_y + 40. + if s.prefs.top { ext } else { 0. },
            )
        };
        let x0 = (left - 16.).floor();
        let y0 = (up - 16.).floor();
        let width = (right + 16. - x0).ceil() as i32;
        let height = (down + 16. - y0).ceil() as i32;
        if self.surface.as_ref().is_none_or(|v| {
            v.dimensions()
                != (
                    (width as f32 * scale).ceil() as i32,
                    (height as f32 * scale).ceil() as i32,
                )
        }) {
            self.surface = Some(Surface::new(self.engine, width, height, scale)?);
        }
        let c = self.surface.as_mut().unwrap();
        let pieces = [
            (layout.tasks, 124.),
            (layout.disk, 128.),
            (layout.memory, 132.),
            (layout.cpu, 134.),
            (layout.network, 168.),
            (layout.active_time, 112.),
            (true, if layout.wide { 292. } else { 100. }),
            (true, if layout.wide { 146. } else { 90. }),
            (true, 52. + 42. * layout.slots as f32),
            (layout.desktop, 40.),
            (layout.settings, 40.),
        ];
        let corners = if self.panel == Panel::PinMenu {
            12.
        } else {
            17.
        };
        let mut palette = Palette::new(s);
        let mut live = false;
        if let Some(glass) = &mut self.glass {
            if s.system.2 {
                glass.hide()
            } else {
                let mut shapes = Vec::with_capacity(12);
                if open {
                    shapes.push([
                        (popup.left - x0) * scale,
                        (popup.top - y0) * scale,
                        popup.width * scale,
                        popup.height * scale,
                        corners * popup.scale * scale,
                    ]);
                }
                let mut start = bar_x - x0;
                for (show, width) in pieces {
                    if show {
                        shapes.push([
                            start * scale,
                            (bar_y - y0) * scale,
                            width * k * scale,
                            40. * k * scale,
                            11. * k * scale,
                        ]);
                        start += (width + 8.) * k;
                    }
                }
                let (pw, ph) = c.dimensions();
                live = unsafe {
                    glass.place(
                        self.hwnd,
                        [
                            r.left + (x0 * scale).round() as i32,
                            r.top + (y0 * scale).round() as i32,
                            pw,
                            ph,
                        ],
                        &shapes,
                    )
                };
                if live {
                    let light = palette.ink == 0xff191822;
                    palette.base = if light { 0xb7fffdfc } else { 0xac171824 };
                    palette.end = if light { 0x9de3e7f1 } else { 0x97061018 };
                }
            }
        }
        if !live && !s.system.2 {
            self.glass = None;
        }

        let key = (
            layout,
            self.panel,
            [palette.base, palette.end, palette.edge],
            [
                bar_x - x0,
                bar_y - y0,
                popup.left - x0,
                popup.top - y0,
                popup.scale,
            ],
        );
        if self.backdrop != Some(key) || !c.restore_background() {
            c.clear();
            let mut bg = Ui {
                c,
                p: palette,
                s,
                keys: false,
                selected: 0,
                hover: None,
                hits: vec![],
                origin: [0., 0., 1.],
            };
            if open {
                bg.move_to(popup.left - x0, popup.top - y0, popup.scale);
                bg.shell(
                    [0., 0., self.panel.size()[0], self.panel.size()[1]],
                    corners,
                );
            }
            bg.move_to(bar_x - x0, bar_y - y0, k);
            if live {
                bg.p.base = (palette.base & 0xffffff) | 0x89000000;
                bg.p.end = (palette.end & 0xffffff) | 0x71000000;
            }
            let mut u = 0.;
            for (show, width) in pieces {
                if show {
                    bg.shell([u, 0., width, 40.], 11.);
                    u += width + 8.;
                }
            }
            c.cache_background();
            self.backdrop = Some(key);
        }
        self.last_origin = x0;
        let mut ui = Ui {
            c,
            p: Palette::new(s),
            s,
            keys: self.keyboard,
            selected: self.selected,
            hover: self.hover,
            hits: std::mem::take(&mut self.targets),
            origin: [0., 0., 1.],
        };
        ui.hits.clear();
        if open {
            ui.move_to(popup.left - x0, popup.top - y0, popup.scale);

            match self.panel {
                Panel::Home => ui.home(),
                Panel::Apps => ui.launcher(),
                Panel::Quick => ui.quick(),
                Panel::Clipboard => ui.clipboard(),
                Panel::System => ui.dashboard(),
                Panel::Weather => ui.weather(),
                Panel::City => ui.city(),
                Panel::Guide => ui.guide(),
                Panel::Options => ui.options(),
                Panel::Windows => ui.windows(),
                Panel::Profiles => ui.profiles(),
                Panel::PinMenu => ui.pin_menu(),
                _ => {}
            }
        }
        self.panel_count = ui.hits.len();
        ui.move_to(bar_x - x0, bar_y - y0, k);
        let dt = self.last.elapsed().as_secs_f32().clamp(0.001, 0.02);
        self.last = Instant::now();
        let anim = ui.bar(layout, &apps, &mut self.springs, dt);
        if let Some(label) = tip {
            let width = (label.chars().count() as f32 * 7.1 + 26.).clamp(68., 192.);
            let mid = if self.keyboard {
                ui.hits
                    .get(self.selected)
                    .map_or(0., |([x, _, w, _], _)| x + w / 2. + x0)
            } else {
                self.anchor
            };
            let x =
                ((mid - bar_x) / k - width / 2.).clamp(0., (layout.width as f32 - width).max(0.));
            let y = if s.prefs.top { 60. } else { -50. };
            ui.shell([x, y, width, 28.], 8.);
            ui.center([x + 4., y, width - 8., 28.], label, 12., ui.p.ink);
        }
        self.targets = ui.hits;
        unsafe {
            if anim {
                SetTimer(self.hwnd, 2, 15, None);
            } else {
                KillTimer(self.hwnd, 2);
            }
            if !c.present(
                self.hwnd,
                r.left + (x0 * scale).round() as i32,
                r.top + (y0 * scale).round() as i32,
            ) {
                return Err("Could not present the taskbar");
            }
            if IsWindowVisible(self.hwnd) == 0 {
                ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
            }
        }
        Ok(())
    }
}
mod panels;
