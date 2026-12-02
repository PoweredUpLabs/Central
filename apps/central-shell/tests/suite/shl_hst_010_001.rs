//! Dewey: `SHL.HST.010.001.DSK` — 4-zone window frame and splitter geometry.

use i_slint_backend_testing::ElementHandle;
use slint::ComponentHandle;

fn near(actual: f32, expected: f32) -> bool {
    (actual - expected).abs() < 2.0
}

pub fn shl_hst_010_001_four_zone_window_frame() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralWin11Shell::new().expect("shell window");
        window.show().unwrap();

        let frame: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.HST.010.001.DSK").collect();
        assert_eq!(frame.len(), 1);
        assert_eq!(frame[0].accessible_value().as_deref(), Some("zones:4"));
        assert!(
            frame[0].size().width >= 1000.0,
            "frame width {}",
            frame[0].size().width
        );

        let channels: Vec<_> =
            ElementHandle::find_by_element_id(&window, "CentralWin11Shell::zone-channels")
                .collect();
        let space: Vec<_> =
            ElementHandle::find_by_element_id(&window, "CentralWin11Shell::zone-space").collect();
        let topbar: Vec<_> =
            ElementHandle::find_by_element_id(&window, "CentralWin11Shell::zone-topbar").collect();
        let canvas: Vec<_> =
            ElementHandle::find_by_element_id(&window, "CentralWin11Shell::zone-canvas").collect();
        assert_eq!(channels.len(), 1);
        assert_eq!(space.len(), 1);
        assert_eq!(topbar.len(), 1);
        assert_eq!(canvas.len(), 1);

        assert!(
            near(channels[0].size().width, 200.0),
            "channels width {}",
            channels[0].size().width
        );
        assert!(
            near(space[0].size().width, 240.0),
            "space width {}",
            space[0].size().width
        );
        assert!(
            near(topbar[0].size().height, 44.0),
            "topbar height {}",
            topbar[0].size().height
        );
        assert!(
            canvas[0].size().width > 400.0,
            "canvas width {}",
            canvas[0].size().width
        );

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
