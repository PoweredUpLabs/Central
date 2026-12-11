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

    // Seed tiers: Page is System; Task ships as User with the default flag.
    let types = vault.type_objects(&space).unwrap();
    let by_key = |key: &str| {
        types
            .iter()
            .find(|d| type_key_of(d).as_deref() == Some(key))
            .unwrap_or_else(|| panic!("type {key}"))
            .clone()
    };
    let page = by_key("page");
    assert_eq!(schema_tier(&page), Some(SchemaTier::System));
    assert!(!is_shipped_default(&page));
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
    assert!(locked(vault.move_object_to_bin(&page.id).unwrap_err()));
    assert!(locked(vault.delete_object(&page.id).unwrap_err()));
    assert!(locked(vault.bin_type_object(&page.id, false).unwrap_err()));
    assert!(locked(vault.uninstall_type(&space, "page").unwrap_err()));
    assert!(locked(
        vault
            .update_object_type(&space, "page", Some("Folder"), None)
            .unwrap_err()
    ));
    assert!(locked(
        vault.update_object_title(&page.id, "Folder").unwrap_err()
    ));
    assert_eq!(
        vault.get_object(&page.id).unwrap().unwrap().title(),
        page.title()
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
    let mine = vault
        .create_property_object(&space, "across", "Across", PropertyFormat::Objects)
        .unwrap();
    assert_eq!(schema_tier(&mine), Some(SchemaTier::User));
    assert!(!is_shipped_default(&mine));
    vault
        .rename_property_object(&mine.id, "Across links")
        .unwrap();
    vault.move_object_to_bin(&mine.id).unwrap();

    // Reopening keeps the tiers (the tier pass is idempotent and doesn't
    // promote user items).
    drop(vault);
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let mine = vault.get_object(&mine.id).unwrap().unwrap();
    assert!(!is_shipped_default(&mine));
    let page = vault.get_object(&page.id).unwrap().unwrap();
    assert_eq!(schema_tier(&page), Some(SchemaTier::System));
}
