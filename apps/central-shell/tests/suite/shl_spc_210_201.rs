//! Dewey: `SHL.SPC.210.201.DSK` — clicking a space agent opens agent chat.

mod common;

use std::sync::{Arc, Mutex};

use central_plugin_sdk::SettingValue;
use slint::platform::PointerEventButton;
use slint::{ComponentHandle, Model};

#[path = "common/plugins.rs"]
mod plugins;

const AI: &str = "central-plugin-ai";

pub fn shl_spc_210_201_click_agent_opens_agent_chat() {
    common::run_shell(|window| async move {
        let (_dir, vault) = common::personal_vault();
        let agent = vault
            .create_object(
                common::SPACE,
                db_core::ObjectType::Agent,
                "Central agent",
                None,
            )
            .expect("agent");
        let vault = Arc::new(Mutex::new(vault));
        let (_cfg, runtime) = plugins::wire(&window, vec![central_plugin_ai::central_plugin()]);
        central_shell::plugin_ui::wire_plugin_ui(&window, runtime);
        runtime.connect_vault(vault.clone());
        runtime.install(AI).expect("install ai");
        runtime
            .set_setting(
                AI,
                central_plugin_ai::chrome::SETTINGS_AI,
                "ai_enabled",
                SettingValue::Bool(true),
            )
            .expect("ai on");
        let snapshot = {
            let v = vault.lock().expect("vault");
            common::reload(&v)
        };
        common::bind(&window, &snapshot);
        central_shell::plugin_ui::sync_all(&window, runtime.host());

        let rows = common::labeled(&window, "SHL.SPC.210.201.DSK");
        assert_eq!(rows.len(), 1);
        assert_eq!(
            common::accessible_text(rows[0].accessible_value()),
            agent.id
        );
        rows[0].single_click(PointerEventButton::Left).await;
        plugins::wait_until(|| {
            let sections = window
                .global::<central_shell::PluginUiBridge>()
                .get_space_sections();
            (0..sections.row_count()).any(|i| {
                sections.row_data(i).is_some_and(|s| {
                    s.plugin_id == AI
                        && s.section_id == "agents"
                        && s.active_row_id.as_str() == agent.id
                })
            })
        })
        .await;

        let bridge = window.global::<central_shell::CentralUiBridge>();
        assert_eq!(bridge.get_active_view_mode().to_string(), "agent_chat");
        assert_eq!(bridge.get_active_object().id.to_string(), agent.id);
    });
}
