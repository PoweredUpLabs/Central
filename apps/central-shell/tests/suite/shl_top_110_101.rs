//! Dewey: `SHL.TOP.110.101.DSK` — breadcrumb trail display.

use i_slint_backend_testing::ElementHandle;
use slint::ComponentHandle;

pub fn shl_top_110_101_breadcrumb_trail_display() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralWin11Shell::new().expect("shell window");
        window.show().unwrap();
        let bridge = window.global::<central_shell::CentralUiBridge>();
        bridge.set_breadcrumb_trail("Personal Vault / Tasks / Write spec".into());

        let trail: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.TOP.110.101.DSK").collect();
        assert_eq!(trail.len(), 1);
        assert_eq!(
            trail[0].accessible_value().as_deref(),
            Some("Personal Vault / Tasks / Write spec")
        );

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
