//! Dewey: `CVS.SCM.260.201.DSK` — a property can be limited to one collection instead of the whole space.

#[path = "support/sprint28.rs"]
mod support;

use central_shell::Sprint28Surface;
use db_core::{LibraryPropertyDraft, ObjectType, PropertyFormat, VaultManager};
use support::{drive, owner, show, SPACE};

fn text_property(name: &str) -> LibraryPropertyDraft {
    LibraryPropertyDraft {
        name: name.to_string(),
        format: PropertyFormat::Text,
        options: Vec::new(),
        date_includes_time: false,
        relation_type_keys: Vec::new(),
        display_format: None,
        type_keys: vec!["task".to_string()],
    }
}

pub fn cvs_scm_260_201_property_limited_to_one_collection() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let cap = owner();
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let estimate = vault
        .define_library_property(SPACE, text_property("Estimate"))
        .expect("estimate");
    let notes = vault
        .define_library_property(SPACE, text_property("Field Notes"))
        .expect("notes");
    let inside = vault
        .create_object(SPACE, ObjectType::Task, "Inside", None)
        .expect("inside");
    let outside = vault
        .create_object(SPACE, ObjectType::Task, "Outside", None)
        .expect("outside");
    let sprint = vault
        .create_collection_object(SPACE, "Sprint", std::slice::from_ref(&inside.id))
        .expect("sprint");
    let backlog = vault
        .create_collection_object(SPACE, "Backlog", std::slice::from_ref(&outside.id))
        .expect("backlog");
    assert!(vault
        .property_applies_to_object(SPACE, &estimate.key, &outside.id, Some(&cap))
        .expect("space wide"));
    vault
        .limit_property_to_collection(SPACE, &estimate.key, &sprint.id)
        .expect("limit");
    assert!(vault
        .property_applies_to_object(SPACE, &estimate.key, &inside.id, Some(&cap))
        .expect("inside"));
    assert!(!vault
        .property_applies_to_object(SPACE, &estimate.key, &outside.id, Some(&cap))
        .expect("outside"));
    assert!(vault
        .property_applies_to_object(SPACE, &notes.key, &outside.id, Some(&cap))
        .expect("notes stay space wide"));
    let inside_keys = vault
        .properties_for_object(SPACE, &inside.id, Some(&cap))
        .expect("inside keys");
    let outside_keys = vault
        .properties_for_object(SPACE, &outside.id, Some(&cap))
        .expect("outside keys");
    assert!(inside_keys.contains(&estimate.key));
    assert!(inside_keys.contains(&notes.key));
    assert!(!outside_keys.contains(&estimate.key));
    assert!(outside_keys.contains(&notes.key));
    let _backlog = backlog;
    let summary = format!(
        "limited:{}|collection:Sprint|inside:yes|outside:no|space:{}",
        estimate.key, notes.key
    );
    let expected = summary.clone();
    drive(move |window| async move {
        show(
            &window,
            Sprint28Surface {
                collection_limit: summary,
                ..Sprint28Surface::default()
            },
            "CVS.SCM.260.201.DSK",
            &expected,
        )
    });
}
