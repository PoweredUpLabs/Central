//! Dewey: `ENG.VLT.230.204.COR` — uninstalling a type or property hides it in the library
//! and keeps existing objects and stored values.

use db_core::{
    LibraryPropertyDraft, ObjectType, PropertyFormat, PropertyValue, QueryCapability, VaultManager,
};

#[test]
fn eng_vlt_230_204_uninstall_hides_type_and_property_keeps_values() {
    let dir = tempfile::tempdir().expect("temp vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let space = "space-personal-vault";
    let owner = QueryCapability::owner();

    vault
        .create_custom_type(space, "Vendor", Vec::new())
        .expect("vendor type");
    let vendor = vault
        .create_object(
            space,
            ObjectType::Custom("vendor".to_string()),
            "Northwind",
            None,
        )
        .expect("vendor object");
    vault
        .define_library_property(
            space,
            LibraryPropertyDraft {
                name: "Region".to_string(),
                format: PropertyFormat::Text,
                options: Vec::new(),
                date_includes_time: false,
                relation_type_keys: Vec::new(),
                display_format: None,
                type_keys: vec!["vendor".to_string()],
            },
        )
        .expect("region");
    vault
        .set_object_property(&vendor.id, "region", "text", "North", true)
        .expect("set region");

    vault.uninstall_type(space, "vendor").expect("hide type");
    vault
        .uninstall_property(space, "region")
        .expect("hide property");

    let installed_types = vault
        .list_type_library(space, false)
        .expect("installed types");
    assert!(installed_types.iter().all(|row| row.type_key != "vendor"));
    let hidden_types = vault.list_type_library(space, true).expect("all types");
    assert!(hidden_types
        .iter()
        .any(|row| row.type_key == "vendor" && row.hidden));

    let installed_props = vault
        .list_library_properties(space, false)
        .expect("installed properties");
    assert!(installed_props.iter().all(|row| row.key != "region"));
    let hidden_prop = vault
        .library_property(space, "region")
        .expect("region read")
        .expect("region still defined");
    assert!(hidden_prop.hidden);
    assert_eq!(hidden_prop.format, PropertyFormat::Text);

    let rows = vault
        .query_objects(
            space,
            Some(&ObjectType::Custom("vendor".to_string())),
            &[],
            Some(&owner),
        )
        .expect("vendor query");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].id, vendor.id);
    assert_eq!(
        rows[0].public_properties.get("region"),
        Some(&PropertyValue::Text("North".to_string()))
    );
    assert!(vault
        .list_bin_items(space)
        .expect("bin")
        .iter()
        .all(|entry| entry.object_id != vendor.id));

    vault.restore_type(space, "vendor").expect("restore type");
    vault
        .restore_property(space, "region")
        .expect("restore property");
    assert!(vault
        .list_type_library(space, false)
        .expect("restored types")
        .iter()
        .any(|row| row.type_key == "vendor" && !row.hidden));
    let restored = vault
        .library_property(space, "region")
        .expect("restored property")
        .expect("region");
    assert!(!restored.hidden);
    let still = vault.get_object(&vendor.id).expect("object").expect("kept");
    assert_eq!(
        still.public_properties.get("region"),
        Some(&PropertyValue::Text("North".to_string()))
    );
}
