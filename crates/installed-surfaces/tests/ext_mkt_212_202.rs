//! Dewey: `EXT.MKT.212.202.DSK` — quick-add type pack: one step, reuses what the Space
//! already has, removes only what it added and keeps stored values.

use db_core::{ObjectType, PropertyFormat, QueryCapability, VaultManager};
use installed_surfaces::{
    install_type_pack, installed_type_packs, media_library_pack, uninstall_type_pack, TypePack,
    MEDIA_LIBRARY_PACK_ID, PERSONAL_SPACE,
};

fn vault() -> (tempfile::TempDir, VaultManager) {
    let dir = tempfile::tempdir().expect("temp vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    (dir, vault)
}

fn visible_types(vault: &VaultManager) -> Vec<String> {
    vault
        .list_type_library(PERSONAL_SPACE, false)
        .expect("types")
        .into_iter()
        .map(|row| row.type_key)
        .collect()
}

fn visible_properties(vault: &VaultManager) -> Vec<String> {
    vault
        .list_library_properties(PERSONAL_SPACE, false)
        .expect("properties")
        .into_iter()
        .map(|row| row.key)
        .collect()
}

/// A pack with types no new vault starts with: book and movie are seeded already.
fn shelf_pack() -> TypePack {
    TypePack::from_json(
        r#"{"pack_id":"pack-shelf","name":"Shelf","version":"0.1.0",
            "properties":[
              {"name":"author","format":"text"},
              {"name":"genre","format":"multi_select","options":[{"name":"Jazz"}]},
              {"name":"starred","format":"checkbox"},
              {"name":"status","format":"select","options":[{"name":"Done"}]}],
            "types":[
              {"name":"Vinyl","properties":["author","genre","starred","status"]},
              {"name":"Zine","properties":["author","status"]}]}"#,
    )
    .expect("pack")
}

fn count(list: &[String], key: &str) -> usize {
    list.iter().filter(|k| *k == key).count()
}

#[test]
fn ext_mkt_212_202_install_adds_types_and_properties_in_one_step() {
    let (_dir, vault) = vault();
    let report = install_type_pack(&vault, PERSONAL_SPACE, &shelf_pack()).expect("install");

    assert_eq!(report.pack_id, "pack-shelf");
    assert!(
        report.added_types.contains(&"vinyl".to_string()),
        "{report:?}"
    );
    assert!(
        report.added_types.contains(&"zine".to_string()),
        "{report:?}"
    );
    for key in ["author", "genre", "starred"] {
        assert!(
            report.added_properties.contains(&key.to_string()),
            "{report:?}"
        );
    }
    assert!(
        report.reused_properties.contains(&"status".to_string()),
        "{report:?}"
    );

    let types = visible_types(&vault);
    assert_eq!(count(&types, "vinyl"), 1, "{types:?}");
    assert_eq!(count(&types, "zine"), 1, "{types:?}");
    let props = visible_properties(&vault);
    for key in ["author", "genre", "starred", "status"] {
        assert_eq!(count(&props, key), 1, "{key} in {props:?}");
    }
    let genre = vault
        .library_property(PERSONAL_SPACE, "genre")
        .expect("read")
        .expect("genre");
    assert_eq!(genre.format, PropertyFormat::MultiSelect);
    assert_eq!(
        installed_type_packs(&vault, PERSONAL_SPACE).expect("installed"),
        vec!["pack-shelf".to_string()]
    );

    // A new vault already has Book and Movie, so the Media library pack reuses them.
    let media = install_type_pack(&vault, PERSONAL_SPACE, &media_library_pack()).expect("media");
    assert_eq!(media.pack_id, MEDIA_LIBRARY_PACK_ID);
    assert!(media.added_types.is_empty(), "{media:?}");
    let types = visible_types(&vault);
    for key in ["book", "movie"] {
        assert!(media.reused_types.contains(&key.to_string()), "{media:?}");
        assert_eq!(count(&types, key), 1, "{types:?}");
    }
}

#[test]
fn ext_mkt_212_202_install_twice_and_existing_entries_add_no_duplicates() {
    let (_dir, vault) = vault();
    vault
        .create_custom_type(PERSONAL_SPACE, "Vinyl", Vec::new())
        .expect("own vinyl type");

    let first = install_type_pack(&vault, PERSONAL_SPACE, &shelf_pack()).expect("install");
    assert!(
        first.reused_types.contains(&"vinyl".to_string()),
        "{first:?}"
    );
    assert!(
        !first.added_types.contains(&"vinyl".to_string()),
        "{first:?}"
    );

    let second = install_type_pack(&vault, PERSONAL_SPACE, &shelf_pack()).expect("again");
    assert_eq!(second.added_types, first.added_types);
    assert_eq!(second.added_properties, first.added_properties);

    let types = visible_types(&vault);
    assert_eq!(count(&types, "vinyl"), 1, "{types:?}");
    assert_eq!(count(&types, "zine"), 1, "{types:?}");
    let props = visible_properties(&vault);
    for key in ["author", "genre", "starred", "status"] {
        assert_eq!(count(&props, key), 1, "{key} in {props:?}");
    }
    assert_eq!(
        installed_type_packs(&vault, PERSONAL_SPACE).expect("installed"),
        vec!["pack-shelf".to_string()]
    );
}

#[test]
fn ext_mkt_212_202_property_with_other_format_is_kept_and_skipped() {
    let (_dir, vault) = vault();
    let pack = TypePack::from_json(
        r#"{"pack_id":"pack-test","name":"Test","version":"0.1.0",
            "properties":[{"name":"Rating","format":"number"}],
            "types":[{"name":"Album","properties":["Rating"]}]}"#,
    )
    .expect("pack");
    vault
        .define_library_property(
            PERSONAL_SPACE,
            db_core::LibraryPropertyDraft {
                name: "Rating".to_string(),
                format: PropertyFormat::Text,
                options: Vec::new(),
                date_includes_time: false,
                allowed_type_keys: Vec::new(),
                display_format: None,
                type_keys: Vec::new(),
            },
        )
        .expect("own rating");

    let report = install_type_pack(&vault, PERSONAL_SPACE, &pack).expect("install");
    assert_eq!(report.skipped_properties, vec!["rating".to_string()]);
    let rating = vault
        .library_property(PERSONAL_SPACE, "rating")
        .expect("read")
        .expect("rating");
    assert_eq!(rating.format, PropertyFormat::Text);
    assert!(
        report.summary().contains("skipped rating"),
        "{}",
        report.summary()
    );
}

#[test]
fn ext_mkt_212_202_bad_manifest_is_refused() {
    let err = TypePack::from_json(
        r#"{"pack_id":"pack-bad","name":"Bad","version":"0.1.0",
            "types":[{"name":"Thing","properties":["Missing"]}]}"#,
    );
    assert!(err.is_err());
}

#[test]
fn ext_mkt_212_202_remove_hides_only_what_the_pack_added_and_keeps_values() {
    let (_dir, vault) = vault();
    install_type_pack(&vault, PERSONAL_SPACE, &shelf_pack()).expect("install");
    let record = vault
        .create_object(
            PERSONAL_SPACE,
            ObjectType::Custom("vinyl".to_string()),
            "Blue Train",
            None,
        )
        .expect("vinyl");
    vault
        .set_object_property(&record.id, "starred", "checkbox", "true", true)
        .expect("star");

    let removal = uninstall_type_pack(&vault, PERSONAL_SPACE, "pack-shelf").expect("remove");
    assert!(removal.hidden_types.contains(&"vinyl".to_string()));
    assert!(!removal.hidden_properties.contains(&"status".to_string()));

    let types = visible_types(&vault);
    assert!(!types.contains(&"vinyl".to_string()), "{types:?}");
    let props = visible_properties(&vault);
    assert!(!props.contains(&"starred".to_string()), "{props:?}");
    assert!(
        props.contains(&"status".to_string()),
        "status stays: {props:?}"
    );
    assert!(installed_type_packs(&vault, PERSONAL_SPACE)
        .expect("installed")
        .is_empty());

    let kept = vault
        .get_object(&record.id)
        .expect("read")
        .expect("vinyl kept");
    assert!(kept.public_properties.contains_key("starred"), "{kept:?}");
    let rows = vault
        .query_objects(
            PERSONAL_SPACE,
            Some(&ObjectType::Custom("vinyl".to_string())),
            &[],
            Some(&QueryCapability::owner()),
        )
        .expect("query");
    assert_eq!(rows.len(), 1);

    // Installing again brings the same types and properties back, with no duplicates.
    let again = install_type_pack(&vault, PERSONAL_SPACE, &shelf_pack()).expect("reinstall");
    assert!(
        again.added_types.contains(&"vinyl".to_string()),
        "{again:?}"
    );
    let types = visible_types(&vault);
    assert_eq!(count(&types, "vinyl"), 1, "{types:?}");
    assert!(uninstall_type_pack(&vault, PERSONAL_SPACE, "pack-not-there").is_err());
}
