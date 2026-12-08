//! Dewey: `PLG.GIT.610.201.DSK` — GitHub Projects Kanban bridge (parse, unify, Grok reconcile).

use conn_github_projects::{
    load_project_fixture, parse_board_items, reconcile_board_with_grok, GrokTaskExport,
    KanbanLane,
};

#[test]
fn plg_git_610_201_fixture_unifies_dewey_and_cntrl() {
    let bytes = include_bytes!("fixtures/project_v2_sample.json");
    let board = load_project_fixture(bytes).expect("fixture");
    assert_eq!(board.len(), 1);
    let unified = parse_board_items(&board);
    let item = &unified[0];
    assert_eq!(item.cntrl_id.as_deref(), Some("CNTRL-F-008"));
    assert_eq!(item.dewey_codes.len(), 2);
    assert_eq!(item.cursor_task_key.as_deref(), Some("CT-114"));
    assert_eq!(item.github_issue_number, Some(129));
    assert_eq!(
        item.status.as_deref(),
        Some("In Progress")
    );
}

#[test]
fn plg_git_610_201_grok_reconcile_github_sot() {
    let bytes = include_bytes!("fixtures/project_v2_sample.json");
    let board = load_project_fixture(bytes).expect("fixture");
    let grok = vec![GrokTaskExport {
        key: "CT-114".into(),
        title: "Kanban sync".into(),
        status_id: "queued".into(),
        cntrl_id: Some("CNTRL-F-008".into()),
        github_issue_number: Some(129),
    }];
    let rows = reconcile_board_with_grok(&board, &grok);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].proposed_grok_status_id.as_deref(), Some("in-progress"));
    assert_eq!(
        KanbanLane::from_grok_status_id("queued"),
        KanbanLane::Queued
    );
}