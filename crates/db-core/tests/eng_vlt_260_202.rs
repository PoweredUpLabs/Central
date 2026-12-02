//! Dewey: `ENG.VLT.260.202.COR` — export a Space folder and import it into another vault.

use db_core::{
    ObjectType, PropertyValue, QueryCapability, VaultManager, CENTRAL_SPACE_FOLDER_FORMAT,
};

#[test]
fn eng_vlt_260_202_export_space_folder_and_import() {
    let source_dir = tempfile::tempdir().unwrap();
    let dest_dir = tempfile::tempdir().unwrap();
    let source = VaultManager::init_or_load(source_dir.path()).unwrap();
    let space = source.create_space("Portable", true).unwrap();
    let page = source
        .create_object(&space.space_id, ObjectType::Page, "Trip", None)
        .unwrap();
    source
        .set_object_property(&page.id, "name", "text", "Coast", true)
        .unwrap();

    let folder = source_dir.path().join("space-folder");
    source
        .export_space_folder(&space.space_id, &folder)
        .unwrap();
    let manifest = std::fs::read_to_string(folder.join("manifest.json")).unwrap();
    assert!(manifest.contains(CENTRAL_SPACE_FOLDER_FORMAT));
    let lowered = manifest.to_ascii_lowercase();
    assert!(!lowered.contains("obsidian"));
    assert!(!lowered.contains("notion"));
    assert!(!lowered.contains("subterra"));
    assert!(!lowered.contains("axiom"));
    assert!(folder
        .join("objects")
        .join(format!("{}.json", page.id))
        .is_file());

    let dest = VaultManager::init_or_load(dest_dir.path()).unwrap();
    let imported = dest.import_space_folder(&folder).unwrap();
    assert_eq!(imported.space_id, space.space_id);
    assert_ne!(imported.space_id, "space-personal-vault");
    let pages = dest
        .query_objects(
            &imported.space_id,
            Some(&ObjectType::Page),
            &[],
            Some(&QueryCapability::owner()),
        )
        .unwrap();
    assert_eq!(pages.len(), 1);
    assert_eq!(
        pages[0]
            .public_properties
            .get("name")
            .and_then(PropertyValue::as_text),
        Some("Coast")
    );
    let tag = dest
        .list_registered_properties(&imported.space_id)
        .unwrap()
        .into_iter()
        .find(|property| property.name == "tag")
        .expect("tag property");
    assert!(tag.is_system);
}
