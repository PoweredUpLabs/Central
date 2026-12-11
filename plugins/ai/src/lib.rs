//! Central's optional AI plugin crate (`PLG.AIX`, CNTRL-F-028 / #187).
//!
//! Everything AI lives here so the core app builds and runs with none of it.
//! The shell links this crate only with its `plugin-ai` cargo feature.

use central_plugin_sdk::{export_plugin, Host, Plugin, PluginError};

export_plugin!(AiPlugin::default);

pub mod agent;
pub mod mcp;
pub mod voice;

/// `PLG.AIX.010.101.COR` — AI plugin registration (manifest via `plugin.toml`).
#[derive(Default)]
pub struct AiPlugin;

impl Plugin for AiPlugin {
    fn manifest(&self) -> &central_plugin_sdk::Manifest {
        plugin_manifest()
    }

    fn activate(&self, _host: &dyn Host) -> Result<(), PluginError> {
        voice::ui::apply_voice_env_file_if_present();
        voice::ui::spawn_embedded_voice_if_enabled();
        Ok(())
    }
}
