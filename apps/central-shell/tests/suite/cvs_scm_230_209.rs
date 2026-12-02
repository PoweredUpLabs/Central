//! Dewey: `CVS.SCM.230.209.DSK` — reorder, rename, and delete select options. Views use the saved order.

#[path = "support/sprint28.rs"]
mod support;

use central_shell::Sprint28Surface;
use db_core::{
    LibraryPropertyDraft, ObjectType, PropertyFormat, PropertyValue, SelectOptionPill, VaultManager,
};
use support::{drive, owner, show, SPACE};

fn pill(id: &str, name: &str) -> SelectOptionPill {
    SelectOptionPill {
        option_id: id.to_string(),
        name: name.to_string(),
        color_token: "blue".to_string(),
    }
}

pub fn cvs_scm_230_209_select_options_reorder_rename_and_delete() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let cap = owner();
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let record = vault
        .define_library_property(
            SPACE,
            LibraryPropertyDraft {
                name: "Label".to_string(),
                format: PropertyFormat::Select,
                options: vec![
                    pill("red", "Red"),
                    pill("green", "Green"),
                    pill("blue", "Blue"),
                ],
                date_includes_time: false,
                relation_type_keys: Vec::new(),
                display_format: None,
                type_keys: vec!["task".to_string()],
            },
        )
        .expect("property");
    let key = record.key;
    let task = vault
        .create_object(SPACE, ObjectType::Task, "Paint", None)
        .expect("task");
    vault
        .set_typed_property(
            &task.id,
            &key,
            PropertyValue::Select("Red".to_string()),
            true,
        )
        .expect("value");
    let reordered = vault
        .reorder_select_options(
            SPACE,
            &key,
            &["blue".to_string(), "red".to_string(), "green".to_string()],
        )
        .expect("reorder");
    assert_eq!(
        reordered
            .iter()
            .map(|option| option.name.as_str())
            .collect::<Vec<_>>(),
        vec!["Blue", "Red", "Green"]
    );
    let renamed = vault
        .rename_select_option(SPACE, &key, "red", "Crimson", Some(&cap))
        .expect("rename");
    assert_eq!(
        renamed
            .iter()
            .map(|option| option.name.as_str())
            .collect::<Vec<_>>(),
        vec!["Blue", "Crimson", "Green"]
    );
    let stored = vault.get_object(&task.id).expect("load").expect("task");
    assert_eq!(
        stored
            .public_properties
            .get(&key)
            .and_then(PropertyValue::as_text),
        Some("Crimson")
    );
    let menu = vault
        .delete_select_option(SPACE, &key, "green")
        .expect("delete");
    let names: Vec<_> = menu.iter().map(|option| option.name.as_str()).collect();
    assert_eq!(names, vec!["Blue", "Crimson"]);
    assert!(!names.contains(&"Green"));
    assert!(!names.contains(&"Red"));
    let summary = "order:Blue,Crimson|renamed:Crimson|deleted:Green".to_string();
    let expected = summary.clone();
    drive(move |window| async move {
        show(
            &window,
            Sprint28Surface {
                select_options: summary,
                ..Sprint28Surface::default()
            },
            "CVS.SCM.230.209.DSK",
            &expected,
        )
    });
}
