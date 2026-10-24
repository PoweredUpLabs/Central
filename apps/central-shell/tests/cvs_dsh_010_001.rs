//! Dewey: `CVS.DSH.010.001.DSK` — responsive bento canvas and widget slot router.

use central_shell::dashboard::format_dashboard_route;
use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;

fn value(window: &central_shell::CentralWin11Shell, label: &str) -> String {
    let found: Vec<_> = ElementHandle::find_by_accessible_label(window, label).collect();
    assert_eq!(found.len(), 1, "{label}");
    found[0]
        .accessible_value()
        .unwrap_or_default()
        .to_string()
}

#[test]
fn cvs_dsh_010_001_bento_canvas_routes_widget_slots() {
    i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralWin11Shell::new().expect("shell window");
        let dash = window.global::<central_shell::CvsDsh>();
        dash.set_open(true);
        window
            .window()
            .set_size(slint::LogicalSize::new(1680.0, 920.0));
        window.show().unwrap();

        let wide = value(&window, "CVS.DSH.010.001.DSK");
        let canvas: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "CVS.DSH.010.001.DSK").collect();
        let wide_width = canvas[0].size().width;
        assert!(wide_width >= 1000.0, "wide canvas {wide_width}");
        assert_eq!(wide, format_dashboard_route(wide_width, false, 0, 0, 0));

        for widget in [
            "CVS.DSH.310.101.DSK",
            "CVS.DSH.310.102.DSK",
            "CVS.DSH.310.103.DSK",
            "CVS.DSH.310.104.DSK",
            "CVS.DSH.310.105.DSK",
        ] {
            let found: Vec<_> = ElementHandle::find_by_accessible_label(&window, widget).collect();
            assert_eq!(found.len(), 1, "{widget} missing from the slot router");
        }

        window
            .window()
            .set_size(slint::LogicalSize::new(400.0, 1600.0));
        let command: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "CVS.DSH.210.101.DSK").collect();
        command[0].single_click(PointerEventButton::Left).await;

        let canvas: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "CVS.DSH.010.001.DSK").collect();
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
