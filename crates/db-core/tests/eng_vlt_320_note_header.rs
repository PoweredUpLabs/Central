//! CNTRL-F-035 (#198): Note header — the Description switch per type and the
//! Zettelkasten properties Up, X and Library featured on Note.

use db_core::model::{property_is_system, read_id_list_prop, type_featured_properties};
use db_core::{
    FilterOperator, FilterPredicate, ObjectQuery, ObjectType, PropertyFormat, PropertySection,
    PropertyValue, QueryCapability, VaultManager,
};
use tempfile::tempdir;

const SPACE: &str = "space-personal-vault";

fn note_type_id(vault: &VaultManager) -> String {
    vault
        .type_object_by_key(SPACE, "note")
        .unwrap()
        .expect("note type")
        .id
}

fn prop_id(vault: &VaultManager, key: &str) -> String {
    vault
        .property_object_by_key(SPACE, key)
        .unwrap()
        .unwrap_or_else(|| panic!("property {key}"))
        .id
}

/// Dewey: `ENG.VLT.320.220.COR` — turning Description off for Note hides it for
/// every Note; the stored value is kept and shows again when turned back on,
/// and the choice survives a restart. Other types are not touched.
#[test]
fn eng_vlt_320_220_description_switch_per_type() {
    let dir = tempdir().unwrap();
    let note_type;
    let note_id;
    {
        let vault = VaultManager::init_or_load(dir.path()).unwrap();
        note_type = note_type_id(&vault);
        assert!(vault.type_description_visible(&note_type).unwrap());
        assert!(vault.type_description_visible_for_key(SPACE, "note"));

        let note = vault
            .create_object(SPACE, ObjectType::Note, "Fleeting", None)
            .unwrap();
        note_id = note.id.clone();
        vault
            .set_property_value(
                &note_id,
                "description",
                PropertyValue::Text("Kept while hidden".into()),
                true,
            )
            .unwrap();

        // Note carries Page's System lock today; the switch still works.
        vault
            .set_type_description_visible(&note_type, false)
            .unwrap();
        assert!(!vault.type_description_visible(&note_type).unwrap());
        assert!(!vault.type_description_visible_for_key(SPACE, "note"));
        assert!(vault.type_description_visible_for_key(SPACE, "task"));
    }
    {
        let vault = VaultManager::init_or_load(dir.path()).unwrap();
        assert!(
            !vault.type_description_visible(&note_type).unwrap(),
            "hidden survives a restart"
        );
        let doc = vault.get_object(&note_id).unwrap().unwrap();
        assert_eq!(
            doc.public_properties.get("description"),
            Some(&PropertyValue::Text("Kept while hidden".into())),
            "hiding keeps the stored description"
        );
        vault
            .set_type_description_visible(&note_type, true)
            .unwrap();
        assert!(vault.type_description_visible(&note_type).unwrap());
    }
}

/// Dewey: `ENG.VLT.320.226.COR` — a new space's Note header features Up, X and
/// Library after its own featured properties. They are User properties that
/// ship with the app, Up holds one object, and all three can be set on a Note,
/// filtered and sorted in a query.
#[test]
fn eng_vlt_320_226_note_header_features_up_x_library() {
    let dir = tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let note_type = vault.get_object(&note_type_id(&vault)).unwrap().unwrap();
    let featured = type_featured_properties(&note_type);
    let want = [
        prop_id(&vault, "parent"),
        prop_id(&vault, "x"),
        prop_id(&vault, "library"),
    ];
    assert!(
        featured.ends_with(&want),
        "Note header ends with Up, X, Library: {featured:?}"
    );

    for (key, name, format) in [
        ("parent", "Up", PropertyFormat::Objects),
        ("x", "Across", PropertyFormat::Objects),
        ("library", "Library", PropertyFormat::Select),
    ] {
        let doc = vault.property_object_by_key(SPACE, key).unwrap().unwrap();
        assert_eq!(db_core::model::property_name_of(&doc), name);
        assert_eq!(db_core::model::property_format_of(&doc), format);
        assert!(!property_is_system(&doc), "{key} is a User property");
        assert_eq!(
            doc.public_properties.get("is_default"),
            Some(&PropertyValue::Boolean(true)),
            "{key} ships as a default"
        );
    }
    let up = vault
        .property_object_by_key(SPACE, "parent")
        .unwrap()
        .unwrap();
    assert_eq!(
        up.public_properties.get("max_values"),
        Some(&PropertyValue::Text("1".into()))
    );

    // Running it again changes nothing.
    vault.ensure_zettelkasten_properties(SPACE).unwrap();
    let again = vault.get_object(&note_type.id).unwrap().unwrap();
    assert_eq!(type_featured_properties(&again), featured);

    // Set them on notes, then filter and sort.
    let library = prop_id(&vault, "library");
    vault
        .create_option_object(&library, "100.1", "blue")
        .unwrap();
    vault
        .create_option_object(&library, "200.4", "green")
        .unwrap();
    let map = vault
        .create_object(SPACE, ObjectType::Note, "Map", None)
        .unwrap();
    let a = vault
        .create_object(SPACE, ObjectType::Note, "Alpha", None)
        .unwrap();
    let b = vault
        .create_object(SPACE, ObjectType::Note, "Beta", None)
        .unwrap();
    for (doc, code) in [(&a, "200.4"), (&b, "100.1")] {
        vault
            .set_property_value(&doc.id, "library", PropertyValue::Select(code.into()), true)
            .unwrap();
        vault
            .set_property_value(
                &doc.id,
                "parent",
                PropertyValue::Objects(vec![map.id.clone()]),
                true,
            )
            .unwrap();
    }
    vault
        .set_property_value(
            &a.id,
            "x",
            PropertyValue::Objects(vec![b.id.clone(), map.id.clone()]),
            true,
        )
        .unwrap();

    let run = |filters: Vec<FilterPredicate>, sort: Vec<(String, bool)>| -> Vec<String> {
        let query = ObjectQuery {
            space_id: SPACE.to_string(),
            object_types: vec![ObjectType::Note],
            filters,
            sort,
            offset: 0,
            limit: 50,
        };
        vault
            .query_page(&query, Some(&QueryCapability::owner()))
            .unwrap()
            .rows
            .into_iter()
            .map(|d| d.title().to_string())
            .collect()
    };

    let under_map = run(
        vec![FilterPredicate {
            property_key: "parent".into(),
            operator: FilterOperator::In,
            value: PropertyValue::Objects(vec![map.id.clone()]),
        }],
        vec![("library".into(), true)],
    );
    assert_eq!(
        under_map,
        ["Beta", "Alpha"],
        "filter by Up, sort by Library"
    );

    let linked_to_b = run(
        vec![FilterPredicate {
            property_key: "x".into(),
            operator: FilterOperator::In,
            value: PropertyValue::Objects(vec![b.id.clone()]),
        }],
        Vec::new(),
    );
    assert_eq!(linked_to_b, ["Alpha"], "filter by X");

    let coded = run(
        vec![FilterPredicate {
            property_key: "library".into(),
            operator: FilterOperator::Eq,
            value: PropertyValue::Select("200.4".into()),
        }],
        Vec::new(),
    );
    assert_eq!(coded, ["Alpha"], "filter by Library");
}

/// Dewey: `ENG.VLT.320.280.COR` — a move between Header, Properties panel and
/// Hidden is stored on the type and survives a restart; the one-time Up, X and
/// Library migration never puts a moved property back in the header.
#[test]
fn eng_vlt_320_280_type_property_moves_survive_restart() {
    let dir = tempdir().unwrap();
    let (note_type, library) = {
        let vault = VaultManager::init_or_load(dir.path()).unwrap();
        let note_type = note_type_id(&vault);
        let library = prop_id(&vault, "library");
        let parent = prop_id(&vault, "parent");
        vault
            .attach_property_to_type_section(&note_type, &library, PropertySection::Hidden)
            .unwrap();
        vault
            .attach_property_to_type_section(&note_type, &parent, PropertySection::Panel)
            .unwrap();
        (note_type, library)
    };
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    vault.ensure_zettelkasten_properties(SPACE).unwrap();
    let doc = vault.get_object(&note_type).unwrap().unwrap();
    let featured = type_featured_properties(&doc);
    let parent = prop_id(&vault, "parent");
    assert!(!featured.contains(&library), "Library stays hidden");
    assert!(!featured.contains(&parent), "Up stays in the panel");
    assert!(read_id_list_prop(&doc, "hidden_properties").contains(&library));
    assert!(read_id_list_prop(&doc, "panel_properties").contains(&parent));
    assert!(
        featured.contains(&prop_id(&vault, "x")),
        "X stays in the header"
    );
}
