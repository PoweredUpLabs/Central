//! Dewey: `SHL.TTL.410.102.DSK` — window menu.

use i_slint_backend_testing::ElementHandle;
use slint::ComponentHandle;

/// Dewey: `SHL.TTL.410.102.DSK`
pub fn shl_ttl_410_102_window_menu() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralShell::new().expect("shell window");
        window.show().unwrap();
        let find = |value: &str| {
            ElementHandle::find_by_accessible_label(&window, "SHL.TTL.410.102.DSK")
                .find(|e| e.accessible_value().as_deref() == Some(value))
        };

        find("closed")
            .expect("button")
            .invoke_accessible_default_action();
        let tabs = find("show-tab-bar").expect("menu row");
        // Off by default: the Home frame has no tab bar (Powerline's instruction).
        assert_eq!(tabs.accessible_checked(), Some(false));
        tabs.invoke_accessible_default_action();
        assert_eq!(
            find("show-tab-bar").and_then(|e| e.accessible_checked()),
            Some(true)
        );
        assert!(find("previous-tab").is_some() && find("full-screen").is_some());

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
