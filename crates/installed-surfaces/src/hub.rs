use crate::error::InstalledSurfaceError;
use crate::space::{ensure_labeled_object, public_text, set_public_text, set_space_relay};
use db_core::{ObjectType, QueryCapability, VaultManager, Visibility};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HubFlow {
    pub host_space_id: String,
    pub member_space_id: String,
    pub relay_url: String,
    pub ucan_root_cid: String,
    pub hub_id: String,
    pub status_label: String,
}

pub fn host_and_join_custom_hub(
    vault: &VaultManager,
    hub_name: &str,
    relay_url: &str,
) -> Result<HubFlow, InstalledSurfaceError> {
    let hub_name = hub_name.trim();
    let relay_url = relay_url.trim();
    if hub_name.is_empty() {
        return Err(InstalledSurfaceError::EmptyHubName);
    }
    if relay_url.is_empty() {
        return Err(InstalledSurfaceError::EmptyHubRelay);
    }

    let hosted = vault.create_space(hub_name, false)?;
    let hosted = set_space_relay(vault, &hosted.space_id, relay_url)?;
    let member = vault.create_space(&format!("{hub_name} member"), true)?;
    let member = set_space_relay(vault, &member.space_id, relay_url)?;
    let hub_id = format!("hub:{}", hosted.space_id);
    let join_ucan = format!("ucan-join:{}:{}", hosted.ucan_root_cid, member.space_id);

    let host_connector = ensure_labeled_object(
        vault,
        &hosted.space_id,
        ObjectType::Connector,
        hub_name,
        "hub.cus.host",
    )?;
    set_public_text(vault, &host_connector, "role", "host")?;
    set_public_text(vault, &host_connector, "hub_id", &hub_id)?;
    set_public_text(vault, &host_connector, "ucan_root", &hosted.ucan_root_cid)?;
    set_public_text(vault, &host_connector, "relay_url", relay_url)?;

    let member_connector = ensure_labeled_object(
        vault,
        &member.space_id,
        ObjectType::Connector,
        hub_name,
        "hub.cus.member",
    )?;
    set_public_text(vault, &member_connector, "role", "member")?;
    set_public_text(vault, &member_connector, "hub_id", &hub_id)?;
    set_public_text(vault, &member_connector, "join_ucan", &join_ucan)?;
    set_public_text(vault, &member_connector, "relay_url", relay_url)?;

    Ok(HubFlow {
        host_space_id: hosted.space_id.clone(),
        member_space_id: member.space_id.clone(),
        relay_url: relay_url.to_string(),
        ucan_root_cid: hosted.ucan_root_cid.clone(),
        hub_id,
        status_label: format!("hosted:{};joined:{}", hosted.space_id, member.space_id),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Dewey: `HUB.CUS.010.401.DSK`
    #[test]
    fn hub_cus_010_401_custom_hub_join_host() {
        let dir = tempfile::tempdir().unwrap();
        let vault = VaultManager::init_or_load(dir.path()).unwrap();
        assert!(
            host_and_join_custom_hub(&vault, "  ", "https://relay.central.local/custom").is_err()
        );
        let flow =
            host_and_join_custom_hub(&vault, "Custom Hub", "https://relay.central.local/custom")
                .unwrap();
        assert!(flow.status_label.starts_with("hosted:space-"));
        assert!(flow
            .status_label
            .contains(&format!(";joined:{}", flow.member_space_id)));
        assert!(flow.hub_id.starts_with("hub:space-"));

        let spaces = vault.list_spaces().unwrap();
        let host = spaces
            .iter()
            .find(|space| space.space_id == flow.host_space_id)
            .unwrap();
        assert_eq!(host.visibility, Visibility::SharedSpace);
        assert_eq!(
            host.relay_url.as_deref(),
            Some("https://relay.central.local/custom")
        );
        let member = spaces
            .iter()
            .find(|space| space.space_id == flow.member_space_id)
            .unwrap();
        assert_eq!(member.visibility, Visibility::Private);
        assert_eq!(member.relay_url.as_deref(), host.relay_url.as_deref());

        let member_docs = vault
            .query_objects(
                &flow.member_space_id,
                Some(&ObjectType::Connector),
                &[],
                Some(&QueryCapability::owner()),
            )
            .unwrap();
        assert_eq!(public_text(&member_docs[0], "role"), Some("member"));
        assert!(public_text(&member_docs[0], "join_ucan")
            .unwrap()
            .contains(&flow.ucan_root_cid));
    }
}
