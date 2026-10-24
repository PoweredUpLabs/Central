//! Vault support for Sprint 7 type schema and `system/template` objects.

use db_core::{ObjectType, PropertyFormat, VaultManager};

#[test]
fn cvs_scm_210_202_add_type_schema_property_keeps_format() {
    let dir = tempfile::tempdir().expect("temp vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let layout = vault
        .add_type_schema_property("space-personal-vault", "task", "Lane", "number")
        .expect("schema property");
    assert!(layout.panel_properties.iter().any(|key| key == "lane"));
    let registered = vault
        .indexer()
        .list_registered_properties("space-personal-vault")
        .expect("properties");
    let lane = registered
        .iter()
        .find(|property| property.key == "lane")
        .expect("lane");
    assert_eq!(lane.name, "Lane");
    assert_eq!(lane.format, PropertyFormat::Number);
}

#[test]
fn cvs_scm_220_201_save_template_and_220_202_apply_copies_block_bytes() {
    let dir = tempfile::tempdir().expect("temp vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let bytes = b"template-block-tree".to_vec();
    let template = vault
        .save_template_bytes(
            "space-personal-vault",
            None,
            "Standup",
            "task",
            bytes.clone(),
        )
        .expect("template");
    assert_eq!(template.object_type, ObjectType::Template);
    assert_eq!(template.title(), "Standup");
    assert_eq!(
        template
            .public_properties
            .get("target_type")
            .and_then(db_core::PropertyValue::as_text),
        Some("task")
    );

    let applied = vault
        .apply_template("space-personal-vault", &template.id, None)
        .expect("apply");
    assert_eq!(applied.object_type, ObjectType::Task);
    assert_eq!(applied.title(), "Standup");
    assert_eq!(applied.automerge_bytes, bytes);

    let layouts = vault
        .list_types_with_counts("space-personal-vault")
        .expect("layouts");
    let task = layouts
        .iter()
        .find(|(layout, _)| layout.object_type == ObjectType::Task)
        .expect("task layout");
    assert!(task.0.template_ids.contains(&template.id));
}
