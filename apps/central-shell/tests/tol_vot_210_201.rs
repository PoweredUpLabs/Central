/// Dewey: `TOL.VOT.210.201.DSK`
///
/// Shell dock voting board is deferred (plugin toolbar). Engine behaviour stays covered.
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
}
