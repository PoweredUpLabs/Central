//! Dewey: `ENG.VLT.230.208.COR` — a property can be left out of search.

use db_core::{
    LibraryPropertyDraft, ObjectType, PropertyFormat, PropertyValue, QueryCapability, VaultManager,
};

fn draft(name: &str) -> LibraryPropertyDraft {
    LibraryPropertyDraft {
        name: name.to_string(),
        format: PropertyFormat::Text,
        options: Vec::new(),
        date_includes_time: false,
        relation_type_keys: Vec::new(),
        display_format: None,
        type_keys: vec!["note".to_string()],
    }
}

#[test]
fn eng_vlt_230_208_property_can_be_left_out_of_search() {
    let dir = tempfile::tempdir().expect("temp vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let space = "space-personal-vault";
    let owner = QueryCapability::owner();

    vault
        .define_library_property(space, draft("Secret"))
        .expect("secret");
    vault
        .define_library_property(space, draft("Public note"))
        .expect("public note");
    vault
        .set_property_search_excluded(space, "secret", true)
        .expect("omit secret");

    let note = vault
        .create_object(space, ObjectType::Note, "Garden plan", None)
        .expect("note");
    vault
        .set_property_value(
            &note.id,
            "secret",
            PropertyValue::Text("zephyr-token-91".into()),
            true,
        )
        .expect("secret value");
    vault
        .set_property_value(
            &note.id,
            "public_note",
            PropertyValue::Text("marigold-token-91".into()),
            true,
        )
        .expect("public value");

    let hidden = vault
        .search_objects(space, "zephyr-token-91", Some(&owner))
        .expect("search omitted");
    assert!(
        hidden.is_empty(),
        "omitted property values are not searchable"
    );

    let visible = vault
        .search_objects(space, "marigold-token-91", Some(&owner))
        .expect("search included");
    assert_eq!(visible.len(), 1);
    assert_eq!(visible[0].id, note.id);

    let by_title = vault
        .search_objects(space, "Garden plan", Some(&owner))
        .expect("search title");
    assert_eq!(by_title.len(), 1);

    vault
        .set_property_search_excluded(space, "secret", false)
        .expect("include secret");
    let found = vault
        .search_objects(space, "zephyr-token-91", Some(&owner))
        .expect("search restored");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].id, note.id);

    assert!(vault
        .search_objects(space, "zephyr-token-91", None)
        .expect("no capability")
        .is_empty());
}
