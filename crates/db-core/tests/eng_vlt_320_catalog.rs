//! Catalog seed tests for Alpha built-in properties (`ENG.VLT.320.2xx.COR`).
//!
//! One hand-written `#[test] fn` per Dewey ID (gate `ENG.OPS.020.102`).
//! Note: `320.220` (Description), `320.226` (Featured properties), and `320.280`
//! (Type properties) are tested in `crates/db-core/tests/eng_vlt_320_note_header.rs`.

use db_core::catalog::{property_seed_by_key, SeedClass};
use db_core::model::{property_format_of, property_is_hidden, property_name_of};
use db_core::schema_tier::{is_shipped_default, schema_tier, SchemaTier};
use db_core::VaultManager;

fn assert_seeded_property(key: &str, expected_code: &str) {
    let seed = property_seed_by_key(key)
        .unwrap_or_else(|| panic!("missing catalog seed for property key `{key}`"));
    assert_eq!(seed.code, expected_code, "Dewey code mismatch for `{key}`");

    let dir = tempfile::tempdir().expect("tempdir");
    let vault = VaultManager::init_or_load(dir.path()).expect("init_or_load");
    let created_space = vault
        .create_space("Property Catalog Check", true)
        .expect("create_space");

    for space_id in ["space-personal-vault", created_space.space_id.as_str()] {
        let doc = vault
            .property_object_by_key(space_id, key)
            .expect("property_object_by_key")
            .unwrap_or_else(|| panic!("missing seeded property `{key}` in `{space_id}`"));
        assert_eq!(
            property_name_of(&doc),
            seed.name,
            "name mismatch for `{key}` in `{space_id}`"
        );
        assert_eq!(
            property_format_of(&doc),
            seed.format,
            "format mismatch for `{key}` in `{space_id}`"
        );
        assert_eq!(
            property_is_hidden(&doc),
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
                    "System property `{key}` must not carry is_default"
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
                    "User default property `{key}` must carry is_default"
                );
            }
        }
    }
}

/// Dewey: `ENG.VLT.320.203.COR`
#[test]
fn eng_vlt_320_203_allowed_types_property() {
    assert_seeded_property("allowed_types", "ENG.VLT.320.203.COR");
}

/// Dewey: `ENG.VLT.320.206.COR`
#[test]
fn eng_vlt_320_206_assignee_property() {
    assert_seeded_property("assignee", "ENG.VLT.320.206.COR");
}

/// Dewey: `ENG.VLT.320.208.COR`
#[test]
fn eng_vlt_320_208_backlinks_property() {
    assert_seeded_property("backlinks", "ENG.VLT.320.208.COR");
}

/// Dewey: `ENG.VLT.320.210.COR`
#[test]
fn eng_vlt_320_210_collection_items_property() {
    assert_seeded_property("collection_items", "ENG.VLT.320.210.COR");
}

/// Dewey: `ENG.VLT.320.214.COR`
#[test]
fn eng_vlt_320_214_created_by_property() {
    assert_seeded_property("created_by", "ENG.VLT.320.214.COR");
}

/// Dewey: `ENG.VLT.320.215.COR`
#[test]
fn eng_vlt_320_215_created_date_property() {
    assert_seeded_property("created_date", "ENG.VLT.320.215.COR");
}

/// Dewey: `ENG.VLT.320.216.COR`
#[test]
fn eng_vlt_320_216_default_layout_property() {
    assert_seeded_property("default_layout", "ENG.VLT.320.216.COR");
}

/// Dewey: `ENG.VLT.320.221.COR`
#[test]
fn eng_vlt_320_221_done_property() {
    assert_seeded_property("done", "ENG.VLT.320.221.COR");
}

/// Dewey: `ENG.VLT.320.222.COR`
#[test]
fn eng_vlt_320_222_due_date_property() {
    assert_seeded_property("due_date", "ENG.VLT.320.222.COR");
}

/// Dewey: `ENG.VLT.320.225.COR`
#[test]
fn eng_vlt_320_225_favorite_property() {
    assert_seeded_property("favorite", "ENG.VLT.320.225.COR");
}

/// Dewey: `ENG.VLT.320.227.COR`
#[test]
fn eng_vlt_320_227_file_extension_property() {
    assert_seeded_property("file_extension", "ENG.VLT.320.227.COR");
}

/// Dewey: `ENG.VLT.320.229.COR`
#[test]
fn eng_vlt_320_229_format_property() {
    assert_seeded_property("format", "ENG.VLT.320.229.COR");
}

/// Dewey: `ENG.VLT.320.232.COR`
#[test]
fn eng_vlt_320_232_height_property() {
    assert_seeded_property("height", "ENG.VLT.320.232.COR");
}

/// Dewey: `ENG.VLT.320.233.COR`
#[test]
fn eng_vlt_320_233_hidden_property() {
    assert_seeded_property("hidden", "ENG.VLT.320.233.COR");
}

/// Dewey: `ENG.VLT.320.234.COR`
#[test]
fn eng_vlt_320_234_icon_property() {
    assert_seeded_property("icon", "ENG.VLT.320.234.COR");
}

/// Dewey: `ENG.VLT.320.235.COR`
#[test]
fn eng_vlt_320_235_in_bin_property() {
    assert_seeded_property("in_bin", "ENG.VLT.320.235.COR");
}

/// Dewey: `ENG.VLT.320.239.COR`
#[test]
fn eng_vlt_320_239_key_property() {
    assert_seeded_property("key", "ENG.VLT.320.239.COR");
}

/// Dewey: `ENG.VLT.320.240.COR`
#[test]
fn eng_vlt_320_240_last_modified_by_property() {
    assert_seeded_property("last_modified_by", "ENG.VLT.320.240.COR");
}

/// Dewey: `ENG.VLT.320.241.COR`
#[test]
fn eng_vlt_320_241_last_modified_date_property() {
    assert_seeded_property("last_modified_date", "ENG.VLT.320.241.COR");
}

/// Dewey: `ENG.VLT.320.242.COR`
#[test]
fn eng_vlt_320_242_last_opened_date_property() {
    assert_seeded_property("last_opened_date", "ENG.VLT.320.242.COR");
}

/// Dewey: `ENG.VLT.320.244.COR`
#[test]
fn eng_vlt_320_244_layout_property() {
    assert_seeded_property("layout", "ENG.VLT.320.244.COR");
}

/// Dewey: `ENG.VLT.320.245.COR`
#[test]
fn eng_vlt_320_245_linked_projects_property() {
    assert_seeded_property("linked_projects", "ENG.VLT.320.245.COR");
}

/// Dewey: `ENG.VLT.320.246.COR`
#[test]
fn eng_vlt_320_246_links_property() {
    assert_seeded_property("links", "ENG.VLT.320.246.COR");
}

/// Dewey: `ENG.VLT.320.248.COR`
#[test]
fn eng_vlt_320_248_maximum_values_property() {
    assert_seeded_property("maximum_values", "ENG.VLT.320.248.COR");
}

/// Dewey: `ENG.VLT.320.249.COR`
#[test]
fn eng_vlt_320_249_member_identity_property() {
    assert_seeded_property("member_identity", "ENG.VLT.320.249.COR");
}

/// Dewey: `ENG.VLT.320.251.COR`
#[test]
fn eng_vlt_320_251_mime_type_property() {
    assert_seeded_property("mime_type", "ENG.VLT.320.251.COR");
}

/// Dewey: `ENG.VLT.320.254.COR`
#[test]
fn eng_vlt_320_254_name_property() {
    assert_seeded_property("name", "ENG.VLT.320.254.COR");
}

/// Dewey: `ENG.VLT.320.255.COR`
#[test]
fn eng_vlt_320_255_option_color_property() {
    assert_seeded_property("option_color", "ENG.VLT.320.255.COR");
}

/// Dewey: `ENG.VLT.320.259.COR`
#[test]
fn eng_vlt_320_259_plural_name_property() {
    assert_seeded_property("plural_name", "ENG.VLT.320.259.COR");
}

/// Dewey: `ENG.VLT.320.260.COR`
#[test]
fn eng_vlt_320_260_priority_property() {
    assert_seeded_property("priority", "ENG.VLT.320.260.COR");
}

/// Dewey: `ENG.VLT.320.262.COR`
#[test]
fn eng_vlt_320_262_query_source_property() {
    assert_seeded_property("query_source", "ENG.VLT.320.262.COR");
}

/// Dewey: `ENG.VLT.320.265.COR`
#[test]
fn eng_vlt_320_265_size_property() {
    assert_seeded_property("size", "ENG.VLT.320.265.COR");
}

/// Dewey: `ENG.VLT.320.266.COR`
#[test]
fn eng_vlt_320_266_snippet_property() {
    assert_seeded_property("snippet", "ENG.VLT.320.266.COR");
}

/// Dewey: `ENG.VLT.320.268.COR`
#[test]
fn eng_vlt_320_268_space_property() {
    assert_seeded_property("space", "ENG.VLT.320.268.COR");
}

/// Dewey: `ENG.VLT.320.270.COR`
#[test]
fn eng_vlt_320_270_status_property() {
    assert_seeded_property("status", "ENG.VLT.320.270.COR");
}

/// Dewey: `ENG.VLT.320.273.COR`
#[test]
fn eng_vlt_320_273_tag_property() {
    assert_seeded_property("tag", "ENG.VLT.320.273.COR");
}

/// Dewey: `ENG.VLT.320.274.COR`
#[test]
fn eng_vlt_320_274_target_type_property() {
    assert_seeded_property("target_type", "ENG.VLT.320.274.COR");
}

/// Dewey: `ENG.VLT.320.275.COR`
#[test]
fn eng_vlt_320_275_tasks_property() {
    assert_seeded_property("tasks", "ENG.VLT.320.275.COR");
}

/// Dewey: `ENG.VLT.320.279.COR`
#[test]
fn eng_vlt_320_279_type_property() {
    assert_seeded_property("type", "ENG.VLT.320.279.COR");
}

/// Dewey: `ENG.VLT.320.282.COR`
#[test]
fn eng_vlt_320_282_view_definition_property() {
    assert_seeded_property("view_definition", "ENG.VLT.320.282.COR");
}

/// Dewey: `ENG.VLT.320.283.COR`
#[test]
fn eng_vlt_320_283_width_property() {
    assert_seeded_property("width", "ENG.VLT.320.283.COR");
}
