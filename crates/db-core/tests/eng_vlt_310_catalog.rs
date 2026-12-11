//! Catalog seed tests for Alpha built-in types (`ENG.VLT.310.2xx.COR`).
//!
//! One hand-written `#[test] fn` per Dewey ID (gate `ENG.OPS.020.102`).

use db_core::catalog::{type_seed_by_key, SeedClass};
use db_core::model::{type_icon, type_is_hidden, type_layout_of, type_name, type_plural_name};
use db_core::schema_tier::{is_shipped_default, schema_tier, SchemaTier};
use db_core::VaultManager;

fn assert_seeded_type(key: &str, expected_code: &str) {
    let seed = type_seed_by_key(key)
        .unwrap_or_else(|| panic!("missing catalog seed for type key `{key}`"));
    assert_eq!(seed.code, expected_code, "Dewey code mismatch for `{key}`");

    let dir = tempfile::tempdir().expect("tempdir");
    let vault = VaultManager::init_or_load(dir.path()).expect("init_or_load");
    let created_space = vault
        .create_space("Catalog Check", true)
        .expect("create_space");

    for space_id in ["space-personal-vault", created_space.space_id.as_str()] {
        let doc = vault
            .type_object_by_key(space_id, key)
            .expect("type_object_by_key")
            .unwrap_or_else(|| panic!("missing seeded type `{key}` in `{space_id}`"));
        assert_eq!(type_name(&doc), seed.name, "name mismatch in `{space_id}`");
        assert_eq!(
            type_plural_name(&doc),
            seed.plural,
            "plural mismatch in `{space_id}`"
        );
        assert_eq!(type_icon(&doc), seed.icon, "icon mismatch in `{space_id}`");
        assert_eq!(
            type_layout_of(&doc),
            seed.layout,
            "layout mismatch in `{space_id}`"
        );
        assert_eq!(
            type_is_hidden(&doc),
            seed.hidden,
            "hidden flag mismatch for `{key}` in `{space_id}`"
        );

        match seed.class {
            SeedClass::System => {
                assert_eq!(
                    schema_tier(&doc),
                    Some(SchemaTier::System),
                    "`{key}` should be System in `{space_id}`"
                );
                assert!(
                    !is_shipped_default(&doc),
                    "System type `{key}` must not carry is_default"
                );
            }
            SeedClass::UserDefault => {
                assert_eq!(
                    schema_tier(&doc),
                    Some(SchemaTier::User),
                    "`{key}` should be User in `{space_id}`"
                );
                assert!(
                    is_shipped_default(&doc),
                    "User default type `{key}` must carry is_default"
                );
            }
        }
    }
}

/// Dewey: `ENG.VLT.310.205.COR`
#[test]
fn eng_vlt_310_205_collection_type() {
    assert_seeded_type("collection", "ENG.VLT.310.205.COR");
}

/// Dewey: `ENG.VLT.310.213.COR`
#[test]
fn eng_vlt_310_213_file_type() {
    assert_seeded_type("file", "ENG.VLT.310.213.COR");
}

/// Dewey: `ENG.VLT.310.215.COR`
#[test]
fn eng_vlt_310_215_image_type() {
    assert_seeded_type("image", "ENG.VLT.310.215.COR");
}

/// Dewey: `ENG.VLT.310.224.COR`
#[test]
fn eng_vlt_310_224_project_type() {
    assert_seeded_type("project", "ENG.VLT.310.224.COR");
}

/// Dewey: `ENG.VLT.310.225.COR`
#[test]
fn eng_vlt_310_225_property_type() {
    assert_seeded_type("system/property", "ENG.VLT.310.225.COR");
}

/// Dewey: `ENG.VLT.310.226.COR`
#[test]
fn eng_vlt_310_226_property_option_type() {
    assert_seeded_type("system/option", "ENG.VLT.310.226.COR");
}

/// Dewey: `ENG.VLT.310.227.COR`
#[test]
fn eng_vlt_310_227_query_type() {
    assert_seeded_type("query", "ENG.VLT.310.227.COR");
}

/// Dewey: `ENG.VLT.310.233.COR`
#[test]
fn eng_vlt_310_233_space_member_type() {
    assert_seeded_type("system/member", "ENG.VLT.310.233.COR");
}

/// Dewey: `ENG.VLT.310.234.COR`
#[test]
fn eng_vlt_310_234_task_type() {
    assert_seeded_type("task", "ENG.VLT.310.234.COR");
}

/// Dewey: `ENG.VLT.310.235.COR`
#[test]
fn eng_vlt_310_235_template_type() {
    assert_seeded_type("system/template", "ENG.VLT.310.235.COR");
}

/// Dewey: `ENG.VLT.310.238.COR`
#[test]
fn eng_vlt_310_238_type_type() {
    assert_seeded_type("system/type", "ENG.VLT.310.238.COR");
}

/// Dewey: `ENG.VLT.310.240.COR`
#[test]
fn eng_vlt_310_240_view_type() {
    assert_seeded_type("system/view", "ENG.VLT.310.240.COR");
}

/// Dewey: `ENG.VLT.310.219.COR`
#[test]
fn eng_vlt_310_219_note_type() {
    assert_seeded_type("note", "ENG.VLT.310.219.COR");

    let dir = tempfile::tempdir().expect("tempdir");
    let vault = VaultManager::init_or_load(dir.path()).expect("init_or_load");
    let space = "space-personal-vault";

    // Note is the Space default type and cannot be deleted until another default is picked.
    assert_eq!(
        vault.space_default_type(space).expect("default"),
        db_core::ObjectType::Note
    );
    let note_type = vault
        .type_object_by_key(space, "note")
        .expect("lookup")
        .expect("note type");
    assert!(matches!(
        vault.bin_type_object(&note_type.id, false).unwrap_err(),
        db_core::VaultError::DefaultTypeInUse { ref key } if key == "note"
    ));

    // A legacy "Page / Note" type renames to "Note" / "Notes" on reconcile.
    vault
        .update_object_type(space, "note", Some("Page / Note"), None)
        .expect("simulate legacy name");
    vault.reconcile_schema_tiers(space).expect("reconcile");
    let after = vault
        .type_object_by_key(space, "note")
        .expect("lookup")
        .expect("note type");
    assert_eq!(type_name(&after), "Note");
    assert_eq!(type_plural_name(&after), "Notes");
    assert_eq!(schema_tier(&after), Some(SchemaTier::User));
    assert!(is_shipped_default(&after));
}

/// Dewey: `ENG.VLT.310.221.COR`
#[test]
fn eng_vlt_310_221_no_page_type() {
    let dir = tempfile::tempdir().expect("tempdir");
    let vault = VaultManager::init_or_load(dir.path()).expect("init_or_load");
    let space = "space-personal-vault";

    // No Page type exists in a fresh Space, and legacy slugs resolve to Note.
    assert!(
        vault
            .type_object_by_key(space, "page")
            .expect("lookup")
            .is_none(),
        "Page type must not be seeded"
    );
    assert_eq!(
        vault.resolve_type_from_key(space, "page"),
        db_core::ObjectType::Note
    );
    assert_eq!(
        vault.resolve_type_from_key(space, "note"),
        db_core::ObjectType::Note
    );
    assert_eq!(
        vault.resolve_type_from_key(space, "page / note"),
        db_core::ObjectType::Note
    );

    // If a vault has a legacy Page object and a separate Page type, reconcile moves
    // the object to Note and bins the Page type without losing data.
    let legacy_page_obj = vault
        .create_object(space, db_core::ObjectType::Page, "Old Page", None)
        .expect("legacy page obj");
    let legacy_page_type = vault
        .create_type_object(space, "page", "Page", "Pages", db_core::ObjectLayout::Basic)
        .expect("legacy page type");
    vault.reconcile_schema_tiers(space).expect("reconcile");

    let migrated = vault
        .get_object(&legacy_page_obj.id)
        .expect("get")
        .expect("migrated obj");
    assert_eq!(migrated.object_type, db_core::ObjectType::Note);
    assert_eq!(migrated.title(), "Old Page");
    assert!(
        !vault
            .list_type_library(space, false)
            .expect("library")
            .iter()
            .any(|row| row.type_key == "page"),
        "legacy Page type should be binned/hidden after reconcile (id={})",
        legacy_page_type.id
    );
}
