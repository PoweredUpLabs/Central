//! Dewey: `SHL.SET.230.203.DSK` — Settings > API keys shows each key's agent
//! name, tier and permissions, a port field, and lets the owner change both.

use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;

const CODE: &str = "SHL.SET.230.203.DSK";

fn values(window: &central_shell::SettingsApiHost) -> Vec<String> {
    ElementHandle::find_by_accessible_label(window, CODE)
        .filter_map(|el| el.accessible_value().map(|v| v.to_string()))
        .collect()
}

pub fn shl_set_230_203_agent_name_tier_scopes_and_port() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::SettingsApiHost::new().expect("settings api host");
        window
            .window()
            .set_size(slint::LogicalSize::new(480.0, 1400.0));
        central_shell::wire_settings_api_host(&window).expect("wire settings api");
        window.show().unwrap();

        let v = values(&window);
        assert!(v.iter().any(|x| x == "port:47231"), "port field: {v:?}");
        let key_row = v
            .iter()
            .find(|x| x.starts_with("key:"))
            .expect("key row with agent name");
        assert!(
            key_row.ends_with(":Claude:Public remote"),
            "agent name and tier: {key_row}"
        );
        let key_id = key_row.split(':').nth(1).unwrap().to_string();

        // Default cloud grant: read on, write and private off.
        let toggles: Vec<_> = ElementHandle::find_by_accessible_label(&window, CODE)
            .filter(|el| {
                el.accessible_value()
                    .is_some_and(|v| v.starts_with(&format!("scope:{key_id}:")))
            })
            .collect();
        assert_eq!(toggles.len(), 4);
        let checked = |scope: &str| {
            ElementHandle::find_by_accessible_label(&window, CODE)
                .find(|el| {
                    el.accessible_value().as_deref() == Some(&*format!("scope:{key_id}:{scope}"))
                })
                .and_then(|el| el.accessible_checked())
                .unwrap_or(false)
        };
        assert!(checked("objects:read"));
        assert!(!checked("tasks:write"));
        assert!(!checked("private:read"));

        // Grant tasks:write.
        let tasks = ElementHandle::find_by_accessible_label(&window, CODE)
            .find(|el| {
                el.accessible_value().as_deref() == Some(&*format!("scope:{key_id}:tasks:write"))
            })
            .unwrap();
        tasks.single_click(PointerEventButton::Left).await;
        assert!(checked("tasks:write"), "tasks:write granted");

        // Public remote can never get private:read.
        let private = ElementHandle::find_by_accessible_label(&window, CODE)
            .find(|el| {
                el.accessible_value().as_deref() == Some(&*format!("scope:{key_id}:private:read"))
            })
            .unwrap();
        private.single_click(PointerEventButton::Left).await;
        assert!(!checked("private:read"));

        // Port: invalid shows an error and keeps the old port; valid saves it.
        window
            .global::<central_shell::SettingsApiBridge>()
            .invoke_set_port("80".into());
        let bridge = window.global::<central_shell::SettingsApiBridge>();
        assert!(!bridge.get_port_error().is_empty());
        assert_eq!(bridge.get_port_text(), "47231");
        bridge.invoke_set_port("48123".into());
        assert!(
            bridge.get_port_error().is_empty(),
            "{}",
            bridge.get_port_error()
        );
        assert_eq!(bridge.get_port_text(), "48123");
        assert_eq!(bridge.get_bind_label(), "127.0.0.1:48123");

        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}
