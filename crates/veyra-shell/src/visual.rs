use super::*;

#[test]
#[ignore = "Opens real layered windows on an interactive Windows desktop"]
fn capture() {
    unsafe {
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
    let mut screen = os::screens().into_iter().find(|m| m.primary).unwrap();
    let dir = "../../docs/screens";
    std::fs::create_dir_all(dir).unwrap();
    for (name, theme, scale, panel) in [
        ("dark", Theme::Dark, 1., Panel::Home),
        ("light", Theme::Light, 1.5, Panel::Quick),
        ("bar", Theme::Dark, 1.25, Panel::Closed),
    ] {
        screen.scale = scale;
        state.prefs.theme = theme;
        let mut bar = Bar::create(&engine, screen).unwrap();
        bar.panel(panel);
        bar.render(&state).unwrap();
        assert!(!bar.hidden);
        assert!(
            bar.surface
                .as_ref()
                .unwrap()
                .snapshot(&format!("{dir}/{name}.png"))
        );
        let start = Instant::now();
        for _ in 0..25 {
            bar.render(&state).unwrap();
        }
        println!("{name} mean frame {:?}", start.elapsed() / 25);
        assert!(
            bar.targets
                .iter()
                .all(|([x, y, w, h], _)| *x >= 0. && *y >= 0. && *w > 0. && *h > 0.)
        );
    }
}
