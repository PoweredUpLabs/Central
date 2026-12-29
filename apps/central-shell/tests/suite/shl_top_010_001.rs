//! Dewey: `SHL.TOP.010.001.DSK` — sticky horizontal top bar.

use i_slint_backend_testing::ElementHandle;
use slint::ComponentHandle;

fn near(actual: f32, expected: f32) -> bool {
    (actual - expected).abs() < 2.0
}

pub fn shl_top_010_001_sticky_topbar_layout() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralShell::new().expect("shell window");
        window.show().unwrap();
        window
            .window()
            .set_size(slint::LogicalSize::new(1680.0, 920.0));

        let bar: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.TOP.010.001.DSK").collect();
        assert_eq!(bar.len(), 1);
        assert_eq!(bar[0].accessible_value().as_deref(), Some("sticky"));
        assert!(
            near(bar[0].size().height, 40.0),
            "bar height {}",
            bar[0].size().height
        );
        assert!(
            bar[0].size().width > 400.0,
            "bar width {}",
            bar[0].size().width
        );

        let zone: Vec<_> =
            ElementHandle::find_by_element_id(&window, "CentralShell::zone-topbar").collect();
        let canvas: Vec<_> =
            ElementHandle::find_by_element_id(&window, "CentralShell::zone-canvas").collect();
        assert_eq!(zone.len(), 1);
        assert_eq!(canvas.len(), 1);
        assert!(
            near(zone[0].size().height, 40.0),
            "zone height {}",
            zone[0].size().height
        );
        // The bar spans the whole window, over the dock, the rails and the canvas.
        assert!(
            near(zone[0].size().width, 1680.0) && canvas[0].size().width < zone[0].size().width,
            "top bar {} spans the window, canvas {}",
            zone[0].size().width,
            canvas[0].size().width
        );

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
