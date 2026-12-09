//! Dewey: `PLG.GIT.610.201.DSK` — GitHub Projects Kanban bridge (parse, unify, Grok reconcile).

use conn_github_projects::{
    from_grok_status_id, load_project_fixture, parse_board_items, reconcile_board_with_grok,
    GrokTaskExport, KanbanStatus,
};

#[test]
fn plg_git_610_201_fixture_unifies_dewey_and_cntrl() {
    let bytes = include_bytes!("fixtures/project_v2_sample.json");
    let board = load_project_fixture(bytes).expect("fixture");
    assert_eq!(board.len(), 2, "issue + PR board rows");
    let unified = parse_board_items(&board);
    let item = unified
        .iter()
        .find(|i| i.github_issue_number == Some(129))
        .expect("issue 129");
    assert_eq!(item.cntrl_id.as_deref(), Some("CNTRL-F-008"));
    assert_eq!(item.display_id, "CNTRL-F-008 · CT-114");
    assert_eq!(item.dewey_codes.len(), 2);
    assert_eq!(item.cursor_task_key.as_deref(), Some("CT-114"));
    assert_eq!(item.github_issue_number, Some(129));
    assert_eq!(item.status.as_deref(), Some("Doing"));
    assert!(
        item.linked_pull_requests.iter().any(|p| p.number == 147),
        "timeline PR"
    );
    assert!(
        item.linked_pull_requests.iter().any(|p| p.number == 148),
        "closing + on-board PR"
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
        display_id: "CNTRL-F-008 · CT-114".into(),
    }];
    let issues_only: Vec<_> = board
        .iter()
        .filter(|i| !i.is_pull_request)
        .cloned()
        .collect();
    let rows = reconcile_board_with_grok(&issues_only, &grok);
    assert_eq!(rows.len(), 1);
    assert_eq!(
        rows[0].proposed_grok_status_id.as_deref(),
        Some("in-progress")
    );
    assert_eq!(from_grok_status_id("queued"), KanbanStatus::Backlog);
}
