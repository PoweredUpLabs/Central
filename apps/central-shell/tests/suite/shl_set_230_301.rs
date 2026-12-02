//! Dewey: `SHL.SET.230.301.DSK` — settings lists keys, pairs via challenge, revokes one.

use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;

pub fn shl_set_230_301_keys_ui() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::SettingsApiHost::new().expect("settings api host");
        window
            .window()
            .set_size(slint::LogicalSize::new(480.0, 720.0));
        central_shell::wire_settings_api_host(&window).expect("wire settings api");
        window.show().unwrap();

        let labeled: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.SET.230.301.DSK").collect();
        assert!(
            labeled.len() >= 3,
            "expected challenge, keys summary, and actions; got {}",
            labeled.len()
        );

        let summary = labeled
            .iter()
            .find_map(|el| {
                el.accessible_value()
                    .filter(|v| v.starts_with("keys:"))
                    .map(|v| v.to_string())
            })
            .expect("keys summary");
        assert!(
            summary.starts_with("keys:") && summary != "keys:0",
            "expected seeded key list, got {summary}"
        );

        let challenge = labeled
            .iter()
            .find_map(|el| {
                el.accessible_value()
                    .filter(|v| v.starts_with("challenge:"))
                    .map(|v| v.to_string())
            })
            .expect("challenge");
        assert_eq!(challenge.len(), "challenge:0000".len());

        let refresh = labeled
            .iter()
            .find(|el| el.accessible_value().as_deref() == Some("refresh-challenge"))
            .expect("refresh control");
        refresh.single_click(PointerEventButton::Left).await;

        let after: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.SET.230.301.DSK").collect();
        let challenge2 = after
            .iter()
            .find_map(|el| {
                el.accessible_value()
                    .filter(|v| v.starts_with("challenge:"))
                    .map(|v| v.to_string())
            })
            .expect("challenge after refresh");
        assert_ne!(challenge, challenge2);

        let revoke = after
            .iter()
            .find(|el| {
                el.accessible_value()
                    .as_deref()
                    .is_some_and(|v| v.starts_with("revoke:"))
            })
            .expect("revoke control");
        revoke.single_click(PointerEventButton::Left).await;

        let final_labels: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.SET.230.301.DSK").collect();
        let summary2 = final_labels
            .iter()
            .find_map(|el| {
                el.accessible_value()
                    .filter(|v| v.starts_with("keys:"))
                    .map(|v| v.to_string())
            })
            .expect("keys summary after revoke");
        assert_eq!(summary2, "keys:0");

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
