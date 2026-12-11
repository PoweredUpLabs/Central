//! Dewey: `ENG.VLT.420.401.COR` — one access check on every non-owner read and write (#218).

use db_core::{
    LocalApiKeyAccess, ObjectType, PropertyValue, QueryCapability, VaultError, VaultManager,
};
use local_api::routes::{get_object_for_key, update_properties_for_key};
use serde_json::json;
use std::collections::BTreeMap;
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

    // Cases 6 to 8: the shared HTTP / MCP surface never returns the private canary,
    // and refuses an object outside the key's Spaces.
    let got = get_object_for_key(&v, &key, &note.id).unwrap();
    assert!(
        !got.to_string().contains(CANARY),
        "get_object leaked: {got}"
    );
    let mut props = BTreeMap::new();
    props.insert("status".to_string(), json!("Done"));
    let updated = update_properties_for_key(&v, &key, &note.id, &props).unwrap();
    assert!(!updated.to_string().contains(CANARY), "update leaked");
    let denied = get_object_for_key(&v, &key, &elsewhere.id).unwrap_err();
    assert_eq!(denied.0.as_u16(), 403);
}
