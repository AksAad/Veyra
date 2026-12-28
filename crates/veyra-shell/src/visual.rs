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
    let engine = Engine::start().unwrap();
    let mut state = State::new(true);
    state.volume = os::volume(None);
    let mut screen = os::screens().into_iter().find(|m| m.primary).unwrap();
    state.search();
    state.metrics.sample();
    let dir = "../../docs/screens";
    std::fs::create_dir_all(dir).unwrap();
    for (name, theme, scale, panel) in [
        ("dark", Theme::Dark, 1., Panel::Home),
        ("light", Theme::Light, 1.5, Panel::Quick),
        ("apps", Theme::Dark, 1., Panel::Apps),
        ("day", Theme::Light, 1., Panel::Home),
        ("controls", Theme::Dark, 1., Panel::Quick),
        ("options", Theme::Light, 1., Panel::Options),
        ("weather", Theme::Light, 1., Panel::Weather),
        ("profile", Theme::Dark, 1., Panel::Profiles),
        ("system", Theme::Dark, 1., Panel::System),
        ("bar", Theme::Dark, 1.25, Panel::Closed),
    ] {
        screen.scale = scale;
        state.prefs.theme = theme;
        let mut bar = Bar::create(&engine, screen).unwrap();
        bar.render(&state).unwrap();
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
        bar.render(&state).unwrap();
        assert!(!bar.hidden);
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
