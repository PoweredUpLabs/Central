//! Unified Kanban item across GitHub, Central vault, and Grok Build.

use serde::{Deserialize, Serialize};

use crate::graphql::ProjectBoardItem;
use crate::pull_requests::LinkedPullRequest;
use crate::issue_body::{merge_dewey_field_and_body, parse_issue_body, CanonicalIssueBody, render_issue_body};

/// Primary **CNTRL** id for display; optional **CT-###** secondary when linked.
pub fn format_task_display_id(cntrl_id: Option<&str>, cursor_task_key: Option<&str>) -> String {
    match (cntrl_id, cursor_task_key) {
        (Some(c), Some(ct)) => format!("{c} · {ct}"),
        (Some(c), None) => c.to_string(),
        (None, Some(ct)) => ct.to_string(),
        (None, None) => String::new(),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UnifiedKanbanItem {
    pub cntrl_id: Option<String>,
    pub dewey_codes: Vec<String>,
    pub title_short: String,
    pub narrative: String,
    pub status: Option<String>,
    pub priority: Option<i64>,
    pub github_issue_number: Option<u32>,
    pub github_project_item_id: Option<String>,
    pub github_url: Option<String>,
    pub cursor_task_key: Option<String>,
    pub linked_pull_requests: Vec<LinkedPullRequest>,
    /// `CNTRL-… · CT-…` when both exist; otherwise CNTRL or CT alone.
    pub display_id: String,
    pub content_hash: String,
}

impl UnifiedKanbanItem {
    pub fn from_board_item(item: &ProjectBoardItem, parsed: &CanonicalIssueBody) -> Self {
        let dewey_codes = merge_dewey_field_and_body(&item.dewey_codes_field, parsed);
        let cntrl_id = parsed
            .cntrl_id
            .clone()
            .or_else(|| {
                item.title
                    .split_whitespace()
                    .next()
                    .and_then(|h| crate::work_item::CntrlId::parse(h).ok())
                    .map(|id| id.display())
            });
        let title_short = item
            .title
            .split_once(' ')
            .map(|(_, rest)| rest.to_string())
            .unwrap_or_else(|| item.title.clone());
        let content_hash = blake3::hash(
            format!(
                "{}|{}|{:?}|{:?}|{:?}",
                item.title, item.body, item.status, item.priority, item.linked_pull_requests
            )
            .as_bytes(),
        )
        .to_hex()
        .to_string();
        let cursor_task_key = parsed.cursor_task_key.clone();
        let display_id = format_task_display_id(cntrl_id.as_deref(), cursor_task_key.as_deref());
        Self {
            cntrl_id,
            dewey_codes,
            title_short,
            narrative: parsed.narrative.clone(),
            status: item.status.clone(),
            priority: item.priority,
            github_issue_number: item.issue_number,
            github_project_item_id: Some(item.project_item_id.clone()),
            github_url: item.url.clone(),
            cursor_task_key,
            linked_pull_requests: item.linked_pull_requests.clone(),
            display_id,
            content_hash,
        }
    }

    pub fn to_canonical_body(&self) -> CanonicalIssueBody {
        CanonicalIssueBody {
            dewey_codes: self.dewey_codes.clone(),
            cntrl_id: self.cntrl_id.clone(),
            narrative: self.narrative.clone(),
            cursor_task_key: self.cursor_task_key.clone(),
        }
    }

    pub fn render_github_body(&self) -> String {
        render_issue_body(&self.to_canonical_body())
    }

    pub fn dewey_codes_field_text(&self) -> String {
        self.dewey_codes.join("\n")
    }
}

pub fn parse_board_items(items: &[ProjectBoardItem]) -> Vec<UnifiedKanbanItem> {
    items
        .iter()
        .map(|item| {
            let parsed = parse_issue_body(&item.body);
            UnifiedKanbanItem::from_board_item(item, &parsed)
        })
        .collect()
}