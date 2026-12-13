//! Dewey: `SHL.SPC.210.101.DSK` — Space Agents section lists `system/agent` objects.

mod common;

use std::sync::{Arc, Mutex};

use central_plugin_sdk::SettingValue;
use slint::ComponentHandle;

#[path = "common/plugins.rs"]
mod plugins;

const AI: &str = "central-plugin-ai";

pub fn shl_spc_210_101_agents_section_lists_system_agents() {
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
        assert_eq!(agent.object_type, db_core::ObjectType::Agent);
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

        let section = common::labeled(&window, "SHL.SPC.210.101.DSK@!toggle");
        assert_eq!(section.len(), 1);
        let summary = common::accessible_text(section[0].accessible_value());
        assert!(summary.contains("Central agent"), "{summary}");

        let rows = common::labeled(&window, "SHL.SPC.210.201.DSK");
        assert_eq!(rows.len(), 1);
        assert_eq!(
            common::accessible_text(rows[0].accessible_value()),
            agent.id
        );
    });
}
