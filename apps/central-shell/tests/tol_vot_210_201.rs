mod common;

use common::label;
use slint::platform::PointerEventButton;

/// Dewey: `TOL.VOT.210.201.DSK`
#[test]
fn tol_vot_210_201_mount_topic_voting_board() {
    let topics = tool_community_engine::sample_topics();
    let board = tool_community_engine::mount_roadmap(&topics);
    let stages: Vec<_> = board.iter().map(|(stage, _)| *stage).collect();
    assert_eq!(stages, ["RFC", "ActiveVote", "Ratified", "Archived"]);
    assert_eq!(board[0].1, ["Ship time tools"]);
    assert!(board[1].1.contains(&"Native shell"));
    assert!(board[1].1.contains(&"Wasm smoke"));
    assert_eq!(tool_community_engine::advance_stage("RFC"), "ActiveVote");
    assert_eq!(
        tool_community_engine::advance_stage("ActiveVote"),
        "Ratified"
    );

    common::with_shell(|window| async move {
        let control = label(&window, "TOL.VOT.210.201.DSK");
        assert_eq!(control.len(), 1);
        assert_eq!(
            control[0].accessible_value().as_deref(),
            Some("mounted:Ship time tools@RFC")
        );
        control[0].single_click(PointerEventButton::Left).await;
        let control = label(&window, "TOL.VOT.210.201.DSK");
        assert_eq!(
            control[0].accessible_value().as_deref(),
            Some("mounted:Ship time tools@ActiveVote")
        );
    });
}
