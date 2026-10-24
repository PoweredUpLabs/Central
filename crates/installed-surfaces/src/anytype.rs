use crate::error::InstalledSurfaceError;
use crate::seal::{open_connector_secret, seal_connector_secret};
use crate::space::{
    ensure_labeled_object, private_text, public_text, set_private_text, set_public_text,
    PERSONAL_SPACE,
};
use conn_anytype_mcp::{
    spawn_mock_anytype_server, AnytypeLocalClient, AnytypeMcpToolCall, AnytypeMcpToolOutcome,
    MockAnytypeServerState,
};
use db_core::{ObjectType, QueryCapability, VaultManager};

const PURPOSE: &str = "plg.atp";
const APP_NAME: &str = "Central";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnytypeConnectReport {
    pub space_count: usize,
    pub imported: usize,
    pub status_label: String,
}

pub async fn spawn_anytype_fixture() -> Result<(String, String), std::io::Error> {
    let state = MockAnytypeServerState::default();
    let code = state.expected_code.clone();
    let base_url = spawn_mock_anytype_server(state).await?;
    Ok((base_url, code))
}

pub async fn connect_anytype_mcp(
    vault: &VaultManager,
    space_id: &str,
    base_url: &str,
    auth_code: &str,
) -> Result<AnytypeConnectReport, InstalledSurfaceError> {
    let base_url = base_url.trim();
    let auth_code = auth_code.trim();
    if base_url.is_empty() {
        return Err(InstalledSurfaceError::EmptyAnytypeUrl);
    }
    if auth_code.is_empty() {
        return Err(InstalledSurfaceError::EmptyAnytypeCode);
    }

    let mut client = AnytypeLocalClient::new(base_url);
    let challenge = client.request_auth_challenge(APP_NAME).await?;
    let api_key = client
        .exchange_challenge_for_api_key(&challenge.challenge_id, auth_code)
        .await?;
    let spaces = expect_spaces(
        client
            .execute_mcp_tool(&AnytypeMcpToolCall::AnytypeListSpaces, None)
            .await?,
    )?;
    let remote_space = spaces
        .first()
        .ok_or(InstalledSurfaceError::NoAnytypeSpaces)?;
    let objects = expect_objects(
        client
            .execute_mcp_tool(
                &AnytypeMcpToolCall::AnytypeSearchObjects {
                    space_id: remote_space.id.clone(),
                    query: String::new(),
                    types: Vec::new(),
                    limit: 8,
                },
                None,
            )
            .await?,
    )?;

    let sealed = seal_connector_secret(vault.public_key_hex(), PURPOSE, &api_key)?;
    let connector_id = ensure_labeled_object(
        vault,
        space_id,
        ObjectType::Connector,
        "Anytype",
        "plg.atp.client",
    )?;
    set_public_text(vault, &connector_id, "connector", "anytype")?;
    set_public_text(vault, &connector_id, "base_url", base_url)?;
    set_private_text(vault, &connector_id, "sealed_secret", &sealed.pack())?;

    for object in &objects {
        let object_id = ensure_labeled_object(
            vault,
            space_id,
            ObjectType::Note,
            &object.name,
            &format!("plg.atp.{}", object.id),
        )?;
        set_public_text(vault, &object_id, "source_type", &object.type_key)?;
        set_public_text(vault, &object_id, "source_space", &object.space_id)?;
        if let Some(body) = &object.markdown_body {
            set_public_text(vault, &object_id, "entry_body", body)?;
        }
        set_public_text(
            vault,
            &object_id,
            "surface_key",
            &format!("plg.atp.{}", object.id),
        )?;
    }

    Ok(AnytypeConnectReport {
        space_count: spaces.len(),
        imported: objects.len(),
        status_label: format!(
            "mcp:anytype_list_spaces+anytype_search_objects;spaces:{};imported:{}",
            spaces.len(),
            objects.len()
        ),
    })
}

fn expect_spaces(
    outcome: AnytypeMcpToolOutcome,
) -> Result<Vec<conn_anytype_mcp::AnytypeSpaceDto>, InstalledSurfaceError> {
    match outcome {
        AnytypeMcpToolOutcome::SpacesList { spaces } => Ok(spaces),
        AnytypeMcpToolOutcome::TypesList { .. }
        | AnytypeMcpToolOutcome::PropertiesList { .. }
        | AnytypeMcpToolOutcome::ObjectsSearchResults { .. }
        | AnytypeMcpToolOutcome::ObjectDetail { .. }
        | AnytypeMcpToolOutcome::SpaceImported { .. } => {
            Err(InstalledSurfaceError::UnexpectedAnytypeTool)
        }
    }
}

fn expect_objects(
    outcome: AnytypeMcpToolOutcome,
) -> Result<Vec<conn_anytype_mcp::AnytypeObjectDto>, InstalledSurfaceError> {
    match outcome {
        AnytypeMcpToolOutcome::ObjectsSearchResults { objects } => Ok(objects),
        AnytypeMcpToolOutcome::SpacesList { .. }
        | AnytypeMcpToolOutcome::TypesList { .. }
        | AnytypeMcpToolOutcome::PropertiesList { .. }
        | AnytypeMcpToolOutcome::ObjectDetail { .. }
        | AnytypeMcpToolOutcome::SpaceImported { .. } => {
            Err(InstalledSurfaceError::UnexpectedAnytypeTool)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Dewey: `PLG.ATP.610.201.DSK`
    #[tokio::test]
    async fn plg_atp_610_201_anytype_mcp_connector() {
        let (base_url, code) = spawn_anytype_fixture().await.unwrap();
        let dir = tempfile::tempdir().unwrap();
        let vault = VaultManager::init_or_load(dir.path()).unwrap();
        let report = connect_anytype_mcp(&vault, PERSONAL_SPACE, &base_url, &code)
            .await
            .unwrap();
        assert!(report.space_count >= 1);
        assert!(report.imported >= 1);
        assert!(report
            .status_label
            .starts_with("mcp:anytype_list_spaces+anytype_search_objects;"));

        let notes = vault
            .query_objects(
                PERSONAL_SPACE,
                Some(&ObjectType::Note),
                &[],
                Some(&QueryCapability::owner()),
            )
            .unwrap();
        assert!(notes
            .iter()
            .any(|note| public_text(note, "surface_key") == Some("plg.atp.obj-home")));

        let connector = vault
            .query_objects(
                PERSONAL_SPACE,
                Some(&ObjectType::Connector),
                &[],
                Some(&QueryCapability::owner()),
            )
            .unwrap()
            .into_iter()
            .find(|doc| public_text(doc, "surface_key") == Some("plg.atp.client"))
            .unwrap();
        let packed = private_text(&connector, "sealed_secret").unwrap();
        let sealed = crate::seal::SealedSecret::unpack(packed).unwrap();
        let opened = open_connector_secret(vault.public_key_hex(), PURPOSE, &sealed).unwrap();
        assert!(!opened.is_empty());
        assert!(connector
            .public_properties
            .values()
            .all(|value| value.as_text() != Some(opened.as_str())));
    }
}
