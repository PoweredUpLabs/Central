mod common;

use common::label;
use db_core::{ObjectType, SchemaRegistry};
use slint::platform::PointerEventButton;

/// Dewey: `TOL.VOT.110.201.DSK`
#[test]
fn tol_vot_110_201_inject_voting_topic_schema() {
    let mut registry = SchemaRegistry::default();
    let schema = tool_community_engine::inject_voting_topic_schema(&mut registry);
    assert_eq!(schema.object_type, ObjectType::VotingTopic);
    assert_eq!(schema.display_name, "VotingTopic");
    let keys: Vec<_> = schema
        .properties
        .iter()
        .map(|prop| prop.key.as_str())
        .collect();
    assert_eq!(keys, ["title", "upvotes", "downvotes", "stage"]);
    let doc = tool_community_engine::create_voting_topic(
        "voting-topic-sample",
        "space-personal-vault",
        "Ship time tools",
        3,
        0,
        "RFC",
    );
    registry
        .validate(&doc)
        .expect("injected VotingTopic accepts a topic");

    common::with_shell(|window| async move {
        let control = label(&window, "TOL.VOT.110.201.DSK");
        assert_eq!(control.len(), 1);
        assert_eq!(control[0].accessible_value().as_deref(), Some("absent"));
        control[0].single_click(PointerEventButton::Left).await;
        let control = label(&window, "TOL.VOT.110.201.DSK");
        assert_eq!(
            control[0].accessible_value().as_deref(),
            Some("injected:voting_topic")
        );
    });
}
