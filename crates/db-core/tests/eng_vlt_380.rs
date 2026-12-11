//! Sprint 55 — Import and export acceptance tests (`ENG.VLT.380.*.COR`).

use db_core::{
    Condition, ConflictPolicy, ExportScope, FilterTree, FilterValue, ImportOpts, ObjectLayout,
    ObjectQuery, ObjectType, PropertyFormat, PropertyValue, QueryCapability, Summary, VaultManager,
    ViewColumn, ViewDef, ViewLayout, BUNDLE_FORMAT, BUNDLE_VERSION,
};
use std::fs;
use tempfile::tempdir;

fn personal() -> &'static str {
    "space-personal-vault"
}

#[test]
fn eng_vlt_380_201_import_each_format() {
    let dir = tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let folder = tempdir().unwrap();
    fs::write(
        folder.path().join("alpha.md"),
        "# Alpha note\n\nHello from markdown.\n",
    )
    .unwrap();
    fs::write(
        folder.path().join("beta.html"),
        "<html><head><title>Beta page</title></head><body><p>Tomatoes &amp; basil</p></body></html>",
    )
    .unwrap();
    fs::write(folder.path().join("gamma.txt"), "Gamma\nplain body\n").unwrap();
    fs::write(
        folder.path().join("rows.csv"),
        "title,body,place\nDelta,buy oats,town\n",
    )
    .unwrap();

    let report = vault
        .import_path(personal(), folder.path(), ImportOpts::default())
        .expect("import");
    assert_eq!(report.created_ids.len(), 4, "{report:?}");
    assert!(report.failures.is_empty(), "{:?}", report.failures);

    let page = vault
        .query_page(
            &ObjectQuery {
                space_id: personal().into(),
                object_types: vec![],
                filters: vec![],
                sort: vec![],
                offset: 0,
                limit: 100,
            },
            Some(&QueryCapability::owner()),
        )
        .unwrap();
    let titles: Vec<_> = page.rows.iter().map(|d| d.title().to_string()).collect();
    for expected in ["Alpha note", "Beta page", "Gamma", "Delta"] {
        assert!(
            titles.iter().any(|t| t == expected),
            "missing {expected} in {titles:?}"
        );
    }
    let beta = page.rows.iter().find(|d| d.title() == "Beta page").unwrap();
    let body = beta
        .public_properties
        .get("body")
        .and_then(PropertyValue::as_text)
        .unwrap_or("");
    assert!(body.contains("Tomatoes & basil"), "{body}");
}

#[test]
fn eng_vlt_380_202_markdown_export_round_trip_text() {
    let dir = tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let note = vault
        .create_object(personal(), ObjectType::Note, "Ship marks", None)
        .unwrap();
    vault
        .set_property_value(
            &note.id,
            "body",
            PropertyValue::Text("Marks notes\n\n- item\n\nSee related.".into()),
            true,
        )
        .unwrap();
    let related = vault
        .create_object(personal(), ObjectType::Note, "Related", None)
        .unwrap();
    vault
        .set_property_value(
            &note.id,
            "see_also",
            PropertyValue::Object(related.id.clone()),
            true,
        )
        .unwrap();

    let out = dir.path().join("export.md");
    vault
        .export_objects_markdown(&[note.id.clone()], &out)
        .unwrap();
    let markdown = fs::read_to_string(&out).unwrap();
    assert!(markdown.contains("# Ship marks"), "{markdown}");
    assert!(markdown.contains("Marks notes"), "{markdown}");
    assert!(markdown.contains("- item"), "{markdown}");
    assert!(
        markdown.contains(&format!("central://object/{}", related.id)),
        "{markdown}"
    );

    // Round-trip text: re-import into a fresh space folder path.
    let import_dir = tempdir().unwrap();
    fs::write(import_dir.path().join("ship.md"), &markdown).unwrap();
    let report = vault
        .import_path(
            personal(),
            import_dir.path(),
            ImportOpts {
                conflict: ConflictPolicy::Duplicate,
                object_type: None,
            },
        )
        .unwrap();
    assert!(!report.created_ids.is_empty());
    let imported = vault.get_object(&report.created_ids[0]).unwrap().unwrap();
    let body = imported
        .public_properties
        .get("body")
        .and_then(PropertyValue::as_text)
        .unwrap_or("");
    assert!(body.contains("Marks notes"), "{body}");
}

#[test]
fn eng_vlt_380_203_bundle_space_round_trip_with_file() {
    let source_dir = tempdir().unwrap();
    let dest_dir = tempdir().unwrap();
    let vault = VaultManager::init_or_load(source_dir.path()).unwrap();
    let space = vault.create_space("Bundle Lab", true).unwrap();
    let space_id = space.space_id.clone();

    // One custom type + two properties.
    vault
        .create_type_object(
            &space_id,
            "specimen",
            "Specimen",
            "Specimens",
            ObjectLayout::Basic,
        )
        .unwrap();
    vault
        .create_property_object(&space_id, "habitat", "Habitat", PropertyFormat::Text)
        .unwrap();
    vault
        .create_property_object(&space_id, "score", "Score", PropertyFormat::Number)
        .unwrap();

    // Ten objects.
    let mut ids = Vec::new();
    for i in 0..10 {
        let doc = vault
            .create_object(&space_id, ObjectType::Note, &format!("Sample {i}"), None)
            .unwrap();
        vault
            .set_property_value(
                &doc.id,
                "habitat",
                PropertyValue::Text(format!("zone-{i}")),
                true,
            )
            .unwrap();
        vault
            .set_property_value(&doc.id, "score", PropertyValue::Number(i as f64), true)
            .unwrap();
        ids.push(doc.id);
    }

    // One view on a collection owner.
    let owner = vault
        .create_object(&space_id, ObjectType::Collection, "Samples", None)
        .unwrap();
    let mut view = ViewDef::new("view-samples", "All samples", ViewLayout::Grid);
    view.filter = FilterTree::Rule {
        property_key: "habitat".into(),
        condition: Condition::Equal,
        value: FilterValue::Text("zone-1".into()),
    };
    view.columns = vec![ViewColumn {
        property_key: "habitat".into(),
        visible: true,
        width: 160,
        summary: Summary::None,
    }];
    vault.save_view(&owner.id, &view).unwrap();

    // One image file.
    let png = b"\x89PNG\r\n\x1a\ncentral-test-image";
    let file = vault
        .create_file_object_from_bytes(&space_id, "shot.png", "image/png", png)
        .unwrap();
    let file_cid = file.public_properties.get("cid").cloned().expect("cid");

    let bundle = source_dir.path().join("bundle");
    vault
        .export_bundle(
            ExportScope::Space {
                space_id: space_id.clone(),
            },
            &bundle,
        )
        .unwrap();
    assert!(bundle.join("manifest.json").is_file());
    let manifest = fs::read_to_string(bundle.join("manifest.json")).unwrap();
    assert!(manifest.contains(BUNDLE_FORMAT));
    assert!(manifest.contains(&BUNDLE_VERSION.to_string()));

    let dest = VaultManager::init_or_load(dest_dir.path()).unwrap();
    let report = dest.import_bundle(&bundle).unwrap();
    assert!(!report.created_ids.is_empty());

    let imported_spaces = dest.list_spaces().unwrap();
    let imported = imported_spaces
        .into_iter()
        .find(|s| {
            s.name == "Bundle Lab" || s.space_id.contains("imported") || s.space_id == space_id
        })
        .expect("imported space");

    let page = dest
        .query_page(
            &ObjectQuery {
                space_id: imported.space_id.clone(),
                object_types: vec![],
                filters: vec![],
                sort: vec![("title".into(), true)],
                offset: 0,
                limit: 200,
            },
            Some(&QueryCapability::owner()),
        )
        .unwrap();
    let sample_titles: Vec<_> = page
        .rows
        .iter()
        .filter(|d| d.title().starts_with("Sample "))
        .map(|d| d.title().to_string())
        .collect();
    assert_eq!(sample_titles.len(), 10, "{sample_titles:?}");

    let sample_0 = page
        .rows
        .iter()
        .find(|d| d.title() == "Sample 0")
        .expect("sample 0");
    assert_eq!(
        sample_0
            .public_properties
            .get("habitat")
            .and_then(PropertyValue::as_text),
        Some("zone-0")
    );

    // Image bytes preserved (cid may remap; compare plaintext).
    let images = dest
        .query_objects(
            &imported.space_id,
            Some(&ObjectType::Image),
            &[],
            Some(&QueryCapability::owner()),
        )
        .unwrap();
    assert!(!images.is_empty(), "expected imported image");
    let img = &images[0];
    let cid = match img.public_properties.get("cid") {
        Some(PropertyValue::CidAttachment(c)) => c.clone(),
        _ => panic!("missing cid on image"),
    };
    let keys = dest.space_keys_for(&imported.space_id).expect("keys");
    let bytes = db_core::model::file_object::get_cas_bytes_open(
        dest.data_dir(),
        &imported.space_id,
        &keys,
        &cid,
    )
    .unwrap()
    .expect("image bytes");
    assert_eq!(bytes, png);

    // Original cid may differ after reseal; ensure file object still points at readable bytes.
    let _ = file_cid;
    let _ = ids;
}

#[test]
fn eng_vlt_380_204_view_export_subset() {
    let dir = tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let space = personal();
    let keep = vault
        .create_object(space, ObjectType::Task, "Keep me", None)
        .unwrap();
    vault
        .set_property_value(&keep.id, "status", PropertyValue::Text("open".into()), true)
        .unwrap();
    let drop = vault
        .create_object(space, ObjectType::Task, "Drop me", None)
        .unwrap();
    vault
        .set_property_value(&drop.id, "status", PropertyValue::Text("done".into()), true)
        .unwrap();

    // Type-owner view: resolve_view_source lists objects of that type, then filters.
    let owner = vault
        .create_object(space, ObjectType::Task, "Task type owner", None)
        .unwrap();
    let mut view = ViewDef::new("open-tasks", "Open", ViewLayout::List);
    view.filter = FilterTree::Rule {
        property_key: "status".into(),
        condition: Condition::Equal,
        value: FilterValue::Text("open".into()),
    };
    vault.save_view(&owner.id, &view).unwrap();

    let bundle = dir.path().join("view-bundle");
    vault
        .export_bundle(
            ExportScope::View {
                owner_id: owner.id.clone(),
                view_id: "open-tasks".into(),
            },
            &bundle,
        )
        .unwrap();

    let objects_dir = bundle.join("objects");
    let mut names = Vec::new();
    for entry in fs::read_dir(&objects_dir).unwrap() {
        let entry = entry.unwrap();
        let doc: db_core::ObjectDoc =
            serde_json::from_slice(&fs::read(entry.path()).unwrap()).unwrap();
        names.push(doc.title().to_string());
    }
    assert!(names.iter().any(|n| n == "Keep me"), "{names:?}");
    assert!(!names.iter().any(|n| n == "Drop me"), "{names:?}");
}

#[test]
fn eng_vlt_380_101_bad_manifest_version() {
    let dir = tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let bundle = dir.path().join("bad-bundle");
    fs::create_dir_all(&bundle).unwrap();
    fs::write(
        bundle.join("manifest.json"),
        r#"{"format":"central-portable-bundle","version":99,"space_id":"x","object_ids":[],"scope":"space"}"#,
    )
    .unwrap();
    fs::write(
        bundle.join("space.json"),
        r#"{"space_id":"x","name":"X","visibility":"private","owner_pubkey":"","ucan_root_cid":"","relay_url":null,"installed_packs":[]}"#,
    )
    .unwrap();

    let err = vault.import_bundle(&bundle).expect_err("version 99");
    let msg = err.to_string();
    assert!(
        msg.contains("unsupported manifest version") || msg.contains("version 99"),
        "{msg}"
    );
}
