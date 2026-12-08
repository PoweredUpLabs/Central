//! Grok Build (Cursor Project) tracker ↔ GitHub board bridge types.

use serde::{Deserialize, Serialize};

use crate::issue_body::parse_issue_body;
use crate::graphql::ProjectBoardItem;
use crate::sync::UnifiedKanbanItem;

/// Status vocabulary shared across GitHub Projects, Grok Build tracker, and Central Kanban.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum KanbanLane {
    Queued,
    InProgress,
    ForReview,
    Done,
    Canceled,
}

impl KanbanLane {
    pub fn from_github_status(status: &str) -> Self {
        let s = status.trim().to_ascii_lowercase();
        if s.contains("progress") || s.contains("doing") {
            Self::InProgress
        } else if s.contains("review") || s.contains("blocked") {
            Self::ForReview
        } else if s.contains("done") || s.contains("closed") {
            Self::Done
        } else if s.contains("cancel") {
            Self::Canceled
        } else {
            Self::Queued
        }
    }

    pub fn to_github_status(&self) -> &'static str {
        match self {
            Self::Queued => "Todo",
            Self::InProgress => "In Progress",
            Self::ForReview => "In Review",
            Self::Done => "Done",
            Self::Canceled => "Canceled",
        }
    }

    pub fn from_grok_status_id(id: &str) -> Self {
        match id {
            "in-progress" => Self::InProgress,
            "for-review" => Self::ForReview,
            "done" => Self::Done,
            "canceled" => Self::Canceled,
            _ => Self::Queued,
        }
    }

    pub fn to_grok_status_id(&self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::InProgress => "in-progress",
            Self::ForReview => "for-review",
            Self::Done => "done",
            Self::Canceled => "canceled",
        }
    }
}

/// Exported from Grok Build (coordinator writes JSON for `sync reconcile`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GrokTaskExport {
    pub key: String,
    pub title: String,
    pub status_id: String,
    pub cntrl_id: Option<String>,
    pub github_issue_number: Option<u32>,
}

/// Reconciliation row: what the bridge would change on each side (GitHub SoT for status).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SyncReconcileRow {
    pub cntrl_id: Option<String>,
    pub cursor_task_key: Option<String>,
    pub github_issue_number: Option<u32>,
    pub github_status: Option<String>,
    pub grok_status_id: Option<String>,
    pub proposed_grok_status_id: Option<String>,
    pub proposed_github_status: Option<String>,
    pub dewey_codes: Vec<String>,
    pub linked_pull_requests: Vec<crate::pull_requests::LinkedPullRequest>,
    pub notes: String,
}

pub fn reconcile_board_with_grok(
    board: &[ProjectBoardItem],
    grok_tasks: &[GrokTaskExport],
) -> Vec<SyncReconcileRow> {
    let mut rows = Vec::new();
    for item in board.iter().filter(|i| !i.is_pull_request) {
        let parsed = parse_issue_body(&item.body);
        let unified = UnifiedKanbanItem::from_board_item(item, &parsed);
        let grok = grok_tasks.iter().find(|t| {
            if let Some(ct) = &unified.cursor_task_key {
                return &t.key == ct;
            }
            if let Some(n) = unified.github_issue_number {
                return t.github_issue_number == Some(n);
            }
            false
        });
        let github_lane = unified
            .status
            .as_deref()
            .map(KanbanLane::from_github_status)
            .unwrap_or(KanbanLane::Queued);
        let mut notes = String::new();
        let proposed_grok = github_lane.to_grok_status_id().to_string();
        let proposed_gh = grok
            .map(|g| KanbanLane::from_grok_status_id(&g.status_id).to_github_status().to_string());
        if let Some(g) = grok {
            if g.status_id != proposed_grok {
                notes.push_str("grok status behind GitHub SoT; ");
            }
        } else if unified.cursor_task_key.is_some() {
            notes.push_str("no matching Grok task; ");
        }
        rows.push(SyncReconcileRow {
            cntrl_id: unified.cntrl_id.clone(),
            cursor_task_key: unified.cursor_task_key.clone(),
            github_issue_number: unified.github_issue_number,
            github_status: unified.status.clone(),
            grok_status_id: grok.map(|g| g.status_id.clone()),
            proposed_grok_status_id: Some(proposed_grok),
            proposed_github_status: proposed_gh,
            dewey_codes: unified.dewey_codes.clone(),
            linked_pull_requests: unified.linked_pull_requests.clone(),
            notes,
        });
    }
    rows
}

pub fn board_item_to_grok_export(item: &ProjectBoardItem) -> Option<GrokTaskExport> {
    let parsed = parse_issue_body(&item.body);
    let unified = UnifiedKanbanItem::from_board_item(item, &parsed);
    let key = unified.cursor_task_key?;
    Some(GrokTaskExport {
        key,
        title: item.title.clone(),
        status_id: unified
            .status
            .as_deref()
            .map(KanbanLane::from_github_status)
            .unwrap_or(KanbanLane::Queued)
            .to_grok_status_id()
            .to_string(),
        cntrl_id: unified.cntrl_id,
        github_issue_number: unified.github_issue_number,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lane_mapping() {
        assert_eq!(
            KanbanLane::from_github_status("In Progress"),
            KanbanLane::InProgress
        );
        assert_eq!(
            KanbanLane::from_grok_status_id("for-review"),
            KanbanLane::ForReview
        );
    }
}