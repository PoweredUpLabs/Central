//! Dewey: `CVS.QRY.110.206.DSK` — search inside the open view matches titles and body text.

#[path = "support/sprint28.rs"]
mod support;

use central_shell::Sprint28Surface;
use db_core::{FilterOperator, FilterPredicate, ObjectType, PropertyValue, VaultManager};
use support::{drive, owner, show, SPACE};

pub fn cvs_qry_110_206_search_inside_view_matches_titles_and_body() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let cap = owner();
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let filters = vec![FilterPredicate {
        property_key: "status".to_string(),
        operator: FilterOperator::Eq,
        value: PropertyValue::Select("Open".to_string()),
    }];
    let view = vault
        .save_sprint28_view(
            SPACE,
            None,
            "Notes",
            Some(&ObjectType::Note),
            &filters,
            &[],
            &[],
        )
        .expect("view");
    let title_hit = vault
        .create_object(SPACE, ObjectType::Note, "Meadow notes", None)
        .expect("title");
    vault
        .set_typed_property(
            &title_hit.id,
            "status",
            PropertyValue::Select("Open".to_string()),
            true,
        )
        .expect("status");
    let body_hit = vault
        .create_object(SPACE, ObjectType::Note, "Ridge", None)
        .expect("body");
    vault
        .set_typed_property(
            &body_hit.id,
            "status",
            PropertyValue::Select("Open".to_string()),
            true,
        )
        .expect("status");
    vault
        .append_body_block(&body_hit.id, "Walked the meadow at dusk")
        .expect("block");
    let closed = vault
        .create_object(SPACE, ObjectType::Note, "Closed meadow", None)
        .expect("closed");
    vault
        .set_typed_property(
            &closed.id,
            "body",
            PropertyValue::Text("meadow stays in the backlog".to_string()),
            true,
        )
        .expect("body");
    let other = vault
        .create_object(SPACE, ObjectType::Note, "Harbor", None)
        .expect("other");
    vault
        .set_typed_property(
            &other.id,
            "status",
            PropertyValue::Select("Open".to_string()),
            true,
        )
        .expect("status");
    let hits = vault
        .search_open_view(&view.view_id, "meadow", Some(&cap))
        .expect("search");
    let titles: Vec<_> = hits.iter().map(|doc| doc.title().to_string()).collect();
    assert_eq!(
        titles,
        vec!["Meadow notes".to_string(), "Ridge".to_string()]
    );
    assert!(!titles
        .iter()
        .any(|title| title == "Closed meadow" || title == "Harbor"));
    let summary = format!("hits:{}", titles.join(","));
    let expected = summary.clone();
    drive(move |window| async move {
        show(
            &window,
            Sprint28Surface {
                view_search: summary,
                ..Sprint28Surface::default()
            },
            "CVS.QRY.110.206.DSK",
            &expected,
        )
    });
}
