//! Dewey: `SHL.BNT.010.002.DSK` — responsive bento canvas and bento slot router.

use central_shell::dashboard::format_dashboard_route;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;

fn value(window: &central_shell::CentralShell, label: &str) -> String {
    let found: Vec<_> = dewey_select(window, label);
    assert_eq!(found.len(), 1, "{label}");
    found[0].accessible_value().unwrap_or_default().to_string()
}

pub fn shl_bnt_010_002_bento_canvas_routes_bento_slots() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralShell::new().expect("shell window");
        let dash = window.global::<central_shell::ShlBnt>();
        central_shell::dashboard::refresh_routed_slots(&dash);
        dash.set_open(true);
        window
            .window()
            .set_size(slint::LogicalSize::new(1680.0, 920.0));
        window.show().unwrap();

        let wide = value(&window, "SHL.BNT.010.002.DSK#text");
        let canvas: Vec<_> = dewey_select(&window, "SHL.BNT.010.002.DSK#text");
        let wide_width = canvas[0].size().width;
        assert!(wide_width >= 1000.0, "wide canvas {wide_width}");
        assert_eq!(wide, format_dashboard_route(wide_width, false, 0, 0, 0));

        for bento in [
            "SHL.BNT.310.101.DSK",
            "SHL.BNT.310.102.DSK",
            "SHL.BNT.310.104.DSK",
            "SHL.BNT.310.105.DSK",
        ] {
            let found: Vec<_> = dewey_select(&window, &format!("{bento}#text"));
            assert_eq!(found.len(), 1, "{bento} missing from the slot router");
        }
        let pinned: Vec<_> = dewey_select(&window, "SHL.BNT.310.103.DSK#text");
        assert!(
            pinned.is_empty(),
            "pinned-objects should stay hidden while pin-to is paused (#1150)"
        );

        window
            .window()
            .set_size(slint::LogicalSize::new(400.0, 1600.0));
        let command: Vec<_> = dewey_select(&window, "SHL.BNT.240.101.DSK@!open");
        command[0].single_click(PointerEventButton::Left).await;

        let canvas: Vec<_> = dewey_select(&window, "SHL.BNT.010.002.DSK#text");
        let width = canvas[0].size().width;
        let window_size = window.window().size();
        assert!(
            width < 700.0,
            "narrow canvas {width} wide {wide_width} window {}x{}",
            window_size.width,
            window_size.height
        );
        assert_eq!(
            canvas[0].accessible_value().unwrap().as_str(),
            format_dashboard_route(width, false, 0, 0, 0)
        );

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}

include!("support/dewey_select.rs");
