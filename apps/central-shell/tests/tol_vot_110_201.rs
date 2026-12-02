use db_core::{ObjectType, SchemaRegistry};

/// Dewey: `TOL.VOT.110.201.DSK`
///
/// Shell dock UI for this control is deferred (plugin toolbar). Engine behaviour stays covered.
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
}
