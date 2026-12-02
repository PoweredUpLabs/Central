//! Dewey: `CVS.QRY.210.205.DSK` — batch edit adds or removes one multi-value and leaves the rest.

#[path = "support/sprint28.rs"]
mod support;

use central_shell::Sprint28Surface;
use db_core::sprint28::MultiValueEdit;
use db_core::{ObjectType, PropertyValue, VaultManager};
use support::{drive, show, SPACE};

fn tags(doc: &db_core::ObjectDoc) -> Vec<String> {
    match doc.public_properties.get("tags") {
        Some(PropertyValue::MultiSelect(values)) => values.clone(),
        _ => Vec::new(),
    }
}

pub fn cvs_qry_210_205_batch_edit_adds_or_removes_one_value() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let alpha = vault
        .create_object(SPACE, ObjectType::Task, "Alpha", None)
        .expect("alpha");
    let beta = vault
        .create_object(SPACE, ObjectType::Task, "Beta", None)
        .expect("beta");
    vault
        .set_typed_property(
            &alpha.id,
            "tags",
            PropertyValue::MultiSelect(vec!["blue".to_string(), "green".to_string()]),
            true,
        )
        .expect("alpha tags");
    vault
        .set_typed_property(
            &beta.id,
            "tags",
            PropertyValue::MultiSelect(vec!["green".to_string()]),
            true,
        )
        .expect("beta tags");
    let ids = vec![alpha.id.clone(), beta.id.clone()];
    let added = vault
        .batch_edit_one_value(&ids, "tags", "red", MultiValueEdit::Add)
        .expect("add");
    assert_eq!(tags(&added[0]), vec!["blue", "green", "red"]);
    assert_eq!(tags(&added[1]), vec!["green", "red"]);
    let removed = vault
        .batch_edit_one_value(&ids, "tags", "green", MultiValueEdit::Remove)
        .expect("remove");
    assert_eq!(tags(&removed[0]), vec!["blue", "red"]);
    assert_eq!(tags(&removed[1]), vec!["red"]);
    let summary = "add:blue|green|red+green|red|remove:blue|red+red".to_string();
    let expected = summary.clone();
    drive(move |window| async move {
        show(
            &window,
            Sprint28Surface {
                batch_edit: summary,
                ..Sprint28Surface::default()
            },
            "CVS.QRY.210.205.DSK",
            &expected,
        )
    });
}
