//! Central's optional AI plugin crate (`PLG.AIX`, CNTRL-F-028 / #187).

use agent::registration::{AgentTypeRegistration, AgentsSpaceSection};
use central_plugin_sdk::{
    export_plugin, ChannelRail, Commands, Host, Manifest, Panels, Plugin, PluginError,
    SettingValue, Settings, SpaceSection, StatusBar, Topbar, TypeRegistration,
};

export_plugin!(AiPlugin::default);

pub mod agent;
pub mod agt_ui;
pub mod assistant;
pub mod chrome;
pub mod mcp;
pub mod memory;
pub mod schedule_ui;
pub mod voice;

use chrome::AiChrome;

/// `PLG.AIX.010.101.COR` — AI plugin registration (manifest via `plugin.toml`).
pub struct AiPlugin {
    chrome: AiChrome,
}

impl Default for AiPlugin {
    fn default() -> Self {
        Self {
            chrome: AiChrome::default(),
        }
    }
}

impl AiPlugin {
    pub fn chrome(&self) -> &AiChrome {
        &self.chrome
    }
}

impl Plugin for AiPlugin {
    fn manifest(&self) -> &Manifest {
        plugin_manifest()
    }

    fn activate(&self, host: &dyn Host) -> Result<(), PluginError> {
        voice::app::register_voice_grantees(host)?;
        voice::app::conversation_turn::bind_conversation_sink();
        let voice = voice::central_talk_env::CentralTalkVoiceEnv::load();
        voice::central_talk_env::apply_to_process(&voice);
        voice::ui::apply_voice_env_file_if_present();
        voice::ui::spawn_embedded_voice_if_enabled();
        // Scheduled agent work (#145): on wake, keep every Schedule's Next run current. Due runs
        // wait for #143's dispatcher; nothing runs while AI is off.
        if matches!(
            host.setting(assistant::AI_ENABLED),
            Some(SettingValue::Bool(true))
        ) {
            let _ = agent::schedule::Scheduler::new(agent::schedule::this_device_id()).tick(
                host,
                None,
                chrono::Local::now().naive_local(),
            );
        }
        Ok(())
    }

    fn topbar(&self) -> Option<&dyn Topbar> {
        Some(&self.chrome)
    }
    fn channel_rail(&self) -> Option<&dyn ChannelRail> {
        Some(&self.chrome)
    }
    fn commands(&self) -> Option<&dyn Commands> {
        Some(&self.chrome)
    }
    fn status_bar(&self) -> Option<&dyn StatusBar> {
        Some(&self.chrome)
    }
    fn settings(&self) -> Option<&dyn Settings> {
        Some(&self.chrome)
    }
    fn panels(&self) -> Option<&dyn Panels> {
        Some(&self.chrome)
    }

    fn type_registration(&self) -> Option<&dyn TypeRegistration> {
        Some(&AgentTypeRegistration)
    }

    fn space_section(&self) -> Option<&dyn SpaceSection> {
        Some(&AgentsSpaceSection)
    }
}

/// `PLG.AIX.010.201` — when plugin settings have no AI flag, read `sprint33_ai.json`.
pub fn seed_ai_enabled_from_legacy(vault: &db_core::VaultManager, migrate: impl FnOnce(bool)) {
    if let Ok(legacy) = assistant::legacy_pref(vault) {
        if legacy.enabled {
            migrate(true);
        }
    }
}
