//! Dewey: `ENG.VLT.420.401.COR` — one access check on every non-owner read and write (#218).

use std::sync::{Arc, Mutex};

use db_core::{
    LocalApiKeyAccess, ObjectType, PropertyValue, QueryCapability, VaultError, VaultManager,
};
use local_api::LocalApiServer;
use serde_json::json;
use tempfile::tempdir;

const CANARY: &str = "canary-private-4f1";

#[test]
fn eng_vlt_420_401_key_reads_checked_per_object() {
    let dir = tempdir().unwrap();
    let v = VaultManager::init_or_load(dir.path()).unwrap();
    let space = v.list_spaces().unwrap()[0].space_id.clone();
    let other = v.create_space("Other", true).unwrap().space_id;
    let note = v
        .create_object(&space, ObjectType::Page, "Secret note", None)
        .unwrap();
    v.set_property_value(&note.id, "pin", PropertyValue::Text(CANARY.into()), false)
        .unwrap();
    let elsewhere = v
        .create_object(&other, ObjectType::Page, "Elsewhere", None)
        .unwrap();

    // Case 1: a read-write key is Public remote by default: no private properties.
    let issued = v
        .create_local_api_key(&[space.clone()], LocalApiKeyAccess::ReadWrite)
        .unwrap();
    let key = v.get_local_api_key(&issued.key_id).unwrap().unwrap();
    assert!(!key.query_capability().allow_private_fields());

    // Case 2: the vault's capability read strips private properties.
    let doc = v
        .get_object_with_capability(&note.id, &key.query_capability())
        .unwrap()
        .unwrap();
    assert!(doc.private_properties.is_empty());

    // Case 3: an object outside the key's Spaces is denied, not just filtered.
    assert!(matches!(
        v.get_object_with_capability(&elsewhere.id, &key.query_capability()),
        Err(VaultError::AccessDenied(_))
    ));

    // Case 4: an object outside an object scope is denied inside an allowed Space.
    let scoped = QueryCapability::Ucan {
        allowed_space_ids: vec![space.clone()],
        allow_private_fields: true,
        allowed_object_ids: Some(vec!["someone-else".into()]),
    };
    assert!(matches!(
        v.get_object_with_capability(&note.id, &scoped),
        Err(VaultError::AccessDenied(_))
    ));

    // Case 5: the owner still sees everything.
    let owned = v
        .get_object_with_capability(&note.id, &QueryCapability::Owner)
        .unwrap()
        .unwrap();
    assert!(!owned.private_properties.is_empty());

    // Cases 6 to 8: the MCP tools never return the private canary.
    let vault = Arc::new(Mutex::new(v));
    let mcp = LocalApiServer::mcp_stdio(vault.clone());
    mcp.set_session_key(key);
    let got = mcp
        .call_tool("get_object", json!({ "object_id": note.id }))
        .unwrap();
    assert!(
        !got.to_string().contains(CANARY),
        "get_object leaked: {got}"
    );
    let updated = mcp
        .call_tool(
            "update_properties",
            json!({ "object_id": note.id, "properties": { "status": "Done" } }),
        )
        .unwrap();
    assert!(!updated.to_string().contains(CANARY), "update leaked");
    let denied = mcp.call_tool("get_object", json!({ "object_id": elsewhere.id }));
    assert_eq!(denied.unwrap_err(), "forbidden");
}
