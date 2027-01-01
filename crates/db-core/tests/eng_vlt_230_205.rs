//! Dewey: `ENG.VLT.230.205.COR` — a property's scope is fixed when it is created.

#[path = "support/saved_key.rs"]
mod saved_key;

use db_core::{
    LibraryPropertyDraft, ObjectType, PropertyFormat, PropertyScope, PropertyValue,
    QueryCapability, VaultError, VaultManager,
};

fn draft(name: &str) -> LibraryPropertyDraft {
    LibraryPropertyDraft {
        name: name.to_string(),
        format: PropertyFormat::Text,
        options: Vec::new(),
        date_includes_time: false,
        allowed_type_keys: Vec::new(),
        display_format: None,
        type_keys: vec!["note".to_string()],
    }
}

fn member(space: &str) -> QueryCapability {
    QueryCapability::Ucan {
        allowed_space_ids: vec![space.to_string()],
        allow_private_fields: true,
        allowed_object_ids: None,
    }
}

fn read_value<'a>(
    docs: &'a [db_core::ObjectDoc],
    object_id: &str,
    key: &str,
) -> Option<&'a PropertyValue> {
    let doc = docs.iter().find(|doc| doc.id == object_id)?;
    doc.public_properties
        .get(key)
        .or_else(|| doc.private_properties.get(key))
}

#[test]
fn eng_vlt_230_205_property_scope_fixed_at_creation() {
    let dir = tempfile::tempdir().expect("temp vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let space = "space-personal-vault";
    let owner = QueryCapability::owner();

    let space_prop = vault
        .define_scoped_library_property(space, draft("Desk"), PropertyScope::Space)
        .expect("space scope");
    let owner_prop = vault
        .define_scoped_library_property(space, draft("Passport"), PropertyScope::OwnerDevices)
        .expect("owner devices");
    let device_prop = vault
        .define_scoped_library_property(space, draft("Scratch"), PropertyScope::ThisDevice)
        .expect("this device");
    assert_eq!(space_prop.scope, PropertyScope::Space);
    assert_eq!(owner_prop.scope, PropertyScope::OwnerDevices);
    assert_eq!(device_prop.scope, PropertyScope::ThisDevice);

    let changed =
        vault.define_scoped_library_property(space, draft("Passport"), PropertyScope::Space);
    match changed.expect_err("scope change") {
        VaultError::ScopeFixed { key } => assert_eq!(key, "passport"),
        other => panic!("expected a fixed scope, got {other}"),
    }
    let still = vault
        .library_property(space, "passport")
        .expect("read")
        .expect("passport");
    assert_eq!(still.scope, PropertyScope::OwnerDevices);

    let note = vault
        .create_object(space, ObjectType::Note, "Travel", None)
        .expect("note");
    vault
        .assign_scoped_property_value(&note.id, "desk", PropertyValue::Text("oak".into()))
        .expect("desk");
    vault
        .assign_scoped_property_value(
            &note.id,
            "passport",
            PropertyValue::Text("hidden-number".into()),
        )
        .expect("passport");
    vault
        .assign_scoped_property_value(
            &note.id,
            "scratch",
            PropertyValue::Text("local-only".into()),
        )
        .expect("scratch");

    let stored = vault.get_object(&note.id).expect("stored").expect("doc");
    assert!(stored.public_properties.contains_key("desk"));
    assert!(!stored.public_properties.contains_key("passport"));
    assert!(!stored.private_properties.contains_key("passport"));
    assert!(!stored.public_properties.contains_key("scratch"));
    assert!(!stored.private_properties.contains_key("scratch"));

    let owner_docs = vault
        .query_objects(space, None, &[], Some(&owner))
        .expect("owner query");
    assert_eq!(
        read_value(&owner_docs, &note.id, "desk"),
        Some(&PropertyValue::Text("oak".into()))
    );
    assert_eq!(
        read_value(&owner_docs, &note.id, "passport"),
        Some(&PropertyValue::Text("hidden-number".into()))
    );
    assert_eq!(
        read_value(&owner_docs, &note.id, "scratch"),
        Some(&PropertyValue::Text("local-only".into()))
    );

    let member_docs = vault
        .query_objects(space, None, &[], Some(&member(space)))
        .expect("member query");
    assert_eq!(
        read_value(&member_docs, &note.id, "desk"),
        Some(&PropertyValue::Text("oak".into()))
    );
    assert!(read_value(&member_docs, &note.id, "passport").is_none());
    assert!(read_value(&member_docs, &note.id, "scratch").is_none());

    let other_dir = tempfile::tempdir().expect("other device");
    vault
        .copy_owner_device_vault(other_dir.path())
        .expect("copy owner vault");
    saved_key::share_saved_key(dir.path(), other_dir.path());
    let other = VaultManager::init_or_load(other_dir.path()).expect("other device");
    let other_docs = other
        .query_objects(space, None, &[], Some(&owner))
        .expect("other owner query");
    assert_eq!(
        read_value(&other_docs, &note.id, "desk"),
        Some(&PropertyValue::Text("oak".into()))
    );
    assert_eq!(
        read_value(&other_docs, &note.id, "passport"),
        Some(&PropertyValue::Text("hidden-number".into()))
    );
    assert!(
        read_value(&other_docs, &note.id, "scratch").is_none(),
        "this-device values stay on the device that wrote them"
    );
}
