//! Dewey: `CVS.BLK.410.208.DSK` — export object as Markdown (vault API; sprint 55/59).

use db_core::{ObjectType, PropertyValue, VaultManager};

pub fn cvs_blk_410_208_export_object_as_markdown() {
    let dir = tempfile::tempdir().expect("temp");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let note = vault
        .create_object("space-personal-vault", ObjectType::Note, "Ship marks", None)
        .expect("note");
    vault
        .set_property_value(
            &note.id,
            "body",
            PropertyValue::Text("Marks notes\n\n- item\n\nAlpha meets Helo Central".into()),
            true,
        )
        .expect("body");
    let out = dir.path().join("ship.md");
    vault
        .export_objects_markdown(&[note.id.clone()], &out)
        .expect("export");
    let value = std::fs::read_to_string(&out).expect("read");
    assert!(value.contains("# Ship marks"), "{value}");
    assert!(value.contains("Marks notes"), "{value}");
    assert!(value.contains("- item"), "{value}");
    assert!(value.contains("Alpha meets Helo Central"), "{value}");
}
