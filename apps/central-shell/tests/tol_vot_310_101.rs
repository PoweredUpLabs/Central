/// Dewey: `TOL.VOT.310.101.DSK`
///
/// Shell dock poll card is deferred (plugin toolbar). Engine behaviour stays covered.
#[test]
fn tol_vot_310_101_top_active_polls() {
    let topics = tool_community_engine::sample_topics();
    let top = tool_community_engine::top_active_polls(&topics, 1);
    assert_eq!(top.len(), 1);
    assert_eq!(top[0].title, "Native shell");
    assert_eq!(tool_community_engine::net_votes(&top[0]), 10);
    let mut doc = tool_community_engine::create_voting_topic(
        &top[0].id,
        "space-personal-vault",
        &top[0].title,
        top[0].upvotes,
        top[0].downvotes,
        &top[0].stage,
    );
    assert_eq!(tool_community_engine::record_topic_vote(&mut doc, true), 11);
}
