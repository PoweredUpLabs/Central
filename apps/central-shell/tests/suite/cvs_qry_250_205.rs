//! Dewey: `CVS.QRY.250.205.DSK` — a saved view stays editable when a named property is gone.

#[path = "support/sprint22.rs"]
mod support;

use central_shell::Sprint22Surface;
use db_core::sprint22::{remove_view_from_group, NamedViewGroup};
use db_core::{
    LibraryPropertyDraft, ObjectType, PropertyFormat, PropertyValue, VaultError, VaultManager,
};
use support::{drive, show, SPACE};

fn select_draft(name: &str) -> LibraryPropertyDraft {
    LibraryPropertyDraft {
        name: name.to_string(),
        format: PropertyFormat::Select,
        options: Vec::new(),
        date_includes_time: false,
        relation_type_keys: Vec::new(),
        display_format: None,
        type_keys: vec!["task".to_string()],
    }
}

pub fn cvs_qry_250_205_view_stays_editable_when_property_gone() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let view = vault
        .create_object(SPACE, ObjectType::View, "Inbox", None)
        .expect("view");
    vault
        .define_library_property(SPACE, select_draft("Status"))
        .expect("status");
    vault
        .define_library_property(SPACE, select_draft("Priority"))
        .expect("priority");
    vault
        .uninstall_property(SPACE, "priority")
        .expect("hide priority");

    let state = vault
        .mark_view_against_library(&view.id, &["status".to_string(), "priority".to_string()])
        .expect("mark");
    assert!(state.editable);
    assert_eq!(state.marked, vec!["priority".to_string()]);
    assert_eq!(state.rule, "marked");
    assert_eq!(state.label(), "editable:1|marked:priority|rule:marked");

    vault
        .set_typed_property(
            &view.id,
            "s22_edit_state",
            PropertyValue::Text(
                r#"{"editable":false,"marked":["priority"],"rule":"open"}"#.to_string(),
            ),
            true,
        )
        .expect("tamper");
    let reloaded = vault.load_view_edit_state(&view.id).expect("reload rule");
    assert!(reloaded.editable);
    assert_eq!(reloaded.rule, "marked");
    assert_eq!(reloaded.marked, vec!["priority".to_string()]);

    let alone = NamedViewGroup {
        name: "Inbox".to_string(),
        view_ids: vec![view.id.clone()],
    };
    let refused = remove_view_from_group(&alone, &view.id);
    assert!(!refused.removed);
    assert_eq!(refused.view_ids, vec![view.id.clone()]);
    vault
        .save_named_view_group(&view.id, &alone)
        .expect("save last view");

    let other = vault
        .create_object(SPACE, ObjectType::View, "Board", None)
        .expect("other");
    let pair = NamedViewGroup {
        name: "Inbox".to_string(),
        view_ids: vec![view.id.clone(), other.id.clone()],
    };
    let removed = remove_view_from_group(&pair, &other.id);
    assert!(removed.removed);
    assert_eq!(removed.view_ids, vec![view.id.clone()]);
    vault
        .save_named_view_group(
            &view.id,
            &NamedViewGroup {
                name: "Inbox".to_string(),
                view_ids: removed.view_ids,
            },
        )
        .expect("save remaining");

    let empty = NamedViewGroup {
        name: "Inbox".to_string(),
        view_ids: Vec::new(),
    };
    match vault.save_named_view_group(&view.id, &empty) {
        Err(VaultError::ObjectNotFound(message)) => {
            assert!(message.contains("at least one view"), "{message}");
        }
        other => panic!("empty group should be refused, got {other:?}"),
    }
    let kept = vault.load_named_view_group(&view.id).expect("kept group");
    assert_eq!(kept.view_ids.len(), 1);
    assert_eq!(kept.view_ids[0], view.id);

    let summary = format!("{}|refused:1|kept:1", reloaded.label());
    let expected = summary.clone();
    drive(move |window| async move {
        show(
            &window,
            Sprint22Surface {
                saved_view: summary,
                ..Sprint22Surface::default()
            },
            "CVS.QRY.250.205.DSK",
            &expected,
        )
    });
}
