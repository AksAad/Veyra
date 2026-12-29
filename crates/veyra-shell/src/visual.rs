use super::*;

#[test]
#[ignore = "Opens real layered windows on an interactive Windows desktop"]
fn capture() {
    unsafe {
        CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32);
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let class = WNDCLASSW {
            lpfnWndProc: Some(procedure),
            hInstance: GetModuleHandleW(null()),
            lpszClassName: CLASS,
            ..Default::default()
        };
        assert_ne!(RegisterClassW(&class), 0);
    }
    let _queue = os::glass::start();
    let engine = Engine::start().unwrap();
    let mut state = State::new(true);
    state.volume = os::volume(None);
    let mut screen = os::screens().into_iter().find(|m| m.primary).unwrap();
    state.brightness = std::thread::spawn({
        let id = screen.id as usize;
        move || os::brightness(id, None)
    })
    .join()
    .unwrap();
    println!("Brightness supported {}", state.brightness.is_some());
    state.search();
    for _ in 0..14 {
        state.metrics.sample();
        std::thread::sleep(std::time::Duration::from_millis(75));
    }
    let dir = "../../docs/screens";
    std::fs::create_dir_all(dir).unwrap();
    for (name, theme, scale, panel) in [
        ("dark", Theme::Dark, 1., Panel::Home),
        ("light", Theme::Light, 1.5, Panel::Quick),
        ("apps", Theme::Dark, 1., Panel::Apps),
        ("day", Theme::Light, 1., Panel::Home),
        ("controls", Theme::Dark, 1., Panel::Quick),
        ("clipboard", Theme::Dark, 1., Panel::Clipboard),
        ("guide", Theme::Light, 1., Panel::Guide),
        ("options", Theme::Light, 1., Panel::Options),
        ("city", Theme::Dark, 1., Panel::City),
        ("weather", Theme::Light, 1., Panel::Weather),
        ("profile", Theme::Dark, 1., Panel::Profiles),
        ("system", Theme::Dark, 1., Panel::System),
        ("islands", Theme::Dark, 1., Panel::Closed),
        ("hover", Theme::Dark, 1.25, Panel::Closed),
        ("bar", Theme::Dark, 1.25, Panel::Closed),
    ] {
        state.prefs.network = name == "islands";
        state.prefs.active_time = name == "islands";
        state.prefs.desktop = name == "islands";
        screen.scale = scale;
        state.prefs.theme = theme;
        let mut bar = Bar::create(&engine, screen).unwrap();
        bar.render(&state).unwrap();
        // Exercise the actual button rectangles as both pointer and keyboard targets.
        // Repeated actions (the clock and the Home pill) must stay distinct.
        let work = [
            (screen.work.right - screen.work.left) as f32 / scale,
            (screen.work.bottom - screen.work.top) as f32 / scale,
        ];
        for i in 0..bar.targets.len() {
            let ([x, y, w, h], action) = bar.targets[i];
            let pointer = (((x + w * 0.5) * scale).round() as isize)
                | ((((y + h * 0.5) * scale).round() as isize) << 16);
            assert_eq!(bar.hit(pointer), Some(action), "{name} target {i}");
            let expected = bar.last_origin + x + w * 0.5;
            bar.anchor = -1.;
            bar.locate(Some(pointer));
            assert!((bar.anchor - expected).abs() < 0.01);
            bar.selected = i;
            bar.anchor = -1.;
            bar.locate(None);
            assert!((bar.anchor - expected).abs() < 0.01);
            if let Action::Open(menu) = action {
                let flyout = veyra_core::Popup::place(work, bar.anchor, menu.size(), false);
                assert!((flyout.top + flyout.height - (work[1] - 74.)).abs() < 0.01);
                let center = flyout.left + flyout.width / 2.;
                assert!(
                    (center - expected).abs() < 0.01
                        || (flyout.left - 16.).abs() < 0.01
                        || (flyout.left + flyout.width + 16. - work[0]).abs() < 0.01
                );
            }
        }
        bar.selected = 0;
        let original: Vec<_> = bar
            .targets
            .iter()
            .map(|([x, _, _, _], a)| (x + bar.last_origin, *a))
            .collect();
        if panel != Panel::Closed {
            let idx = bar
                .targets
                .iter()
                .rposition(|(_, a)| *a == Action::Open(panel));
            if let Some(i) = idx {
                bar.selected = i;
                bar.locate(None);
            } else {
                bar.anchor = (screen.work.right - screen.work.left) as f32 / (2. * scale)
            }
        }
        bar.panel(panel);
        state.prefs.motion = name == "hover";
        if name == "hover" {
            bar.selected = bar
                .targets
                .iter()
                .position(|(_, a)| *a == Action::Pin(1))
                .unwrap();
            bar.locate(None);
            bar.hover = Some(Action::Pin(1));
            for _ in 0..15 {
                bar.last = Instant::now() - std::time::Duration::from_millis(18);
                bar.render(&state).unwrap();
            }
        }
        bar.render(&state).unwrap();
        assert!(!bar.hidden);
        println!("DWM glass {}", bar.glass.is_some());
        assert_eq!(bar.targets.len() - bar.panel_count, original.len());
        for (([x, _, _, _], a), (old, action)) in
            bar.targets[bar.panel_count..].iter().zip(original)
        {
            assert_eq!(*a, action);
            assert!((x + bar.last_origin - old).abs() < 0.1);
        }
        assert!(
            bar.surface
                .as_ref()
                .unwrap()
                .snapshot(&format!("{dir}/{name}.png"))
        );
        let start = Instant::now();
        for _ in 0..8 {
            bar.render(&state).unwrap();
        }
        println!("{name} mean frame {:?}", start.elapsed() / 8);
        assert!(
            bar.targets
                .iter()
                .all(|([x, y, w, h], _)| *x >= 0. && *y >= 0. && *w > 0. && *h > 0.)
        );
    }
    unsafe {
        CoUninitialize();
    }
}
