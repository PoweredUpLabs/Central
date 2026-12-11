//! Dewey: `ENG.VLT.230.202.COR` — one Space-wide property definition shared by many types.
//! The format is fixed after creation.

use db_core::{
    LibraryPropertyDraft, ObjectType, PropertyFormat, PropertyValue, VaultError, VaultManager,
};

fn draft(format: PropertyFormat, type_keys: &[&str]) -> LibraryPropertyDraft {
    LibraryPropertyDraft {
        name: "Stage".to_string(),
        format,
        options: Vec::new(),
        date_includes_time: false,
        allowed_type_keys: Vec::new(),
        display_format: None,
        type_keys: type_keys.iter().map(|key| (*key).to_string()).collect(),
    }
}

#[test]
fn eng_vlt_230_202_shared_property_format_fixed_after_creation() {
    let dir = tempfile::tempdir().expect("temp vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let space = "space-personal-vault";

    let created = vault
        .define_library_property(space, draft(PropertyFormat::Select, &["task", "note"]))
        .expect("define stage");
    assert_eq!(created.key, "stage");
    assert_eq!(created.format, PropertyFormat::Select);
    assert_eq!(
        created.used_by_types,
        vec!["note".to_string(), "task".to_string()]
    );

    let changed = vault.define_library_property(space, draft(PropertyFormat::Number, &["project"]));
    match changed.expect_err("format change") {
        VaultError::FormatFixed { key } => assert_eq!(key, "stage"),
        other => panic!("expected a fixed format, got {other}"),
    }

    let unchanged = vault
        .library_property(space, "stage")
        .expect("read")
        .expect("stage");
    assert_eq!(unchanged.format, PropertyFormat::Select);
    assert_eq!(
        unchanged.used_by_types,
        vec!["note".to_string(), "task".to_string()]
    );

    let shared = vault
        .attach_library_property(space, "stage", "project")
        .expect("attach project");
    assert_eq!(shared.property_id, created.property_id);
    assert_eq!(shared.format, PropertyFormat::Select);
    assert_eq!(
        shared.used_by_types,
        vec![
            "note".to_string(),
            "project".to_string(),
            "task".to_string()
        ]
    );

    let registered = vault
        .indexer()
        .list_registered_properties(space)
        .expect("registry");
    let stage_rows: Vec<_> = registered.iter().filter(|row| row.key == "stage").collect();
    assert_eq!(stage_rows.len(), 1);
    assert_eq!(stage_rows[0].format, PropertyFormat::Select);

    let layouts = vault.list_types_with_counts(space).expect("layouts");
    for object_type in [ObjectType::Task, ObjectType::Note, ObjectType::Project] {
        let layout = layouts
            .iter()
            .find(|(row, _)| row.object_type == object_type)
            .expect("layout");
        assert!(
            layout.0.panel_properties.iter().any(|key| key == "stage"),
            "{object_type:?} should share stage"
        );
    }

    // Direct property-object format write also refuses a User property format change.
    vault
        .set_property_object_format(&created.property_id, &PropertyFormat::Select)
        .expect("writing the same format back is a no-op");
    match vault
        .set_property_object_format(&created.property_id, &PropertyFormat::Number)
        .expect_err("user property format must stay fixed")
    {
        VaultError::FormatFixed { key } => assert_eq!(key, "stage"),
        other => panic!("expected FormatFixed, got {other}"),
    }

    let across = vault
        .define_library_property(
            space,
            LibraryPropertyDraft {
                name: "Across".to_string(),
                format: PropertyFormat::Objects,
                options: Vec::new(),
                date_includes_time: false,
                allowed_type_keys: Vec::new(),
                display_format: None,
                type_keys: vec!["note".to_string(), "task".to_string()],
            },
        )
        .expect("across");
    assert_eq!(across.key, "across");
    assert_eq!(across.format, PropertyFormat::Objects);
    assert!(across.allowed_type_keys.is_empty());
    match vault.define_library_property(
        space,
        LibraryPropertyDraft {
            name: "Across".to_string(),
            format: PropertyFormat::Text,
            options: Vec::new(),
            date_includes_time: false,
            allowed_type_keys: Vec::new(),
            display_format: None,
            type_keys: vec!["note".to_string()],
        },
    ) {
        Err(VaultError::FormatFixed { key }) => assert_eq!(key, "across"),
        other => panic!("expected Across format to stay Objects, got {other:?}"),
    }
    let limited = vault
        .define_library_property(
            space,
            LibraryPropertyDraft {
                name: "Linked task".to_string(),
                format: PropertyFormat::Objects,
                options: Vec::new(),
                date_includes_time: false,
                allowed_type_keys: vec!["task".to_string()],
                display_format: None,
                type_keys: vec!["note".to_string()],
            },
        )
        .expect("linked task");
    assert_eq!(limited.allowed_type_keys, vec!["task".to_string()]);

    let note = vault
        .create_object(space, ObjectType::Note, "Journal", None)
        .expect("note");
    match note.public_properties.get("across") {
        Some(PropertyValue::Objects(ids)) => assert!(ids.is_empty(), "across={ids:?}"),
        other => panic!("Across on a new note should be Objects([]), got {other:?}"),
    }
    match note.public_properties.get("linked_task") {
        Some(PropertyValue::Objects(ids)) => assert!(ids.is_empty(), "linked_task={ids:?}"),
        other => panic!("Linked task on a new note should be Objects([]), got {other:?}"),
    }
}
