//! Dewey: `SHL.TOP.110.101.DSK` — the breadcrumb trail; the top bar shows the title instead.

use i_slint_backend_testing::ElementHandle;
use slint::ComponentHandle;

pub fn shl_top_110_101_breadcrumb_trail_display() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralShell::new().expect("shell window");
        window.show().unwrap();
        let bridge = window.global::<central_shell::CentralUiBridge>();
        // An object with no title yet must not leave an empty last crumb.
        let untitled = central_shell::breadcrumb_trail(["Vault", "Notes", ""].into_iter());
        assert_eq!(untitled, "Vault / Notes / Untitled");
        bridge.set_breadcrumb_trail("Personal Vault / Tasks / Write spec".into());
        bridge.set_breadcrumb_current("Write spec".into());

        // The top bar shows no breadcrumb trail, only the centred title.
        assert_eq!(
            ElementHandle::find_by_accessible_label(&window, "SHL.TOP.110.101.DSK").count(),
            0
        );
        let title: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.TOP.120.501.DSK").collect();
        assert_eq!(title.len(), 1);
        assert_eq!(title[0].accessible_value().as_deref(), Some("Write spec"));

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
