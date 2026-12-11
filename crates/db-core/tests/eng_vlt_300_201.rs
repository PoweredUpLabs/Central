//! ENG.VLT.300.201.COR: System types and properties are locked; User ones
//! (including the pre-installed ones with the hidden default flag) are not.

use db_core::model::{property_key_of, type_key_of};
use db_core::schema_tier::{is_shipped_default, schema_tier, SchemaTier};
use db_core::{PropertyFormat, PropertyValue, VaultError, VaultManager};
use tempfile::tempdir;

fn locked(err: VaultError) -> bool {
    matches!(err, VaultError::SchemaLocked { .. })
}

/// Dewey: `ENG.VLT.300.201.COR`
#[test]
fn eng_vlt_300_201_system_items_are_locked_and_user_items_are_not() {
    let dir = tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let space = vault.list_spaces().unwrap()[0].space_id.clone();
    vault.install_central_seed_library(&space).unwrap();

    // Seed tiers: Collection is System; Note and Task ship as User with the default flag.
    let types = vault.type_objects(&space).unwrap();
    let by_key = |key: &str| {
        types
            .iter()
            .find(|d| type_key_of(d).as_deref() == Some(key))
            .unwrap_or_else(|| panic!("type {key}"))
            .clone()
    };
    let collection = by_key("collection");
    assert_eq!(schema_tier(&collection), Some(SchemaTier::System));
    assert!(!is_shipped_default(&collection));
    let note = by_key("note");
    assert_eq!(schema_tier(&note), Some(SchemaTier::User));
    assert!(is_shipped_default(&note));
    let task = by_key("task");
    assert_eq!(schema_tier(&task), Some(SchemaTier::User));
    assert!(is_shipped_default(&task));

    let props = vault.property_objects(&space).unwrap();
    let prop = |key: &str| {
        props
            .iter()
            .find(|d| property_key_of(d).as_deref() == Some(key))
            .unwrap_or_else(|| panic!("property {key}"))
            .clone()
    };
    let name = prop("name");
    assert_eq!(schema_tier(&name), Some(SchemaTier::System));
    for key in ["tag", "status", "priority"] {
        let doc = prop(key);
        assert_eq!(schema_tier(&doc), Some(SchemaTier::User), "{key}");
        assert!(is_shipped_default(&doc), "{key}");
    }

    // System type: delete, rename and hide are refused; nothing changes.
    assert!(locked(
        vault.move_object_to_bin(&collection.id).unwrap_err()
    ));
    assert!(locked(vault.delete_object(&collection.id).unwrap_err()));
    assert!(locked(
        vault.bin_type_object(&collection.id, false).unwrap_err()
    ));
    assert!(locked(
        vault.uninstall_type(&space, "collection").unwrap_err()
    ));
    assert!(locked(
        vault
            .update_object_type(&space, "collection", Some("Folder"), None)
            .unwrap_err()
    ));
    assert!(locked(
        vault
            .update_object_title(&collection.id, "Folder")
            .unwrap_err()
    ));
    assert_eq!(
        vault.get_object(&collection.id).unwrap().unwrap().title(),
        collection.title()
    );

    // System property: rename, format change, delete and tier flip are refused.
    assert!(locked(
        vault.rename_property_object(&name.id, "Title").unwrap_err()
    ));
    assert!(locked(
        vault
            .set_property_value(
                &name.id,
                "format",
                PropertyValue::Text("number".into()),
                true
            )
            .unwrap_err()
    ));
    assert!(locked(vault.move_object_to_bin(&name.id).unwrap_err()));
    assert!(locked(
        vault.uninstall_property(&space, "name").unwrap_err()
    ));
    assert!(locked(
        vault
            .set_property_value(&name.id, "is_system", PropertyValue::Boolean(false), true)
            .unwrap_err()
    ));

    // Pre-installed User items behave like the user's own.
    let tag = prop("tag");
    vault.rename_property_object(&tag.id, "Labels").unwrap();
    vault.uninstall_property(&space, "tag").unwrap();
    vault
        .update_object_type(&space, "task", Some("To-do"), None)
        .unwrap();
    vault.bin_type_object(&task.id, false).unwrap();

    // A property the user makes is User, not default, and fully editable.
    let across = vault
        .property_object_by_key(&space, "across")
        .unwrap()
        .expect("Across ships as a default User property (#198)");
    assert_eq!(schema_tier(&across), Some(SchemaTier::User));
    assert!(is_shipped_default(&across));
    vault
        .rename_property_object(&across.id, "Across links")
        .unwrap();

    let mine = vault
        .create_property_object(&space, "mood", "Mood", PropertyFormat::Select)
        .unwrap();
    assert_eq!(schema_tier(&mine), Some(SchemaTier::User));
    assert!(!is_shipped_default(&mine));
    vault.move_object_to_bin(&mine.id).unwrap();

    // Reopening keeps the tiers (the tier pass is idempotent and doesn't
    // promote user items).
    drop(vault);
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let mine = vault.get_object(&mine.id).unwrap().unwrap();
    assert!(!is_shipped_default(&mine));
    let collection = vault.get_object(&collection.id).unwrap().unwrap();
    assert_eq!(schema_tier(&collection), Some(SchemaTier::System));

    // Legacy alias merge (CNTRL-F-031): simulate an older staging vault that had
    // alias property objects (`created`, `modified`, `modified_by`, `last_opened`)
    // referenced in a type's panel list, then reopen and verify they merge cleanly.
    let alias_dir = tempdir().unwrap();
    {
        let v = VaultManager::init_or_load(alias_dir.path()).unwrap();
        let sp = "space-personal-vault";
        let mut alias_ids = Vec::new();
        for (alias_key, alias_name) in [
            ("created", "created"),
            ("modified", "modified"),
            ("modified_by", "modified by"),
            ("last_opened", "last opened"),
        ] {
            let doc = v
                .create_property_object(sp, alias_key, alias_name, PropertyFormat::Date)
                .unwrap();
            alias_ids.push(doc.id);
        }
        // Point Task's panel_properties at the alias IDs.
        let task_type = v.type_object_by_key(sp, "task").unwrap().unwrap();
        v.set_property_value(
            &task_type.id,
            "panel_properties",
            PropertyValue::Objects(alias_ids.clone()),
            true,
        )
        .unwrap();
        // Also simulate a lowercase System property name ("name") that should be capitalized.
        let name_prop = v.property_object_by_key(sp, "name").unwrap().unwrap();
        v.indexer();
        drop(name_prop);
        drop(v);
    }
    let merged = VaultManager::init_or_load(alias_dir.path()).unwrap();
    let sp = "space-personal-vault";
    for alias_key in ["created", "modified", "modified_by", "last_opened"] {
        assert!(
            merged
                .property_object_by_key(sp, alias_key)
                .unwrap()
                .is_none(),
            "legacy alias `{alias_key}` must be merged and purged on open"
        );
    }
    let task_type = merged.type_object_by_key(sp, "task").unwrap().unwrap();
    let panel = db_core::model::type_panel_properties(&task_type);
    for canonical_key in [
        "created_date",
        "last_modified_date",
        "last_modified_by",
        "last_opened_date",
    ] {
        let canonical = merged
            .property_object_by_key(sp, canonical_key)
            .unwrap()
            .expect("canonical property exists");
        assert!(
            panel.contains(&canonical.id),
            "Task panel_properties must point at canonical `{canonical_key}` ({})",
            canonical.id
        );
    }
}
