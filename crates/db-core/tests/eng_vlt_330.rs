//! Sprint 38 acceptance: ENG.VLT.330.*.COR — schema as objects.

use db_core::{
    LibraryPropertyDraft, ObjectLayout, ObjectQuery, ObjectType, PropertyFormat, PropertyValue,
    QueryCapability, VaultManager,
};
use rusqlite::Connection;
use tempfile::tempdir;

fn open_vault() -> (tempfile::TempDir, VaultManager) {
    let dir = tempdir().expect("tempdir");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    (dir, vault)
}

#[test]
fn eng_vlt_330_201_type_is_an_object_and_rename_propagates() {
    let (_dir, vault) = open_vault();
    let space = "space-personal-vault";
    let created = vault
        .create_type_object(space, "errand", "Errand", "Errands", ObjectLayout::Task)
        .unwrap();
    let a = vault
        .create_object(space, ObjectType::Custom("errand".into()), "One", None)
        .unwrap();
    let b = vault
        .create_object(space, ObjectType::Custom("errand".into()), "Two", None)
        .unwrap();

    vault
        .update_object_type(space, "errand", Some("Household Errand"), None)
        .unwrap();

    let renamed = vault.type_object_by_key(space, "errand").unwrap().unwrap();
    assert_eq!(
        renamed
            .public_properties
            .get("name")
            .and_then(PropertyValue::as_text),
        Some("Household Errand")
    );
    assert_eq!(
        vault.resolved_type_name(space, "errand").unwrap(),
        "Household Errand"
    );
    assert_eq!(a.object_type.canonical_name(), "errand");
    assert_eq!(b.object_type.canonical_name(), "errand");

    let conn = Connection::open(vault.data_dir().join("vault.sqlite")).unwrap();
    let changes: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM changes WHERE object_id = ?1",
            [&created.id],
            |r| r.get(0),
        )
        .unwrap();
    assert!(changes >= 1, "expected a change row for the type rename");
}

#[test]
fn eng_vlt_330_202_one_property_registry() {
    let (_dir, vault) = open_vault();
    let space = "space-personal-vault";
    let via_library = vault
        .define_library_property(
            space,
            LibraryPropertyDraft {
                name: "Priority Label".into(),
                format: PropertyFormat::Select,
                options: Vec::new(),
                date_includes_time: false,
                allowed_type_keys: Vec::new(),
                display_format: None,
                type_keys: Vec::new(),
            },
        )
        .unwrap();
    let via_object = vault
        .create_property_object(space, "severity_tag", "Severity", PropertyFormat::Select)
        .unwrap();

    let props = vault.property_objects(space).unwrap();
    assert!(props.iter().any(|doc| doc.id == via_library.property_id));
    assert!(props.iter().any(|doc| doc.id == via_object.id));

    let refused =
        vault.create_property_object(space, "priority_label", "Duplicate", PropertyFormat::Text);
    assert!(refused.is_err());
}

#[test]
fn eng_vlt_330_203_option_rename_shows_on_every_object() {
    let (_dir, vault) = open_vault();
    let space = "space-personal-vault";
    let prop = vault
        .create_property_object(space, "mood", "Mood", PropertyFormat::Select)
        .unwrap();
    let option = vault
        .create_option_object(&prop.id, "Happy", "green")
        .unwrap();
    let a = vault
        .create_object(space, ObjectType::Note, "A", None)
        .unwrap();
    let b = vault
        .create_object(space, ObjectType::Note, "B", None)
        .unwrap();
    vault
        .set_property_value(
            &a.id,
            "mood",
            PropertyValue::Select(option.id.clone()),
            true,
        )
        .unwrap();
    vault
        .set_property_value(
            &b.id,
            "mood",
            PropertyValue::Select(option.id.clone()),
            true,
        )
        .unwrap();

    vault
        .rename_select_option(
            space,
            "mood",
            &option.id,
            "Joyful",
            Some(&QueryCapability::owner()),
        )
        .unwrap();

    let menu = vault.select_menu(space, "mood").unwrap();
    assert_eq!(menu[0].name, "Joyful");
    let a2 = vault.get_object(&a.id).unwrap().unwrap();
    let b2 = vault.get_object(&b.id).unwrap().unwrap();
    assert_eq!(
        a2.public_properties.get("mood"),
        Some(&PropertyValue::Select(option.id.clone()))
    );
    assert_eq!(
        b2.public_properties.get("mood"),
        Some(&PropertyValue::Select(option.id.clone()))
    );
}

#[test]
fn eng_vlt_330_204_object_list_respects_types_and_limit() {
    let (_dir, vault) = open_vault();
    let space = "space-personal-vault";
    let task_type = vault.type_object_by_key(space, "task").unwrap().unwrap();
    let prop = vault
        .create_property_object(space, "related_tasks", "Related", PropertyFormat::Objects)
        .unwrap();
    vault
        .apply_local(&prop.id, |managed| {
            managed.set_property(
                false,
                "allowed_type_ids",
                PropertyValue::Objects(vec![task_type.id.clone()]),
            )?;
            managed.set_property(false, "max_values", PropertyValue::Text("1".into()))?;
            Ok(())
        })
        .unwrap();

    let task = vault
        .create_object(space, ObjectType::Task, "Ship", None)
        .unwrap();
    let note = vault
        .create_object(space, ObjectType::Note, "Scratch", None)
        .unwrap();
    let host = vault
        .create_object(space, ObjectType::Note, "Host", None)
        .unwrap();

    assert!(vault
        .validate_value(&prop.id, &PropertyValue::Objects(vec![task.id.clone()]),)
        .is_ok());
    assert!(vault
        .validate_value(&prop.id, &PropertyValue::Objects(vec![note.id.clone()]),)
        .is_err());
    assert!(vault
        .validate_value(
            &prop.id,
            &PropertyValue::Objects(vec![task.id.clone(), task.id.clone()]),
        )
        .is_err());
    vault
        .set_property_value(
            &host.id,
            "related_tasks",
            PropertyValue::Objects(vec![task.id]),
            true,
        )
        .unwrap();
}

#[test]
fn eng_vlt_330_205_formats_are_validated() {
    let (_dir, vault) = open_vault();
    let space = "space-personal-vault";
    let url = vault
        .create_property_object(space, "website", "Website", PropertyFormat::Url)
        .unwrap();
    let email = vault
        .create_property_object(space, "contact_email", "Email", PropertyFormat::Email)
        .unwrap();
    assert!(vault
        .validate_value(&url.id, &PropertyValue::Url("example.com".into()))
        .is_err());
    assert!(vault
        .validate_value(&url.id, &PropertyValue::Url("https://example.com".into()))
        .is_ok());
    assert!(vault
        .validate_value(&email.id, &PropertyValue::Email("not-an-email".into()))
        .is_err());
    assert!(vault
        .validate_value(&email.id, &PropertyValue::Email("a@b.co".into()))
        .is_ok());

    let doc = vault
        .create_object(space, ObjectType::Person, "Ada", None)
        .unwrap();
    let after = vault
        .set_property_value(
            &doc.id,
            "website",
            PropertyValue::Url("https://central.local".into()),
            true,
        )
        .unwrap();
    assert_eq!(
        after.public_properties.get("website"),
        Some(&PropertyValue::Url("https://central.local".into()))
    );
}

#[test]
fn eng_vlt_330_206_member_object_backs_created_by() {
    let (_dir, vault) = open_vault();
    let space = "space-personal-vault";
    let member = vault
        .create_member_object(space, "pk-alice", "Alice", "writer")
        .unwrap();
    let doc = vault
        .create_object(space, ObjectType::Note, "Owned", None)
        .unwrap();
    vault
        .set_property_value(
            &doc.id,
            "created_by",
            PropertyValue::Objects(vec![member.id.clone()]),
            true,
        )
        .unwrap();
    let loaded = vault.get_object(&doc.id).unwrap().unwrap();
    assert_eq!(
        loaded.public_properties.get("created_by"),
        Some(&PropertyValue::Objects(vec![member.id]))
    );
    assert!(vault.member_objects(space).unwrap().iter().any(|doc| doc
        .public_properties
        .get("name")
        .and_then(PropertyValue::as_text)
        == Some("Alice")));
}

#[test]
fn eng_vlt_330_207_side_tables_are_gone_and_old_tests_pass() {
    let (_dir, vault) = open_vault();
    let conn = Connection::open(vault.data_dir().join("vault.sqlite")).unwrap();
    for table in [
        "space_properties",
        "property_library",
        "type_layouts",
        "type_installs",
        "space_members",
    ] {
        let count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name=?1",
                [table],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(count, 0, "{table} should be dropped");
    }
    assert!(!vault
        .type_objects("space-personal-vault")
        .unwrap()
        .is_empty());
    assert!(!vault
        .property_objects("space-personal-vault")
        .unwrap()
        .is_empty());
}

#[test]
fn eng_vlt_330_101_system_properties_are_queryable() {
    let (_dir, vault) = open_vault();
    let space = "space-personal-vault";
    let task = vault
        .create_object(space, ObjectType::Task, "Filter Me", None)
        .unwrap();
    let page = vault
        .query_page(
            &ObjectQuery {
                space_id: space.to_string(),
                object_types: vec![ObjectType::Task],
                filters: vec![db_core::FilterPredicate {
                    property_key: "type".to_string(),
                    operator: db_core::FilterOperator::Eq,
                    value: PropertyValue::Text("task".into()),
                }],
                sort: Vec::new(),
                offset: 0,
                limit: 50,
            },
            Some(&QueryCapability::owner()),
        )
        .unwrap();
    assert!(page.rows.iter().any(|doc| doc.id == task.id));

    let by_date = vault
        .query_page(
            &ObjectQuery {
                space_id: space.to_string(),
                object_types: vec![],
                filters: vec![db_core::FilterPredicate {
                    property_key: "created_date".to_string(),
                    operator: db_core::FilterOperator::Gte,
                    value: PropertyValue::DateTime(0),
                }],
                sort: Vec::new(),
                offset: 0,
                limit: 50,
            },
            Some(&QueryCapability::owner()),
        )
        .unwrap();
    assert!(by_date.rows.iter().any(|doc| doc.id == task.id));
}

#[test]
fn eng_vlt_330_201_type_syncs_between_replicas() {
    let dir_a = tempdir().unwrap();
    let dir_b = tempdir().unwrap();
    let vault_a = VaultManager::init_or_load(dir_a.path()).unwrap();
    std::fs::create_dir_all(dir_b.path()).unwrap();
    let mut secrets_a = dir_a.path().as_os_str().to_os_string();
    secrets_a.push(".secrets");
    let mut secrets_b = dir_b.path().as_os_str().to_os_string();
    secrets_b.push(".secrets");
    std::fs::copy(secrets_a, secrets_b).unwrap();
    drop(vault_a);

    let vault_a = VaultManager::init_or_load(dir_a.path()).unwrap();
    let vault_b = VaultManager::init_or_load(dir_b.path()).unwrap();
    let space = "space-personal-vault";

    let created = vault_a
        .create_type_object(space, "ticket", "Ticket", "Tickets", ObjectLayout::Basic)
        .unwrap();
    let prop = vault_a
        .create_property_object(space, "venue", "Venue", PropertyFormat::Text)
        .unwrap();
    let status_label = vault_a
        .create_property_object(
            space,
            "status_label",
            "Status Label",
            PropertyFormat::Select,
        )
        .unwrap();
    let option = vault_a
        .create_option_object(&status_label.id, "Open", "blue")
        .unwrap();

    for object_id in [&created.id, &prop.id, &status_label.id, &option.id] {
        let from_a = vault_a.changes_missing_from(object_id, &[]).unwrap();
        vault_b.apply_remote_changes(&from_a).unwrap();
    }

    assert!(vault_b
        .type_object_by_key(space, "ticket")
        .unwrap()
        .is_some());
    assert!(vault_b
        .property_object_by_key(space, "venue")
        .unwrap()
        .is_some());
    assert!(!vault_b
        .option_objects(
            &vault_b
                .property_object_by_key(space, "status_label")
                .unwrap()
                .unwrap()
                .id
        )
        .unwrap()
        .is_empty());
}
