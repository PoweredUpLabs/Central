//! Dewey: `SHL.TTL.410.103.DSK` — recently opened.

use i_slint_backend_testing::ElementHandle;
use slint::ComponentHandle;

/// Dewey: `SHL.TTL.410.103.DSK`
pub fn shl_ttl_410_103_recently_opened() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralShell::new().expect("shell window");
        window.show().unwrap();
        let find = |value: &str| {
            ElementHandle::find_by_accessible_label(&window, "SHL.TTL.410.103.DSK")
                .find(|e| e.accessible_value().as_deref() == Some(value))
        };

        // Opened from the More menu's "Recently opened" row.
        ElementHandle::find_by_accessible_label(&window, "SHL.TTL.410.102.DSK")
            .next()
            .expect("More button")
            .invoke_accessible_default_action();
        let (ready, menu) = tokio::sync::oneshot::channel::<()>();
        slint::Timer::single_shot(std::time::Duration::from_millis(80), move || {
            let _ = ready.send(());
        });
        menu.await.expect("timer");

        find("closed")
            .expect("row")
            .invoke_accessible_default_action();
        // The menu is built on the next turn of the event loop.
        let (ready, opened) = tokio::sync::oneshot::channel::<()>();
        slint::Timer::single_shot(std::time::Duration::from_millis(80), move || {
            let _ = ready.send(());
        });
        opened.await.expect("timer");
        assert!(
            ElementHandle::find_by_accessible_label(&window, "Nothing opened yet")
                .next()
                .is_some(),
            "the recently opened menu shows"
        );

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
