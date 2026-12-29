use super::*;
impl Ui<'_, '_> {
    pub(super) fn launcher(&mut self) {
        let s = self.s;
        let p = self.p;
        self.c.rect([18., 18., 604., 48.], 16., 0x16808091);
        self.glyph([26., 18., 40., 48.], "\u{E721}", 15., p.secondary);
        self.text(
            [66., 18., 536., 48.],
            if s.query.is_empty() {
                "Search apps or try “timer 15”"
            } else {
                &s.query
            },
            13.,
            if s.query.is_empty() {
                p.secondary
            } else {
                p.ink
            },
        );
        let command = commands::resolve(&s.query);
        if let Some((label, act)) = &command {
            let b = [18., 320., 604., 50.];
            let hot = self.hit(b, *act);
            self.c.rect(b, 14., if hot { p.hot } else { p.fade });
            self.glyph([24., 320., 44., 50.], "\u{E974}", 16., p.accent);
            self.text(
                [70., 320., 526., 50.],
                if s.notice.is_empty() {
                    label
                } else {
                    &s.notice
                },
                13.,
                p.ink,
            );
        }
        let results = |ui: &mut Self| {
            for (i, app) in s.results.iter().enumerate() {
                ui.cell(i, 318., app, Action::Launch(i));
            }
        };
        if !s.query.is_empty() {
            results(self)
        }
        self.strong([22., 77., 220., 32.], "Pinned", 12., p.secondary);
        for (i, app) in s.pins.iter().take(6).enumerate() {
            self.cell(i, 108., app, Action::Pin(i))
        }
        self.strong([22., 201., 220., 32.], "Recent", 12., p.secondary);
        for (i, app) in s.recent.iter().enumerate() {
            let x = 24. + i as f32 * 298.;
            let b = [x, 236., 290., 46.];
            if self.hit(b, Action::Recent(i)) {
                self.c.rect(b, 12., p.hot)
            }
            self.app([x, 236., 42., 46.], app, 23.);
            self.text([x + 44., 236., 232., 46.], &app.name, 12., p.ink);
        }
        if s.recent.is_empty() {
            self.text(
                [28., 238., 522., 38.],
                "Launch an app to see it here",
                11.,
                p.secondary,
            )
        }
        self.text(
            [22., 283., 220., 32.],
            if s.query.is_empty() {
                "All apps"
            } else {
                "Results"
            },
            12.,
            p.secondary,
        );
        if s.query.is_empty() {
            results(self)
        }
        if s.results.is_empty() && command.is_none() {
            self.center(
                [18., 370., 604., 44.],
                if s.loading {
                    "Indexing shortcuts…"
                } else {
                    "No matching applications"
                },
                12.,
                p.secondary,
            )
        }
        if s.offset > 0 {
            self.button([537., 281., 36., 36.], Action::Page(-1), "\u{E76B}")
        }
        if s.found > s.offset + 12 {
            self.button([580., 281., 36., 36.], Action::Page(1), "\u{E76C}")
        }
        let active = profiles::NAMES[s.profiles.current];
        self.c.rect([18., 552., 31., 31.], 16., p.accent);
        self.center([18., 552., 31., 31.], &active[..1], 14., p.contrast);
        self.strong([57., 546., 224., 42.], active, 12., p.ink);
        self.hit([18., 546., 230., 42.], Action::Open(Panel::Profiles));
        self.button(
            [464., 548., 36., 36.],
            Action::Open(Panel::Guide),
            "\u{E897}",
        );
        self.button(
            [504., 548., 36., 36.],
            Action::Open(Panel::Options),
            "\u{E713}",
        );
        self.button(
            [544., 548., 36., 36.],
            Action::Open(Panel::Windows),
            "\u{E7C4}",
        );
        self.button([584., 548., 36., 36.], Action::Setting(3), "\u{E7E8}");
    }
    fn cell(&mut self, i: usize, y: f32, app: &App, action: Action) {
        let x = 18. + (i % 6) as f32 * 101.;
        let y = y + (i / 6) as f32 * 94.;
        let b = [x, y, 98., 90.];
        if self.hit(b, action) {
            self.c.rect(b, 15., self.p.hot)
        }
        self.app([x, y + 4., 98., 60.], app, 39.);
        self.center([x + 1., y + 61., 96., 23.], &app.name, 11., self.p.ink);
    }
    pub(super) fn home(&mut self) {
        let s = self.s;
        let p = self.p;
        let c = self.c;
        let hello = match s.stats.hour {
            0..=11 => "Good morning",
            12..=17 => "Good afternoon",
            _ => "Good evening",
        };
        self.text([16., 17., 274., 31.], hello, 18., p.ink);
        self.text([16., 45., 246., 22.], &s.stats.date, 12., p.secondary);
        self.center([308., 16., 102., 52.], &s.stats.time, 27., p.ink);
        self.button(
            [402., 26., 36., 36.],
            Action::Open(Panel::Options),
            "\u{E713}",
        );
        c.gradient([18., 80., 420., 116.], 14., 0x366e5389, 0x207f6872);
        c.gradient([30., 92., 92., 92.], 14., 0xbbd39562, 0xbf625579);
        self.glyph([30., 92., 92., 92.], "\u{E8D6}", 32., 0xfffbf4ee);
        if let Some(t) = &s.track {
            self.text([134., 89., 250., 25.], &t.title, 14., p.ink);
            self.text([134., 111., 250., 20.], &t.artist, 11., p.secondary);
            c.rect([136., 140., 290., 4.], 2., p.hot);
            if t.duration > 0 {
                c.rect(
                    [
                        136.,
                        140.,
                        290. * (t.pos as f32 / t.duration as f32).clamp(0., 1.),
                        4.,
                    ],
                    2.,
                    0xffe4b67f,
                );
                if t.seek {
                    self.hit(
                        [136., 133., 290., 17.],
                        Action::Media(os::Transport::Seek(0)),
                    );
                }
            }
            self.text(
                [134., 150., 72., 36.],
                &clock(t.pos.max(0) as u64),
                10.,
                p.secondary,
            );
            self.center(
                [365., 150., 68., 36.],
                &clock(t.duration.max(0) as u64),
                10.,
                p.secondary,
            );
            for (x, cmd, glyph, enabled) in [
                (216., os::Transport::Previous, "\u{E892}", t.prev),
                (
                    263.,
                    os::Transport::Toggle,
                    if t.playing { "\u{E769}" } else { "\u{E768}" },
                    t.toggle,
                ),
                (310., os::Transport::Next, "\u{E893}", t.next),
            ] {
                if enabled {
                    self.button([x, 150., 36., 36.], Action::Media(cmd), glyph)
                }
            }
        } else {
            self.text([134., 93., 240., 29.], "Now playing", 14., p.ink);
            self.text(
                [134., 117., 280., 24.],
                if s.media_rx.is_some() {
                    "Checking Windows media…"
                } else {
                    "No active media session"
                },
                11.,
                p.secondary,
            );
            self.button([132., 146., 36., 36.], Action::Setting(5), "\u{E9E9}");
        }
        self.button([394., 88., 34., 34.], Action::Setting(2), "\u{E767}");
        c.rect([18., 206., 420., 52.], 12., p.fade);
        let rem = s.focus.remaining(Instant::now());
        self.glyph([20., 206., 35., 52.], "\u{E916}", 16., p.ink);
        let txt = if s.input == Input::Timer {
            format!("{}| min", s.draft)
        } else {
            rem.map(clock).unwrap_or_else(|| "Minutes…".into())
        };
        self.text([55., 206., 111., 52.], &txt, 12., p.secondary);
        self.hit([18., 206., 153., 52.], Action::Edit(Input::Timer));
        if rem.is_some() {
            self.button([382., 212., 42., 40.], Action::Timer(0), "\u{E71A}")
        } else {
            for (x, w, min) in [
                (178., 54., 5),
                (239., 64., 15),
                (310., 118., s.prefs.focus_minutes),
            ] {
                let b = [x, 215., w, 34.];
                let hot = self.hit(b, Action::Timer(min));
                let accent = w > 80.;
                c.rect(
                    b,
                    13.,
                    if accent {
                        p.accent
                    } else if hot {
                        p.hot
                    } else {
                        0x20848494
                    },
                );
                if accent {
                    self.glyph([x + 4., 215., 40., 34.], "\u{E916}", 15., p.contrast)
                }
                self.center(
                    [
                        x + if accent { 22. } else { 0. },
                        215.,
                        w - if accent { 22. } else { 0. },
                        34.,
                    ],
                    &format!("{min} min"),
                    11.,
                    if accent { p.contrast } else { p.ink },
                );
            }
        }
        c.rect([18., 268., 420., 36.], 12., 0x22808090);
        for (i, (glyph, count)) in [
            ("\u{E77F}", s.journal.clips.len()),
            ("\u{E8FD}", s.journal.tasks.len()),
            ("\u{EA8F}", s.journal.sessions as usize),
        ]
        .iter()
        .enumerate()
        {
            let x = 21. + 139. * i as f32;
            let b = [x, 271., 136., 30.];
            let hot = self.hit(b, Action::Tab(i as u8));
            if hot || s.tab == i as u8 {
                c.rect(b, 9., p.hot)
            }
            self.glyph([x + 10., 271., 30., 30.], glyph, 14., p.ink);
            self.center(
                [x + 36., 271., 84., 30.],
                &format!("{}  {count}", ["Stash", "To do", "Timers"][i]),
                12.,
                p.ink,
            );
        }
        if s.tab == 2 {
            self.text(
                [30., 320., 360., 32.],
                &format!("{} timers completed", s.journal.sessions),
                13.,
                p.ink,
            );
            self.button([24., 358., 40., 40.], Action::Setting(12), "\u{EA8F}");
            self.text(
                [72., 358., 320., 40.],
                "Windows notifications",
                12.,
                p.secondary,
            );
        } else {
            let clips = s.tab == 0;
            let input = if clips { Input::Filter } else { Input::Task };
            let draft = if s.input == input {
                format!("{}|", s.draft)
            } else if clips {
                "Search stash".into()
            } else {
                "Add a task".into()
            };
            let b = [20., 314., if clips { 320. } else { 366. }, 34.];
            c.rect(b, 11., p.fade);
            self.hit(b, Action::Edit(input));
            self.glyph(
                [22., 314., 36., 34.],
                if clips { "\u{E721}" } else { "\u{E710}" },
                14.,
                p.secondary,
            );
            self.text([60., 314., 274., 34.], &draft, 11., p.secondary);
            if clips {
                self.button(
                    [346., 313., 40., 36.],
                    Action::Open(Panel::Clipboard),
                    "\u{E740}",
                );
                self.button([392., 313., 40., 36.], Action::Stash, "\u{E77F}");
                self.clip_rows(354., 3);
            } else {
                self.button([392., 313., 40., 36.], Action::Submit, "\u{E73E}");
                for (row, (i, item)) in s
                    .journal
                    .tasks
                    .iter()
                    .enumerate()
                    .skip(s.scroll)
                    .take(3)
                    .enumerate()
                {
                    let y = 354. + row as f32 * 42.;
                    self.button([21., y, 38., 36.], Action::Delete(1, i), "\u{E739}");
                    self.text([67., y, 315., 36.], item, 12., p.ink);
                    self.button([393., y, 36., 36.], Action::Delete(1, i), "\u{E711}");
                }
                if s.journal.tasks.is_empty() {
                    self.center(
                        [23., 367., 410., 80.],
                        "Type a task and press Enter",
                        12.,
                        p.secondary,
                    )
                }
            }
        }
        if !s.notice.is_empty() {
            self.center([20., 477., 416., 24.], &s.notice, 11., p.accent)
        }
        self.text(
            [19., 511., 248., 32.],
            &format!("{} {}", s.day.month_name(), s.day.year),
            13.,
            p.ink,
        );
        self.button([334., 509., 42., 36.], Action::Week(-1), "\u{E76B}");
        self.button([389., 509., 42., 36.], Action::Week(1), "\u{E76C}");
        for i in 0..7 {
            let x = 16. + i as f32 * 60.5;
            let d = s.day.offset(i - s.day.weekday());
            let chosen = d == s.day;
            self.center(
                [x, 545., 60., 22.],
                ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"][i as usize],
                11.,
                p.secondary,
            );
            let hot = self.hit([x, 545., 60., 60.], Action::Select(d));
            if chosen || hot {
                c.rect(
                    [x + 12., 568., 36., 36.],
                    12.,
                    if chosen { p.accent } else { p.hot },
                )
            }
            self.center(
                [x, 568., 60., 36.],
                &d.day.to_string(),
                13.,
                if chosen { p.contrast } else { p.ink },
            );
            if s.journal.events.iter().any(|(day, _)| *day == d) {
                c.rect([x + 28., 606., 4., 4.], 2., p.accent)
            }
        }
        let mut n = 0;
        for (row, (i, (_, item))) in s
            .journal
            .events
            .iter()
            .enumerate()
            .filter(|(_, v)| v.0 == s.day)
            .take(3)
            .enumerate()
        {
            let y = 616. + row as f32 * 40.;
            n += 1;
            c.rect([18., y, 420., 36.], 12., p.fade);
            c.rect([25., y + 9., 3., 18.], 1.5, p.accent);
            self.text([35., y, 350., 36.], item, 12., p.ink);
            self.button([396., y, 36., 36.], Action::Delete(2, i), "\u{E711}");
        }
        if n == 0 {
            self.center(
                [18., 632., 420., 72.],
                "No events on this day",
                11.,
                p.secondary,
            )
        }
        c.rect([18., 742., 420., 36.], 12., 0x22808091);
        self.hit([18., 742., 378., 36.], Action::Edit(Input::Event));
        self.glyph([19., 742., 40., 36.], "\u{E710}", 14., p.secondary);
        let event = if s.input == Input::Event {
            format!("{}|", s.draft)
        } else {
            "Add event · 13:00 Lunch".into()
        };
        self.text([57., 742., 330., 36.], &event, 11., p.secondary);
        if s.input == Input::Event {
            self.button([398., 742., 36., 36.], Action::Submit, "\u{E73E}")
        }
    }
    pub(super) fn quick(&mut self) {
        let s = self.s;
        let p = self.p;
        let c = self.c;
        for (i, (g, name, _)) in QUICK.iter().take(4).enumerate() {
            let x = 16. + (i % 2) as f32 * 180.;
            let y = 16. + (i / 2) as f32 * 70.;
            let b = [x, y, 172., 62.];
            let active = (i == 0 && s.stats.online) || (i == 2 && s.volume.is_some());
            let hot = self.hit(b, Action::Setting(i));
            c.rect(
                b,
                16.,
                if hot {
                    p.hot
                } else if active {
                    (p.accent & 0xffffff) | 0x4a000000
                } else {
                    p.fade
                },
            );
            c.rect(
                [x + 11., y + 13., 36., 36.],
                18.,
                if active { p.accent } else { p.hot },
            );
            self.glyph(
                [x + 11., y + 13., 36., 36.],
                g,
                16.,
                if active { p.contrast } else { p.ink },
            );
            self.strong([x + 56., y + 9., 92., 24.], name, 12., p.ink);
            let value = match i {
                0 if s.stats.online => "Online".into(),
                0 => "Offline".into(),
                2 if s.volume.is_some() => format!("{}%", s.volume.unwrap()),
                3 if s.stats.battery.is_some() => format!("{}%", s.stats.battery.unwrap()),
                _ => "Settings".into(),
            };
            self.text([x + 56., y + 29., 92., 21.], &value, 10., p.secondary);
            self.glyph([x + 139., y + 14., 28., 34.], "\u{E76C}", 10., p.secondary)
        }
        for (y, icon, value, cmd, fallback) in [
            (160., "\u{E706}", s.brightness, Action::Brightness, 4),
            (208., "\u{E767}", s.volume, Action::Volume, 2),
        ] {
            let b = [16., y, 352., 38.];
            c.rect(b, 19., p.hot);
            if let Some(level) = value {
                self.hit(b, cmd);
                let fill = 352. * level as f32 / 100.;
                c.rect([16., y, fill, 38.], 12., p.accent);
                self.glyph(
                    [17., y, 38., 38.],
                    icon,
                    15.,
                    if fill >= 38. { p.contrast } else { p.ink },
                );
                if self.hover == Some(cmd) {
                    self.center([293., y, 68., 38.], &format!("{level}%"), 11., p.ink)
                }
            } else if cmd == Action::Brightness && s.light_rx.is_some() {
                self.glyph([17., y, 38., 38.], icon, 15., p.ink);
                self.text([61., y, 260., 38.], "Reading brightness…", 11., p.secondary);
            } else {
                self.hit(b, Action::Setting(fallback));
                self.glyph([17., y, 38., 38.], icon, 15., p.ink);
                self.text(
                    [61., y, 260., 38.],
                    if fallback == 4 {
                        "Display settings"
                    } else {
                        "Sound settings"
                    },
                    11.,
                    p.secondary,
                );
                self.glyph([324., y, 34., 38.], "\u{E8A7}", 14., p.ink)
            }
        }
        let accent = s.prefs.theme == Theme::Dark || s.prefs.theme == Theme::System && !s.system.0;
        let controls = [
            (Action::Setting(6), "\u{EA8F}", "Quiet"),
            (Action::Timer(s.prefs.focus_minutes), "\u{E916}", "Focus"),
            (
                Action::Toggle(10),
                "\u{E790}",
                if accent { "Dark" } else { "Light" },
            ),
            (Action::Setting(7), "\u{E722}", "Screenshot"),
            (Action::Open(Panel::Options), "\u{E713}", "Customize"),
            (Action::Setting(9), "\u{E708}", "Night light"),
            (Action::Setting(5), "\u{E9E9}", "Mixer"),
            (Action::Setting(11), "\u{E776}", "Access"),
        ];
        for (i, (cmd, icon, label)) in controls.into_iter().enumerate() {
            let x = 16. + (i % 4) as f32 * 90.;
            let y = 256. + (i / 4) as f32 * 74.;
            let b = [x, y, 82., 66.];
            let hot = self.hit(b, cmd);
            let active = i == 2 || i == 1 && s.focus.remaining(Instant::now()).is_some();
            c.rect(
                b,
                15.,
                if active {
                    p.accent
                } else if hot {
                    p.hot
                } else {
                    p.fade
                },
            );
            let ink = if active { p.contrast } else { p.ink };
            self.glyph([x, y + 3., 82., 38.], icon, 17., ink);
            self.center([x, y + 37., 82., 22.], label, 10., ink)
        }
        self.glyph([14., 405., 32., 40.], s.stats.battery_icon(), 17., p.ink);
        self.text(
            [46., 405., 174., 40.],
            &s.stats
                .battery
                .map_or_else(|| "AC power".into(), |v| format!("{v}%")),
            11.,
            p.ink,
        );
        self.button(
            [260., 407., 36., 36.],
            Action::Open(Panel::Profiles),
            "\u{E77B}",
        );
        self.button([300., 407., 36., 36.], Action::Setting(13), "\u{E713}");
        self.button([340., 407., 36., 36.], Action::Setting(3), "\u{E7E8}");
    }
    pub(super) fn sky(&self, [x, y, w, h]: Box2, code: Option<i32>) {
        let Some(code) = code else {
            self.glyph([x, y, w, h], "\u{E753}", 16., self.p.secondary);
            return;
        };
        let d = w.min(h) * 0.83;
        let x = x + (w - d) / 2.;
        let y = y + (h - d) / 2.;
        if code <= 3 {
            self.c.gradient(
                [x + d * 0.15, y, d * 0.67, d * 0.67],
                d,
                0xffff9527,
                0xffffe873,
            )
        }
        if code != 0 {
            self.c
                .gradient([x, y + d * 0.47, d, d * 0.46], d, 0xfff9f8ff, 0xffa59fea);
            self.c.gradient(
                [x + d * 0.35, y + d * 0.27, d * 0.57, d * 0.59],
                d,
                0xfff9f8ff,
                0xffb2acee,
            );
            if code >= 51 {
                for i in 0..3 {
                    let u = x + d * (0.3 + 0.21 * i as f32);
                    self.c
                        .stroke(&[[u, y + d * 0.82], [u - 2., y + d]], 1.3, self.p.accent);
                }
            }
        }
    }
    fn clip_rows(&mut self, y: f32, count: usize) {
        let s = self.s;
        let p = self.p;
        let mut shown = false;
        for (row, (i, clip)) in s.filtered().skip(s.scroll).take(count).enumerate() {
            shown = true;
            let y = y + 42. * row as f32;
            let b = [21., y, 324., 36.];
            let hot = self.hit(b, Action::Copy(i));
            if hot {
                self.c.rect(b, 10., p.hot)
            }
            self.c.rect([24., y + 1., 34., 34.], 10., p.fade);
            self.glyph(
                [24., y, 34., 36.],
                ["", "\u{E8E9}", "\u{E71B}", "\u{E8A5}", "\u{EB9F}"][clip.kind()],
                15.,
                p.ink,
            );
            self.text(
                [66., y, 273., 36.],
                &clip.text.replace(['\r', '\n'], " "),
                12.,
                p.ink,
            );
            if clip.image.is_empty() {
                let b = [348., y, 39., 36.];
                let hot = self.hit(b, Action::PinClip(i));
                self.glyph(
                    b,
                    if clip.pinned { "\u{E77A}" } else { "\u{E718}" },
                    14.,
                    if clip.pinned || hot {
                        p.accent
                    } else {
                        p.secondary
                    },
                );
            }
            self.button([394., y, 36., 36.], Action::Delete(0, i), "\u{E711}");
        }
        if !shown {
            self.center(
                [18., y + 18., 420., 38.],
                if s.journal.clips.is_empty() {
                    "Save a copy with the clipboard button"
                } else {
                    "No matching items"
                },
                13.,
                p.ink,
            );
            self.center(
                [18., y + 49., 420., 26.],
                "Text, links, files and images",
                11.,
                p.secondary,
            );
        }
    }
    pub(super) fn clipboard(&mut self) {
        let s = self.s;
        let p = self.p;
        self.strong([20., 12., 215., 40.], "Clipboard", 18., p.ink);
        let clear = [259., 14., 177., 34.];
        if self.hit(clear, Action::Clear) || s.confirm_clear {
            self.c.rect(clear, 11., p.hot)
        }
        self.center(
            clear,
            if s.confirm_clear {
                "Confirm clear"
            } else {
                "Clear unpinned"
            },
            12.,
            p.ink,
        );
        self.c.rect([18., 57., 368., 38.], 12., p.fade);
        self.hit([18., 57., 368., 38.], Action::Edit(Input::Filter));
        self.glyph([20., 57., 38., 38.], "\u{E721}", 14., p.secondary);
        self.text(
            [58., 57., 320., 38.],
            if s.draft.is_empty() {
                "Search clipboard"
            } else {
                &s.draft
            },
            13.,
            p.ink,
        );
        self.button([393., 57., 42., 38.], Action::Stash, "\u{E77F}");
        for (i, label) in ["All", "Text", "Links", "Files", "Images"]
            .iter()
            .enumerate()
        {
            let b = [18. + i as f32 * 85., 105., 80., 32.];
            let hot = self.hit(b, Action::Kind(i));
            self.c.rect(
                b,
                11.,
                if s.kind == i {
                    p.accent
                } else if hot {
                    p.hot
                } else {
                    p.fade
                },
            );
            self.center(b, label, 11., if s.kind == i { p.contrast } else { p.ink });
        }
        self.clip_rows(147., 5);
        let total = s.filtered().count();
        if s.scroll > 0 {
            self.button([18., 354., 38., 30.], Action::Page(-1), "\u{E76B}")
        }
        if s.scroll + 5 < total {
            self.button([399., 354., 38., 30.], Action::Page(1), "\u{E76C}")
        }
        let hint = format!("{} items   ·   Click to copy, pin to keep", total);
        self.center(
            [55., 354., 346., 30.],
            if s.notice.is_empty() {
                &hint
            } else {
                &s.notice
            },
            11.,
            p.secondary,
        );
        for (b, act, label, on) in [
            (
                [18., 394., 260., 38.],
                Action::Watch,
                if s.watching {
                    "Stop clipboard history"
                } else {
                    "Enable history until exit"
                }
                .to_string(),
                s.watching,
            ),
            (
                [286., 394., 151., 38.],
                Action::Limit,
                format!("Limit · {}", s.prefs.history_limit),
                false,
            ),
        ] {
            let hot = self.hit(b, act);
            self.c.rect(
                b,
                13.,
                if on {
                    p.accent
                } else if hot {
                    p.hot
                } else {
                    p.fade
                },
            );
            self.center(b, &label, 12., if on { p.contrast } else { p.ink });
        }
        self.center(
            [12., 438., 432., 22.],
            "History can include private copies. Images stay in memory.",
            11.,
            p.secondary,
        );
        self.center(
            [12., 460., 432., 20.],
            "Manual saves and pins are encrypted on this device.",
            11.,
            p.secondary,
        );
    }
    pub(super) fn city(&mut self) {
        let p = self.p;
        let s = self.s;
        self.strong([20., 10., 270., 45.], "Choose a city", 18., p.ink);
        self.button(
            [347., 14., 36., 36.],
            Action::Open(Panel::Weather),
            "\u{E72B}",
        );
        self.c.rect([18., 61., 316., 41.], 13., p.fade);
        self.hit([18., 61., 316., 41.], Action::Edit(Input::Town));
        self.text(
            [30., 61., 292., 41.],
            if s.draft.is_empty() {
                "City or postal code"
            } else {
                &s.draft
            },
            13.,
            p.ink,
        );
        let go = [342., 61., 41., 41.];
        self.hit(go, Action::FindTown);
        self.c.rect(go, 14., p.accent);
        self.glyph(go, "\u{E721}", 16., p.contrast);
        self.text([21., 106., 364., 30.], &s.town_status, 12., p.secondary);
        for (i, town) in s.towns.iter().enumerate() {
            let y = 139. + i as f32 * 44.;
            let b = [18., y, 364., 39.];
            let hot = self.hit(b, Action::ChooseTown(i));
            self.c.rect(b, 11., if hot { p.hot } else { p.fade });
            self.strong([30., y, 135., 39.], &town.name, 12., p.ink);
            self.text([169., y, 185., 39.], &town.context, 11., p.secondary);
            self.glyph([354., y, 22., 39.], "\u{E76C}", 11., p.ink)
        }
        if s.towns.is_empty() {
            self.sky([165., 163., 70., 70.], Some(2));
            self.center(
                [20., 248., 360., 30.],
                "Press Enter to search, then choose a result.",
                13.,
                p.ink,
            );
            if s.prefs.weather.is_some() {
                let b = [95., 304., 210., 37.];
                self.hit(b, Action::DisableWeather);
                self.c.rect(b, 11., p.fade);
                self.center(b, "Turn off weather", 12., p.ink);
            }
        }
        self.center(
            [10., 369., 380., 23.],
            "Search sends the city name to Open-Meteo.",
            11.,
            p.secondary,
        );
        self.center(
            [10., 391., 380., 23.],
            "Choosing a city shares coordinates every 30 min.",
            11.,
            p.secondary,
        );
    }
    pub(super) fn weather(&mut self) {
        let s = self.s;
        let p = self.p;
        let Some(f) = &s.forecast else {
            self.sky([163., 52., 74., 74.], Some(2));
            let status = if s.prefs.weather.is_none() {
                "Weather"
            } else if s.weather_rx.is_some() {
                "Updating forecast…"
            } else {
                "Forecast unavailable"
            };
            self.center([18., 137., 364., 38.], status, 20., p.ink);
            self.center(
                [15., 177., 370., 27.],
                s.prefs
                    .city
                    .as_deref()
                    .unwrap_or("Hourly conditions and a five-day outlook"),
                13.,
                p.secondary,
            );
            let b = [111., 229., 178., 41.];
            self.hit(b, Action::Open(Panel::City));
            self.c.rect(b, 14., p.accent);
            self.glyph([120., 229., 40., 41.], "\u{E707}", 15., p.contrast);
            self.center(
                [150., 229., 126., 41.],
                if s.prefs.city.is_some() {
                    "Change city"
                } else {
                    "Choose a city"
                },
                13.,
                p.contrast,
            );
            if s.prefs.weather.is_some() && s.weather_rx.is_none() {
                self.button([180., 283., 40., 40.], Action::WeatherRefresh, "\u{E72C}")
            }
            self.center(
                [18., 326., 364., 32.],
                "Forecasts by Open-Meteo",
                11.,
                p.secondary,
            );
            return;
        };
        if f.day || f.code > 1 {
            self.sky([20., 22., 58., 58.], Some(f.code));
        } else {
            self.glyph([20., 22., 58., 58.], "\u{E708}", 36., p.ink);
        }
        self.button([354., 22., 32., 40.], Action::Open(Panel::City), "\u{E70F}");
        self.text([84., 18., 136., 68.], &format!("{}°", f.temp), 35., p.ink);
        self.center(
            [207., 23., 149., 28.],
            s.prefs.city.as_deref().unwrap_or("Weather"),
            14.,
            p.ink,
        );
        let condition = match f.code {
            0 => "Clear",
            1 | 2 => "Partly cloudy",
            3 => "Cloudy",
            45 | 48 => "Fog",
            71..=77 | 85 | 86 => "Snow",
            95.. => "Storms",
            _ => "Rain",
        };
        self.center([207., 47., 149., 24.], condition, 11., p.secondary);
        self.text(
            [16., 88., 370., 26.],
            &format!(
                "Feels {}°    Wind {} km/h    Humidity {}%",
                f.feels, f.wind, f.humidity
            ),
            11.,
            p.secondary,
        );
        self.c.rect([18., 124., 364., 92.], 12., p.fade);
        for (i, (time, temp, rain, code)) in f.hours.iter().enumerate() {
            let x = 18. + i as f32 * 52.;
            self.center([x, 129., 52., 20.], time, 10., p.secondary);
            self.sky([x + 14., 150., 24., 22.], Some(*code));
            self.center([x, 173., 52., 18.], &format!("{temp}°"), 11., p.ink);
            self.center([x, 190., 52., 20.], &format!("{rain}%"), 10., p.accent);
        }
        let min = f.days.iter().map(|v| v.1).min().unwrap_or(0);
        let max = f.days.iter().map(|v| v.2).max().unwrap_or(1);
        let factor = 132. / (max - min).max(1) as f32;
        for (i, (date, lo, hi, code)) in f.days.iter().enumerate() {
            let y = 227. + i as f32 * 25.;
            self.text(
                [16., y, 93., 24.],
                if i == 0 { "Today" } else { date },
                11.,
                p.ink,
            );
            self.sky([125., y, 22., 22.], Some(*code));
            self.center([164., y, 44., 24.], &format!("{lo}°"), 11., p.secondary);
            self.c.rect([208., y + 10., 132., 5.], 2.5, p.hot);
            self.c.gradient(
                [
                    208. + (*lo - min) as f32 * factor,
                    y + 10.,
                    ((*hi - *lo) as f32 * factor).max(3.),
                    5.,
                ],
                2.5,
                p.accent,
                0xffc16828,
            );
            self.center([340., y, 44., 24.], &format!("{hi}°"), 11., p.ink)
        }
        self.center(
            [30., 350., 340., 18.],
            if s.weather_rx.is_some() {
                "Updating…"
            } else {
                "Open-Meteo  ·  Click temperature to refresh"
            },
            10.,
            p.secondary,
        );
        self.hit([16., 12., 330., 68.], Action::WeatherRefresh);
    }
    pub(super) fn dashboard(&mut self) {
        let p = self.p;
        let m = &self.s.metrics;
        self.text([19., 12., 316., 38.], "Device", 17., p.ink);
        self.button(
            [341., 12., 40., 40.],
            Action::Open(Panel::Windows),
            "\u{E7C4}",
        );
        self.c.rect([18., 58., 364., 84.], 15., p.fade);
        self.chart([35., 68., 330., 60.]);
        let cpu = m
            .cpu
            .last()
            .map_or_else(|| "Sampling…".into(), |v| format!("{v}%"));
        let disk = m.disk.map_or_else(
            || "—".into(),
            |(free, all)| format!("{free:.1} / {all:.1} GB free"),
        );
        let rates = m.rates.map_or_else(
            || "Sampling…".into(),
            |(d, u)| format!("↓ {:.1}   ↑ {:.1} KB/s", d / 1000., u / 1000.),
        );
        for (i, (label, value)) in [
            ("CPU", cpu),
            (
                "Memory",
                format!("{:.1} / {:.1} GB", m.ram_used, m.ram_total),
            ),
            ("Storage", disk),
            ("Network", rates),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 150. + i as f32 * 36.;
            self.text([24., y, 98., 36.], label, 12., p.secondary);
            self.text([128., y, 250., 36.], &value, 12., p.ink)
        }
        self.text(
            [24., 292., 312., 40.],
            &m.network
                .iter()
                .map(|(name, _, _)| name.as_str())
                .collect::<Vec<_>>()
                .join(" · "),
            11.,
            p.secondary,
        );
        self.button([340., 293., 38., 38.], Action::Setting(0), "\u{E701}")
    }
    pub(super) fn profiles(&mut self) {
        let p = self.p;
        self.text([16., 10., 276., 36.], "Workspaces", 15., p.ink);
        for (i, name) in profiles::NAMES.iter().enumerate() {
            let y = 48. + i as f32 * 44.;
            let b = [14., y, 292., 40.];
            let active = i == self.s.profiles.current;
            if self.hit(b, Action::Profile(i)) || active {
                self.c.rect(b, 12., p.hot)
            }
            self.glyph(
                [20., y, 40., 40.],
                ["\u{E77B}", "\u{E943}", "\u{E821}", "\u{E82D}", "\u{E7FC}"][i],
                16.,
                p.ink,
            );
            self.text([66., y, 178., 40.], name, 12., p.ink);
            if active {
                self.glyph([254., y, 40., 40.], "\u{E73E}", 16., p.accent)
            }
        }
    }
    pub(super) fn guide(&mut self) {
        let s = self.s;
        let p = self.p;
        self.strong([20., 12., 278., 38.], "Get started", 19., p.ink);
        self.button(
            [375., 15., 36., 36.],
            Action::Open(Panel::Options),
            "\u{E713}",
        );
        self.text(
            [20., 47., 390., 26.],
            "Choose a row to try it. Press Esc to return to the bar.",
            12.,
            p.secondary,
        );
        let items = [
            (
                "\u{E721}",
                "Find an app",
                "Try “timer 15”, “show cpu” or “2+3*4”.",
                Panel::Apps,
            ),
            (
                "\u{E718}",
                "Arrange the dock",
                "Right-click an app to pin it. Drag pins to reorder.",
                Panel::Apps,
            ),
            (
                "\u{E77F}",
                "Save a copy",
                "Save manually or enable history until you quit.",
                Panel::Clipboard,
            ),
            (
                "\u{E8B7}",
                "Switch workspaces",
                "Keep separate pins, layouts and focus times.",
                Panel::Profiles,
            ),
            (
                "\u{E7C4}",
                "Arrange windows",
                "Select a window or snap it left or right.",
                Panel::Windows,
            ),
            (
                "\u{E916}",
                "Plan your day",
                "Add “13:00 Lunch” or start a focus timer.",
                Panel::Home,
            ),
        ];
        for (i, (icon, title, note, panel)) in items.into_iter().enumerate() {
            let y = 83. + 58. * i as f32;
            let b = [16., y, 398., 53.];
            let hot = self.hit(b, Action::Open(panel));
            self.c.rect(b, 13., if hot { p.hot } else { p.fade });
            self.glyph([20., y, 42., 53.], icon, 17., p.accent);
            self.strong([65., y + 4., 318., 23.], title, 13., p.ink);
            self.text([65., y + 25., 317., 23.], note, 11., p.secondary);
            self.glyph([382., y, 28., 53.], "\u{E76C}", 11., p.secondary)
        }
        self.strong(
            [20., 436., 383., 30.],
            "Open the launcher from anywhere",
            13.,
            p.ink,
        );
        for (i, label) in ["Off", "Alt + Space", "Ctrl + Alt + V"].iter().enumerate() {
            let b = [16. + 134. * i as f32, 471., 129., 35.];
            let on = i == s.prefs.shortcut;
            let hot = self.hit(b, Action::Shortcut(i));
            self.c.rect(
                b,
                12.,
                if on {
                    p.accent
                } else if hot {
                    p.hot
                } else {
                    p.fade
                },
            );
            self.center(b, label, 12., if on { p.contrast } else { p.ink });
        }
        self.center(
            [17., 510., 396., 30.],
            if s.notice.is_empty() {
                "Optional shortcut for all workspaces"
            } else {
                &s.notice
            },
            11.,
            p.secondary,
        );
    }
    pub(super) fn options(&mut self) {
        let s = self.s;
        let p = self.p;
        let prefs = &s.prefs;
        self.strong([19., 12., 258., 36.], "Customize", 18., p.ink);
        let help = [282., 13., 100., 32.];
        let hot = self.hit(help, Action::Open(Panel::Guide));
        self.c.rect(help, 11., if hot { p.hot } else { p.fade });
        self.glyph([283., 13., 32., 32.], "\u{E897}", 14., p.ink);
        self.center([315., 13., 62., 32.], "Help", 12., p.ink);
        self.text(
            [19., 43., 350., 22.],
            if s.can_save {
                "Adjust this workspace. Changes save automatically."
            } else {
                "Preview settings for this session."
            },
            11.,
            p.secondary,
        );
        let choices = [
            ("\u{E770}", prefs.theme == Theme::System, "System", 0),
            ("\u{E708}", prefs.theme == Theme::Dark, "Dark", 1),
            ("\u{E706}", prefs.theme == Theme::Light, "Light", 2),
            ("\u{E768}", prefs.motion, "Motion", 6),
            ("\u{EEA1}", prefs.cpu, "CPU", 7),
            ("\u{E950}", prefs.memory, "Memory", 5),
            ("\u{EDA2}", prefs.disk, "Storage", 8),
            ("\u{E74A}", prefs.top, "Top edge", 3),
            ("\u{E7F4}", prefs.primary_only, "Primary only", 4),
            ("\u{E7C4}", prefs.desktop_only, "This desktop", 9),
            ("\u{E8B7}", prefs.profiles, "Profiles", 16),
            ("\u{E774}", prefs.network, "Network", 13),
            ("\u{E823}", prefs.active_time, "Active time", 14),
            ("\u{E770}", prefs.desktop, "Show desktop", 15),
            ("\u{E713}", false, "Windows", 11),
            ("\u{E711}", false, "Quit", 12),
        ];
        for (i, (glyph, on, label, idx)) in choices.into_iter().enumerate() {
            let x = 16. + 93. * (i % 4) as f32;
            let y = 76. + 68. * (i / 4) as f32;
            let b = [x, y, 87., 62.];
            let action = match idx {
                11 => Action::Setting(13),
                12 => Action::Quit,
                _ => Action::Toggle(idx),
            };
            let hot = self.hit(b, action);
            self.c.rect(
                b,
                14.,
                if on {
                    p.accent
                } else if hot {
                    p.hot
                } else {
                    p.fade
                },
            );
            let ink = if on { p.contrast } else { p.ink };
            self.glyph([x, y + 5., 87., 31.], glyph, 17., ink);
            self.center([x, y + 31., 87., 26.], label, 10.5, ink)
        }
        for (i, (panel, glyph, label, note)) in [
            (
                Panel::Clipboard,
                "\u{E77F}",
                "Clipboard",
                if s.watching {
                    "History on"
                } else {
                    "History off"
                },
            ),
            (
                Panel::Weather,
                "\u{E753}",
                "Weather",
                s.prefs.city.as_deref().unwrap_or("Choose a city"),
            ),
            (
                Panel::Profiles,
                "\u{E8B7}",
                "Workspaces",
                profiles::NAMES[s.profiles.current],
            ),
        ]
        .iter()
        .enumerate()
        {
            let y = 356. + i as f32 * 48.;
            let b = [16., y, 368., 43.];
            let hot = self.hit(b, Action::Open(*panel));
            self.c.rect(b, 12., if hot { p.hot } else { p.fade });
            self.glyph([18., y, 42., 43.], glyph, 16., p.ink);
            self.strong([62., y, 125., 43.], label, 12., p.ink);
            self.center([193., y, 155., 43.], note, 11., p.secondary);
            self.glyph([347., y, 31., 43.], "\u{E76C}", 12., p.secondary);
        }
    }
    pub(super) fn pin_menu(&mut self) {
        self.button([12., 10., 46., 44.], Action::RunPin, "\u{E8A7}");
        if let Some(path) = &self.s.context {
            self.button(
                [69., 10., 46., 44.],
                Action::PinEdit,
                if self.s.pins.iter().any(|p| p.path == *path) {
                    "\u{E77A}"
                } else {
                    "\u{E718}"
                },
            )
        }
        self.button(
            [126., 10., 46., 44.],
            Action::Open(Panel::Options),
            "\u{E713}",
        );
    }
    pub(super) fn windows(&mut self) {
        let p = self.p;
        let s = self.s;
        self.text([18., 12., 272., 38.], "Open windows", 16., p.ink);
        let start = s.window_page * 7;
        if start > 0 {
            self.button([300., 12., 36., 36.], Action::Page(-1), "\u{E76B}")
        }
        if s.running.len() > start + 7 {
            self.button([340., 12., 36., 36.], Action::Page(1), "\u{E76C}")
        }
        if s.running.is_empty() {
            self.center([18., 110., 364., 48.], "No open windows", 12., p.secondary)
        }
        for (i, (win, icon)) in s.running.iter().enumerate().skip(start).take(7) {
            let y = 54. + (i - start) as f32 * 48.;
            let b = [16., y, 282., 44.];
            if self.hit(b, Action::Switch(i)) {
                self.c.rect(b, 12., p.hot)
            }
            if let Some(ic) = icon {
                unsafe { self.c.icon(ic.raw(), 24., y + 10., 24.) }
            }
            self.text([57., y, 237., 44.], &win.title, 11., p.ink);
            self.button([301., y + 3., 38., 38.], Action::Snap(i, 0), "\u{E72B}");
            self.button([345., y + 3., 38., 38.], Action::Snap(i, 1), "\u{E72A}");
        }
    }
}
