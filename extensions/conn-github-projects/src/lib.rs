//! GitHub Projects v2 connector (`PLG.GIT.610.201.DSK`).
//!
//! Two-way Kanban sync: GitHub Projects (SoT) ↔ Central vault Kanban ↔ Grok Build tracker
//! (via `grok_bridge` JSON reconcile — coordinator applies tracker updates).

pub mod dewey;
pub mod graphql;
pub mod grok_bridge;
pub mod issue_body;
pub mod pull_requests;
pub mod sync;
pub mod work_item;

pub use dewey::{is_dewey_v4_id, normalize_dewey_codes};
pub use graphql::{parse_project_response, GitHubGraphqlClient, ProjectBoardItem};
pub use grok_bridge::{
    from_github_status, from_grok_status_id, grok_task_matches_board, reconcile_board_with_grok,
    to_github_status, to_grok_status_id, to_legacy_grok_tracker_status_id, GrokTaskExport,
    KanbanStatus, SyncReconcileRow,
};
pub use issue_body::{
    parse_grok_link_token, parse_issue_body, render_issue_body, CanonicalIssueBody,
};
pub use pull_requests::{LinkedPullRequest, PullRequestLinkage};
pub use sync::{format_task_display_id, parse_board_items, UnifiedKanbanItem};
pub use work_item::{normalize_cntrl_token, CntrlId, CntrlKind};

/// Load fixture GraphQL `data` object from `central-github-kanban pull` or tests.
pub fn load_project_fixture(bytes: &[u8]) -> Result<Vec<ProjectBoardItem>, serde_json::Error> {
    let data: serde_json::Value = serde_json::from_slice(bytes)?;
    let (_, _, items) = parse_project_response(&data).unwrap_or_default();
    Ok(items)
}
