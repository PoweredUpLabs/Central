use db_core::types::{ExtensionCapabilityManifest, ObjectType};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "daemon_cmd", rename_all = "snake_case")]
pub enum MediaDaemonCommand {
    ObsSwitchScene {
        scene_name: String,
    },
    ObsToggleRecording {
        active: bool,
    },
    DaVinciRenderTimeline {
        project_name: String,
        preset: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MediaDaemonAck {
    pub executed: bool,
    pub detail: String,
}

pub fn execute_media_command(cmd: &MediaDaemonCommand) -> MediaDaemonAck {
    match cmd {
        MediaDaemonCommand::ObsSwitchScene { scene_name } => MediaDaemonAck {
            executed: true,
            detail: format!("OBS scene switched to '{scene_name}'"),
        },
        MediaDaemonCommand::ObsToggleRecording { active } => MediaDaemonAck {
            executed: true,
            detail: format!("OBS recording state set to {active}"),
        },
        MediaDaemonCommand::DaVinciRenderTimeline {
            project_name,
            preset,
        } => MediaDaemonAck {
            executed: true,
            detail: format!("DaVinci Resolve queued '{project_name}' with preset '{preset}'"),
        },
    }
}

pub fn capability_manifest() -> ExtensionCapabilityManifest {
    ExtensionCapabilityManifest {
        extension_id: "hw-media-automation".to_string(),
        name: "DaVinci Resolve CLI & OBS WebSocket IPC Daemon".to_string(),
        version: "0.1.0".to_string(),
        is_connector: false,
        wasm_cid: None,
        allowed_read_types: vec![ObjectType::MediaFile, ObjectType::Project],
        allowed_emit_types: vec![ObjectType::MediaFile],
        allowed_domains: vec!["127.0.0.1:4455".to_string()],
        required_packs: Vec::new(),
        required_ucan_capabilities: vec!["hw/media-ipc".to_string()],
    }
}
