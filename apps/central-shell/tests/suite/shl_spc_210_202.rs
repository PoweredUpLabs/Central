//! Dewey: `SHL.SPC.210.202.DSK` — New Agent creates a `system/agent` object.

mod common;

use std::sync::{Arc, Mutex};

use central_plugin_sdk::SettingValue;
use slint::ComponentHandle;

#[path = "common/plugins.rs"]
mod plugins;

const AI: &str = "central-plugin-ai";

pub fn shl_spc_210_202_new_agent_creates_system_agent() {
    common::run_shell(|window| async move {
        let (_dir, vault) = common::personal_vault();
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

        let object_id = runtime
            .host()
            .space_section_create(AI, common::SPACE, "Pepper")
            .expect("plugin creates agent");

        let mut snapshot = {
            let mut v = vault.lock().expect("vault");
            let mut snap = common::reload(&v);
            snap.apply_intent_with_vault(
                &mut v,
                &ui_bridge::UiIntent::OpenObject {
                    object_id: object_id.clone(),
                },
            );
            snap.active_view_mode_str = "agent_chat".to_string();
            snap
        };
        central_shell::focus_agent_chat(
            &window,
            &vault.lock().expect("vault"),
            &object_id,
        );
        common::bind(&window, &snapshot);
        central_shell::plugin_ui::sync_all(&window, runtime.host());

        assert!(
            !common::labeled(&window, "SHL.SPC.210.202.DSK@closed").is_empty(),
            "Agents add control"
        );
        let summary =
            common::accessible_text(common::labeled(&window, "SHL.SPC.210.101.DSK@!toggle")[0]
                .accessible_value());
        assert!(summary.contains("Pepper"), "{summary}");

        let bridge = window.global::<central_shell::CentralUiBridge>();
        assert_eq!(bridge.get_active_view_mode().to_string(), "agent_chat");
        assert_eq!(bridge.get_active_object().id.to_string(), object_id);
    });
}