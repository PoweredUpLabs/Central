use crate::error::InstalledSurfaceError;
use crate::space::{ensure_labeled_object, public_text, set_public_text, PERSONAL_SPACE};
use db_core::{ObjectType, QueryCapability, VaultManager};
use hw_media_automation::{execute_media_command, MediaDaemonCommand};

pub const MEDIA_STATUS_LABEL: &str = "executed:obs-scene;davinci-render";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediaIpcReport {
    pub ipc_detail: String,
    pub status_label: String,
}

pub fn run_media_sample(
    vault: &VaultManager,
    space_id: &str,
) -> Result<MediaIpcReport, InstalledSurfaceError> {
    let scene = execute_media_command(&MediaDaemonCommand::ObsSwitchScene {
        scene_name: "Program".to_string(),
    });
    let render = execute_media_command(&MediaDaemonCommand::DaVinciRenderTimeline {
        project_name: "Central Cut".to_string(),
        preset: "Master".to_string(),
    });
    let ipc_detail = format!("{};{}", scene.detail, render.detail);
    let object_id = ensure_labeled_object(
        vault,
        space_id,
        ObjectType::Connector,
        "Media automation",
        "plg.med.ipc",
    )?;
    set_public_text(vault, &object_id, "ipc_detail", &ipc_detail)?;
    debug_assert!(scene.executed && render.executed);
    Ok(MediaIpcReport {
        ipc_detail,
        status_label: MEDIA_STATUS_LABEL.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Dewey: `PLG.MED.610.201.DSK`
    #[test]
    fn plg_med_610_201_media_automation_ipc() {
        let dir = tempfile::tempdir().unwrap();
        let vault = VaultManager::init_or_load(dir.path()).unwrap();
        let report = run_media_sample(&vault, PERSONAL_SPACE).unwrap();
        assert_eq!(report.status_label, MEDIA_STATUS_LABEL);
        assert!(report
            .ipc_detail
            .contains("OBS scene switched to 'Program'"));
        assert!(report
            .ipc_detail
            .contains("DaVinci Resolve queued 'Central Cut' with preset 'Master'"));

        let connectors = vault
            .query_objects(
                PERSONAL_SPACE,
                Some(&ObjectType::Connector),
                &[],
                Some(&QueryCapability::owner()),
            )
            .unwrap();
        let media = connectors
            .iter()
            .find(|doc| public_text(doc, "surface_key") == Some("plg.med.ipc"))
            .unwrap();
        assert_eq!(
            public_text(media, "ipc_detail"),
            Some(report.ipc_detail.as_str())
        );
    }
}
