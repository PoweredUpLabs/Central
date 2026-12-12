//! Dewey: `MKT.TPK.210.202.DSK` — quick-add type pack: one step, reuses what the Space
//! already has, removes only what it added and keeps stored values.

use db_core::{LibraryPropertyDraft, ObjectType, PropertyFormat, QueryCapability, VaultManager};
use installed_surfaces::{
    first_party_type_packs, install_type_pack, installed_type_packs, media_library_pack,
    missing_packs, time_blocking_pack, uninstall_type_pack, TypePack, MEDIA_LIBRARY_PACK_ID,
    PERSONAL_SPACE, TIME_BLOCKING_PACK_ID,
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

fn count(list: &[String], key: &str) -> usize {
    list.iter().filter(|k| *k == key).count()
}

#[test]
fn mkt_tpk_210_202_install_adds_types_and_properties_in_one_step() {
    let (_dir, vault) = vault();
    let report = install_type_pack(&vault, PERSONAL_SPACE, &media_library_pack()).expect("install");

    assert_eq!(report.pack_id, MEDIA_LIBRARY_PACK_ID);
    assert!(
        report.added_types.contains(&"book".to_string()),
        "{report:?}"
    );
    assert!(
        report.added_types.contains(&"movie".to_string()),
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
    assert_eq!(count(&types, "book"), 1, "{types:?}");
    assert_eq!(count(&types, "movie"), 1, "{types:?}");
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
        vec![MEDIA_LIBRARY_PACK_ID.to_string()]
    );
}

#[test]
fn mkt_tpk_210_202_install_twice_and_existing_entries_add_no_duplicates() {
    let (_dir, vault) = vault();
    vault
        .create_custom_type(PERSONAL_SPACE, "Book", Vec::new())
        .expect("own book type");

    let first = install_type_pack(&vault, PERSONAL_SPACE, &media_library_pack()).expect("install");
    assert!(
        first.reused_types.contains(&"book".to_string()),
        "{first:?}"
    );
    assert!(
        !first.added_types.contains(&"book".to_string()),
        "{first:?}"
    );

    let second = install_type_pack(&vault, PERSONAL_SPACE, &media_library_pack()).expect("again");
    assert_eq!(second.added_types, first.added_types);
    assert_eq!(second.added_properties, first.added_properties);

    let types = visible_types(&vault);
    assert_eq!(count(&types, "book"), 1, "{types:?}");
    assert_eq!(count(&types, "movie"), 1, "{types:?}");
    let props = visible_properties(&vault);
    for key in ["author", "genre", "starred", "status"] {
        assert_eq!(count(&props, key), 1, "{key} in {props:?}");
    }
    assert_eq!(
        installed_type_packs(&vault, PERSONAL_SPACE).expect("installed"),
        vec![MEDIA_LIBRARY_PACK_ID.to_string()]
    );
}

#[test]
fn mkt_tpk_210_202_property_with_other_format_is_kept_and_skipped() {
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
fn mkt_tpk_210_202_bad_manifest_is_refused() {
    let err = TypePack::from_json(
        r#"{"pack_id":"pack-bad","name":"Bad","version":"0.1.0",
            "types":[{"name":"Thing","properties":["Missing"]}]}"#,
    );
    assert!(err.is_err());
}

#[test]
fn mkt_tpk_210_202_remove_hides_only_what_the_pack_added_and_keeps_values() {
    let (_dir, vault) = vault();
    install_type_pack(&vault, PERSONAL_SPACE, &media_library_pack()).expect("install");
    let book = vault
        .create_object(
            PERSONAL_SPACE,
            ObjectType::Custom("book".to_string()),
            "Dune",
            None,
        )
        .expect("book");
    vault
        .set_object_property(&book.id, "starred", "checkbox", "true", true)
        .expect("star");

    let removal =
        uninstall_type_pack(&vault, PERSONAL_SPACE, MEDIA_LIBRARY_PACK_ID).expect("remove");
    assert!(removal.hidden_types.contains(&"book".to_string()));
    assert!(!removal.hidden_properties.contains(&"status".to_string()));

    let types = visible_types(&vault);
    assert!(!types.contains(&"book".to_string()), "{types:?}");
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
        .get_object(&book.id)
        .expect("read")
        .expect("book kept");
    assert!(kept.public_properties.contains_key("starred"), "{kept:?}");
    let rows = vault
        .query_objects(
            PERSONAL_SPACE,
            Some(&ObjectType::Custom("book".to_string())),
            &[],
            Some(&QueryCapability::owner()),
        )
        .expect("query");
    assert_eq!(rows.len(), 1);

    // Installing again brings the same types and properties back, with no duplicates.
    let again =
        install_type_pack(&vault, PERSONAL_SPACE, &media_library_pack()).expect("reinstall");
    assert!(again.added_types.contains(&"book".to_string()), "{again:?}");
    let types = visible_types(&vault);
    assert_eq!(count(&types, "book"), 1, "{types:?}");
    assert!(uninstall_type_pack(&vault, PERSONAL_SPACE, "pack-not-there").is_err());
}

/// Time blocking (CNTRL-F-061, #318): Start date `ENG.VLT.320.290.COR` and End date
/// `ENG.VLT.320.291.COR`, with time, on the built-in Task and Time block types.
#[test]
fn mkt_tpk_210_202_time_blocking_adds_dates_with_time_to_task_and_time_block() {
    let (_dir, vault) = vault();
    assert!(first_party_type_packs()
        .iter()
        .any(|pack| pack.pack_id == TIME_BLOCKING_PACK_ID));
    let wanted = vec![TIME_BLOCKING_PACK_ID.to_string()];
    let missing = missing_packs(&vault, PERSONAL_SPACE, &wanted).expect("missing");
    assert_eq!(missing.len(), 1);
    assert_eq!(missing[0].pack_id, TIME_BLOCKING_PACK_ID);

    let types_before = visible_types(&vault);
    let report = install_type_pack(&vault, PERSONAL_SPACE, &time_blocking_pack()).expect("install");
    assert!(report.kept_without_time.is_empty(), "{report:?}");
    for key in ["start_date", "end_date"] {
        assert!(
            report.added_properties.contains(&key.to_string()),
            "{report:?}"
        );
        let prop = vault
            .library_property(PERSONAL_SPACE, key)
            .expect("read")
            .expect(key);
        assert_eq!(prop.format, PropertyFormat::Date);
        assert!(prop.date_includes_time, "{key} has time on");
        for ty in ["task", "time_block"] {
            assert!(
                prop.used_by_types.iter().any(|t| t == ty),
                "{key} on {ty}: {:?}",
                prop.used_by_types
            );
        }
    }
    // Task and Time block are the built-in keys, never a second copy.
    let types = visible_types(&vault);
    assert_eq!(count(&types, "task"), 1, "{types:?}");
    assert_eq!(count(&types, "time_block"), 1, "{types:?}");
    if types_before.iter().any(|t| t == "task") {
        assert!(
            report.reused_types.contains(&"task".to_string()),
            "{report:?}"
        );
    }

    let again = install_type_pack(&vault, PERSONAL_SPACE, &time_blocking_pack()).expect("again");
    assert_eq!(again.added_types, report.added_types);
    assert_eq!(again.added_properties, report.added_properties);
    let props = visible_properties(&vault);
    assert_eq!(count(&props, "start_date"), 1, "{props:?}");
    assert_eq!(count(&props, "end_date"), 1, "{props:?}");
    assert_eq!(count(&visible_types(&vault), "time_block"), 1);
    assert!(missing_packs(&vault, PERSONAL_SPACE, &wanted)
        .expect("missing")
        .is_empty());

    let removal =
        uninstall_type_pack(&vault, PERSONAL_SPACE, TIME_BLOCKING_PACK_ID).expect("remove");
    assert!(removal
        .hidden_properties
        .contains(&"start_date".to_string()));
    assert!(removal.hidden_properties.contains(&"end_date".to_string()));
    assert!(!removal.hidden_types.contains(&"task".to_string()));
    let props = visible_properties(&vault);
    assert_eq!(count(&props, "start_date"), 0, "{props:?}");
    assert_eq!(count(&props, "end_date"), 0, "{props:?}");
}

#[test]
fn mkt_tpk_210_202_time_blocking_keeps_an_existing_start_date_without_time() {
    let (_dir, vault) = vault();
    vault
        .define_library_property(
            PERSONAL_SPACE,
            LibraryPropertyDraft {
                name: "Start date".to_string(),
                format: PropertyFormat::Date,
                options: Vec::new(),
                date_includes_time: false,
                allowed_type_keys: Vec::new(),
                display_format: None,
                type_keys: Vec::new(),
            },
        )
        .expect("own start date");

    let report = install_type_pack(&vault, PERSONAL_SPACE, &time_blocking_pack()).expect("install");
    assert!(
        report.reused_properties.contains(&"start_date".to_string()),
        "{report:?}"
    );
    assert_eq!(report.kept_without_time, vec!["start_date".to_string()]);
    assert!(report.summary().contains("kept start_date without time"));
    let start = vault
        .library_property(PERSONAL_SPACE, "start_date")
        .expect("read")
        .expect("start");
    assert!(!start.date_includes_time, "user's setting is kept");
    assert!(start.used_by_types.iter().any(|t| t == "task"));
    let end = vault
        .library_property(PERSONAL_SPACE, "end_date")
        .expect("read")
        .expect("end");
    assert!(end.date_includes_time);

    // Removing the pack leaves the user's own Start date visible.
    uninstall_type_pack(&vault, PERSONAL_SPACE, TIME_BLOCKING_PACK_ID).expect("remove");
    let props = visible_properties(&vault);
    assert_eq!(count(&props, "start_date"), 1, "{props:?}");
    assert_eq!(count(&props, "end_date"), 0, "{props:?}");
}
