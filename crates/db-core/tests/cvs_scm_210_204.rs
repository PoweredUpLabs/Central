//! CVS.SCM.210.204.DSK: layout settings from the edit-type sidebar (layout,
//! header position, properties view, width) save on User types and are
//! refused on System types. Also covers the format lock on System properties
//! (CVS.SCM.230.201) and the removed Note layout reading back as Basic.

use db_core::model::{object_layout_from_slug, object_layout_slug, property_key_of, type_key_of};
use db_core::schema_tier::TypeLayoutSettings;
use db_core::{
    HeaderPosition, ObjectLayout, PropertiesViewMode, PropertyFormat, VaultError, VaultManager,
};
use tempfile::tempdir;

/// Dewey: `CVS.SCM.210.204.DSK`
#[test]
fn cvs_scm_210_204_layout_settings_save_for_user_types_and_lock_for_system() {
    let dir = tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let space = vault.list_spaces().unwrap()[0].space_id.clone();
    vault.install_central_seed_library(&space).unwrap();

    let types = vault.type_objects(&space).unwrap();
    let id_of = |key: &str| {
        types
            .iter()
            .find(|d| type_key_of(d).as_deref() == Some(key))
            .unwrap_or_else(|| panic!("type {key}"))
            .id
            .clone()
    };
    let task = id_of("task");
    let collection = id_of("collection");

    // Defaults: header on the left, properties in one line.
    let before = vault.type_layout_settings(&task).unwrap();
    assert_eq!(before.header_position, HeaderPosition::Left);
    assert_eq!(before.properties_view, PropertiesViewMode::Line);

    // User type: every setting saves and reads back.
    let next = TypeLayoutSettings {
        layout: ObjectLayout::Profile,
        header_position: HeaderPosition::Right,
        properties_view: PropertiesViewMode::List,
        full_width: true,
    };
    vault.set_type_layout_settings(&task, &next).unwrap();
    assert_eq!(vault.type_layout_settings(&task).unwrap(), next);

    // System type: unchanged settings are a no-op; any change is refused.
    let coll_now = vault.type_layout_settings(&collection).unwrap();
    vault
        .set_type_layout_settings(&collection, &coll_now)
        .unwrap();
    let mut moved = coll_now.clone();
    moved.header_position = HeaderPosition::Center;
    assert!(matches!(
        vault
            .set_type_layout_settings(&collection, &moved)
            .unwrap_err(),
        VaultError::SchemaLocked { .. }
    ));
    assert_eq!(vault.type_layout_settings(&collection).unwrap(), coll_now);

    // Note is no longer a layout: the old slug reads as Basic.
    assert_eq!(object_layout_from_slug("note"), ObjectLayout::Basic);
    assert_eq!(object_layout_from_slug("task"), ObjectLayout::Task);
    assert_eq!(object_layout_from_slug("todo"), ObjectLayout::Task);
    assert_eq!(object_layout_slug(&ObjectLayout::Task), "action");
    assert_eq!(ObjectLayout::parse("document"), Some(ObjectLayout::Basic));
    assert_eq!(ObjectLayout::parse("query"), Some(ObjectLayout::Set));
    assert_eq!(
        HeaderPosition::from_slug(HeaderPosition::Right.slug()),
        Some(HeaderPosition::Right)
    );
    assert_eq!(
        PropertiesViewMode::from_slug(PropertiesViewMode::List.slug()),
        Some(PropertiesViewMode::List)
    );

    // Property format is fixed once created for every property (System and User).
    let props = vault.property_objects(&space).unwrap();
    let prop_id = |key: &str| {
        props
            .iter()
            .find(|d| property_key_of(d).as_deref() == Some(key))
            .unwrap_or_else(|| panic!("property {key}"))
            .id
            .clone()
    };
    assert!(matches!(
        vault
            .set_property_object_format(&prop_id("done"), &PropertyFormat::Text)
            .unwrap_err(),
        VaultError::FormatFixed { .. }
    ));
    assert!(matches!(
        vault
            .set_property_object_format(&prop_id("priority"), &PropertyFormat::Text)
            .unwrap_err(),
        VaultError::FormatFixed { .. }
    ));
    vault
        .set_property_object_format(&prop_id("priority"), &PropertyFormat::Select)
        .unwrap();
}
