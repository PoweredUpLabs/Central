//! Dewey: `MKT.STR.010.001.DSK` — Marketplace overlay frame.

mod common;

use slint::ComponentHandle;

#[test]
fn mkt_str_010_001_marketplace_overlay_frame() {
    i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralWin11Shell::new().expect("shell window");
        let bridge = window.global::<central_shell::CentralUiBridge>();
        window.show().unwrap();
        window
            .window()
            .set_size(slint::LogicalSize::new(1680.0, 960.0));

        assert!(!bridge.get_extension_library_open());
        assert_eq!(common::label_count(&window, "MKT.STR.010.001.DSK#text"), 0);

        bridge.set_extension_library_open(true);
        assert_eq!(common::label_count(&window, "MKT.STR.010.001.DSK#text"), 1);
        let size = common::label_size(&window, "MKT.STR.010.001.DSK#text");
        assert!(size.width > 700.0, "frame width {}", size.width);
        assert!(size.height > 500.0, "frame height {}", size.height);
        assert_eq!(
            common::label_value(&window, "MKT.STR.010.001.DSK#text"),
            "Central Marketplace|hubs"
        );

        common::click_label(&window, "MKT.STR.010.001.DSK@close").await;
        assert!(!bridge.get_extension_library_open());
        assert_eq!(common::label_count(&window, "MKT.STR.010.001.DSK#text"), 0);

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
