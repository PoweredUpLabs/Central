mod common;

use common::label;
use slint::platform::PointerEventButton;

/// Dewey: `TOL.VOT.310.101.DSK`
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

    common::with_shell(|window| async move {
        let control = label(&window, "TOL.VOT.310.101.DSK");
        assert_eq!(control.len(), 1);
        assert_eq!(
            control[0].accessible_value().as_deref(),
            Some("Native shell:10")
        );
        control[0].single_click(PointerEventButton::Left).await;
        let control = label(&window, "TOL.VOT.310.101.DSK");
        assert_eq!(
            control[0].accessible_value().as_deref(),
            Some("Native shell:11")
        );
    });
}
