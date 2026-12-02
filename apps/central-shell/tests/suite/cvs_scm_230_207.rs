//! Dewey: `CVS.SCM.230.207.DSK` — an object-link picker requires types and a saved condition.

#[path = "support/sprint22.rs"]
mod support;

use central_shell::Sprint22Surface;
use db_core::sprint22::{
    titles_of, ComparisonOp, FilterClause, FilterGroup, FilterJoin, FilterNode, LinkPicker,
};
use db_core::{ObjectType, PropertyValue, QueryCapability, VaultManager};
use support::{drive, show, SPACE};

pub fn cvs_scm_230_207_link_picker_types_and_condition() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let owner = QueryCapability::owner();
    vault
        .create_object(SPACE, ObjectType::Task, "Apple", Some("Todo"))
        .expect("apple");
    vault
        .create_object(SPACE, ObjectType::Task, "Mango", Some("Done"))
        .expect("mango");
    let condition = FilterGroup {
        join: FilterJoin::And,
        children: vec![FilterNode::Clause {
            clause: FilterClause::Comparison {
                property: "status".to_string(),
                op: ComparisonOp::Eq,
                value: PropertyValue::Select("Todo".to_string()),
            },
        }],
    };
    assert_eq!(condition.label(), "and(cmp:status=Todo)");
    vault
        .save_link_picker(
            SPACE,
            "related",
            &LinkPicker {
                types: vec![ObjectType::Task],
                condition: condition.clone(),
            },
        )
        .expect("picker");
    let hits = vault
        .link_picker_candidates(SPACE, "related", 0, Some(&owner))
        .expect("candidates");
    assert_eq!(titles_of(&hits), vec!["Apple".to_string()]);
    let summary = format!("types:task|{}|Apple", condition.label());
    let expected = summary.clone();
    drive(move |window| async move {
        show(
            &window,
            Sprint22Surface {
                link_picker: summary,
                ..Sprint22Surface::default()
            },
            "CVS.SCM.230.207.DSK",
            &expected,
        )
    });
}
