//! Dewey: `CVS.QRY.250.204.DSK` — edit the types and properties a query watches.

#[path = "support/sprint22.rs"]
mod support;

use central_shell::Sprint22Surface;
use db_core::sprint22::titles_of;
use db_core::{ObjectType, QueryCapability, QuerySource, VaultManager};
use support::{drive, show, SPACE};

pub fn cvs_qry_250_204_edit_query_watch() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let owner = QueryCapability::owner();
    vault
        .create_object(SPACE, ObjectType::Task, "Apple", Some("Todo"))
        .expect("apple");
    vault
        .create_object(SPACE, ObjectType::Note, "Scratch", None)
        .expect("scratch");
    let query = vault
        .create_query_object(
            SPACE,
            "Watch",
            &QuerySource {
                types: vec![ObjectType::Task],
                properties: vec!["status".to_string()],
            },
        )
        .expect("query");
    let before = vault
        .evaluate_query_object(&query.id, Some(&owner))
        .expect("before");
    assert_eq!(titles_of(&before.objects), vec!["Apple".to_string()]);
    let after = vault
        .update_query_watch(
            &query.id,
            &QuerySource {
                types: vec![ObjectType::Task, ObjectType::Note],
                properties: vec!["status".to_string(), "priority".to_string()],
            },
            Some(&owner),
        )
        .expect("watch");
    let mut types: Vec<_> = after
        .source
        .types
        .iter()
        .map(|kind| kind.canonical_name().to_string())
        .collect();
    types.sort();
    let mut props = after.source.properties.clone();
    props.sort();
    let mut titles = titles_of(&after.objects);
    titles.sort();
    assert_eq!(types, vec!["note".to_string(), "task".to_string()]);
    assert_eq!(props, vec!["priority".to_string(), "status".to_string()]);
    assert_eq!(titles, vec!["Apple".to_string(), "Scratch".to_string()]);
    let summary = format!(
        "{}|{}|{}",
        types.join(","),
        props.join(","),
        titles.join(",")
    );
    let expected = summary.clone();
    drive(move |window| async move {
        show(
            &window,
            Sprint22Surface {
                query_source: summary,
                ..Sprint22Surface::default()
            },
            "CVS.QRY.250.204.DSK",
            &expected,
        )
    });
}
