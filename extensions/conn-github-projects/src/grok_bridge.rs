//! Grok Build (Cursor Project) tracker ↔ GitHub board bridge types.

use serde::{Deserialize, Serialize};

use crate::graphql::ProjectBoardItem;
use crate::issue_body::parse_issue_body;
use crate::sync::{format_task_display_id, UnifiedKanbanItem};

/// Canonical SoT status (GitHub Projects / Anytype / Grok slug).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum KanbanStatus {
    Backlog,
    Design,
    ToDo,
    Blocked,
    NeedsAttention,
    Doing,
    Review,
    Done,
    /// Terminal state: dropped or obsolete; distinct from [`Done`].
    Canceled,
}

const STATUS_TABLE: &[(&str, KanbanStatus, &str)] = &[
    ("backlog", KanbanStatus::Backlog, "Backlog"),
    ("design", KanbanStatus::Design, "Design"),
    ("to-do", KanbanStatus::ToDo, "To Do"),
    ("blocked", KanbanStatus::Blocked, "Blocked"),
    (
        "needs-attention",
        KanbanStatus::NeedsAttention,
        "Needs Attention",
    ),
    ("doing", KanbanStatus::Doing, "Doing"),
    ("review", KanbanStatus::Review, "Review"),
    ("done", KanbanStatus::Done, "Done"),
    ("canceled", KanbanStatus::Canceled, "Canceled"),
];

fn normalize_label(s: &str) -> String {
    s.trim()
        .to_ascii_lowercase()
        .replace(' ', "-")
        .replace('_', "-")
}

/// Map GitHub Status column label → canonical status (legacy aliases included).
pub fn from_github_status(label: &str) -> KanbanStatus {
    let n = normalize_label(label);
    if let Some((_, status, _)) = STATUS_TABLE
        .iter()
        .find(|(slug, _, gh)| n == *slug || normalize_label(gh) == n)
    {
        return *status;
    }
    match n.as_str() {
        "todo" | "to-do" | "queued" => KanbanStatus::ToDo,
        "in-progress" | "inprogress" | "doing" => KanbanStatus::Doing,
        "in-review" | "for-review" | "forreview" => KanbanStatus::Review,
        "needs-attention" | "needsattention" | "attention" => KanbanStatus::NeedsAttention,
        "canceled" | "cancelled" => KanbanStatus::Canceled,
        "closed" => KanbanStatus::Done,
        "designing" => KanbanStatus::Design,
        _ if n.contains("block") => KanbanStatus::Blocked,
        _ if n.contains("design") => KanbanStatus::Design,
        _ if n.contains("review") => KanbanStatus::Review,
        _ if n.contains("cancel") => KanbanStatus::Canceled,
        _ if n.contains("done") => KanbanStatus::Done,
        _ if n.contains("doing") || n.contains("progress") => KanbanStatus::Doing,
        _ => KanbanStatus::Backlog,
    }
}

pub fn to_github_status(status: KanbanStatus) -> &'static str {
    STATUS_TABLE
        .iter()
        .find(|(_, s, _)| *s == status)
        .map(|(_, _, gh)| *gh)
        .unwrap_or("Backlog")
}

pub fn to_grok_status_id(status: KanbanStatus) -> &'static str {
    STATUS_TABLE
        .iter()
        .find(|(_, s, _)| *s == status)
        .map(|(slug, _, _)| *slug)
        .unwrap_or("backlog")
}

/// Cursor Project tracker lanes until eight slugs ship in Grok UI (`ListTrackedTasks` ids).
pub fn to_legacy_grok_tracker_status_id(status: KanbanStatus) -> &'static str {
    match status {
        KanbanStatus::Backlog | KanbanStatus::Design | KanbanStatus::ToDo => "queued",
        KanbanStatus::Blocked | KanbanStatus::NeedsAttention | KanbanStatus::Review => "for-review",
        KanbanStatus::Doing => "in-progress",
        KanbanStatus::Done => "done",
        KanbanStatus::Canceled => "canceled",
    }
}

pub fn from_grok_status_id(id: &str) -> KanbanStatus {
    let n = normalize_label(id);
    if let Some((_, status, _)) = STATUS_TABLE.iter().find(|(slug, _, _)| *slug == n) {
        return *status;
    }
    match n.as_str() {
        "queued" | "unstarted" => KanbanStatus::Backlog,
        "in-progress" => KanbanStatus::Doing,
        "for-review" => KanbanStatus::Review,
        "canceled" | "cancelled" => KanbanStatus::Canceled,
        _ => KanbanStatus::Backlog,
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
    /// Populated from `cntrl_id` + `key` (`CNTRL-… · CT-…`).
    #[serde(default)]
    pub display_id: String,
}

impl GrokTaskExport {
    pub fn refresh_display_id(&mut self) {
        self.display_id = format_task_display_id(self.cntrl_id.as_deref(), Some(self.key.as_str()));
    }
}

/// Reconciliation row: what the bridge would change on each side (GitHub SoT for status).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SyncReconcileRow {
    pub cntrl_id: Option<String>,
    pub display_id: String,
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

fn link_ids_equal(a: &str, b: &str) -> bool {
    a.trim().eq_ignore_ascii_case(b.trim())
}

/// Match Grok export row to a board item by `key`, `cntrl_id`, footer link, or issue number.
pub fn grok_task_matches_board(t: &GrokTaskExport, unified: &UnifiedKanbanItem) -> bool {
    if let Some(n) = unified.github_issue_number {
        if t.github_issue_number == Some(n) {
            return true;
        }
    }
    if let Some(k) = &unified.cursor_task_key {
        if link_ids_equal(&t.key, k) {
            return true;
        }
    }
    if let Some(c) = &unified.cntrl_id {
        if link_ids_equal(&t.key, c) {
            return true;
        }
        if t.cntrl_id
            .as_deref()
            .is_some_and(|tc| link_ids_equal(tc, c))
        {
            return true;
        }
    }
    false
}

fn board_expects_grok_task(unified: &UnifiedKanbanItem) -> bool {
    unified.cursor_task_key.is_some() || unified.cntrl_id.is_some()
}

pub fn reconcile_board_with_grok(
    board: &[ProjectBoardItem],
    grok_tasks: &[GrokTaskExport],
) -> Vec<SyncReconcileRow> {
    let mut rows = Vec::new();
    for item in board.iter().filter(|i| !i.is_pull_request) {
        let parsed = parse_issue_body(&item.body);
        let unified = UnifiedKanbanItem::from_board_item(item, &parsed);
        let grok = grok_tasks
            .iter()
            .find(|t| grok_task_matches_board(t, &unified));
        let canonical = unified
            .status
            .as_deref()
            .map(from_github_status)
            .unwrap_or(KanbanStatus::Backlog);
        let mut notes = String::new();
        let proposed_grok = to_legacy_grok_tracker_status_id(canonical).to_string();
        let proposed_gh = Some(to_github_status(canonical).to_string());
        if let Some(g) = grok {
            let grok_canonical = from_grok_status_id(&g.status_id);
            if grok_canonical != canonical {
                notes.push_str("grok status behind GitHub SoT; ");
            }
        } else if board_expects_grok_task(&unified) {
            notes.push_str("no matching Grok task; ");
        }
        rows.push(SyncReconcileRow {
            cntrl_id: unified.cntrl_id.clone(),
            display_id: unified.display_id.clone(),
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
    let key = unified
        .cursor_task_key
        .clone()
        .or_else(|| unified.cntrl_id.clone())?;
    let canonical = unified
        .status
        .as_deref()
        .map(from_github_status)
        .unwrap_or(KanbanStatus::Backlog);
    let key_for_display = key.clone();
    let mut export = GrokTaskExport {
        key,
        title: item.title.clone(),
        status_id: to_legacy_grok_tracker_status_id(canonical).to_string(),
        cntrl_id: unified.cntrl_id,
        github_issue_number: unified.github_issue_number,
        display_id: String::new(),
    };
    export.display_id =
        format_task_display_id(export.cntrl_id.as_deref(), Some(key_for_display.as_str()));
    Some(export)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sot_labels_round_trip() {
        for (_, status, gh) in STATUS_TABLE {
            assert_eq!(from_github_status(gh), *status);
            assert_eq!(to_github_status(*status), *gh);
            assert_eq!(from_grok_status_id(to_grok_status_id(*status)), *status);
        }
    }

    #[test]
    fn legacy_grok_ids_map() {
        assert_eq!(from_grok_status_id("for-review"), KanbanStatus::Review);
        assert_eq!(from_grok_status_id("in-progress"), KanbanStatus::Doing);
        assert_eq!(from_grok_status_id("queued"), KanbanStatus::Backlog);
    }

    #[test]
    fn legacy_tracker_apply_table() {
        assert_eq!(
            to_legacy_grok_tracker_status_id(KanbanStatus::Backlog),
            "queued"
        );
        assert_eq!(
            to_legacy_grok_tracker_status_id(KanbanStatus::Design),
            "queued"
        );
        assert_eq!(
            to_legacy_grok_tracker_status_id(KanbanStatus::ToDo),
            "queued"
        );
        assert_eq!(
            to_legacy_grok_tracker_status_id(KanbanStatus::Blocked),
            "for-review"
        );
        assert_eq!(
            to_legacy_grok_tracker_status_id(KanbanStatus::NeedsAttention),
            "for-review"
        );
        assert_eq!(
            to_legacy_grok_tracker_status_id(KanbanStatus::Doing),
            "in-progress"
        );
        assert_eq!(
            to_legacy_grok_tracker_status_id(KanbanStatus::Review),
            "for-review"
        );
        assert_eq!(to_legacy_grok_tracker_status_id(KanbanStatus::Done), "done");
        assert_eq!(
            to_legacy_grok_tracker_status_id(KanbanStatus::Canceled),
            "canceled"
        );
    }

    #[test]
    fn grok_matches_by_cntrl_id_without_footer() {
        let unified = UnifiedKanbanItem {
            cntrl_id: Some("CNTRL-T-001".into()),
            dewey_codes: vec![],
            title_short: "Unblock billing".into(),
            narrative: String::new(),
            status: Some("Canceled".into()),
            priority: None,
            github_issue_number: Some(113),
            github_project_item_id: None,
            github_url: None,
            cursor_task_key: None,
            linked_pull_requests: vec![],
            display_id: "CNTRL-T-001".into(),
            content_hash: String::new(),
        };
        let grok = GrokTaskExport {
            key: "CNTRL-T-001".into(),
            title: "Unblock billing".into(),
            status_id: "canceled".into(),
            cntrl_id: Some("CNTRL-T-001".into()),
            github_issue_number: None,
            display_id: "CNTRL-T-001 · CNTRL-T-001".into(),
        };
        assert!(grok_task_matches_board(&grok, &unified));
    }

    #[test]
    fn canceled_distinct_from_done_and_backlog() {
        assert_eq!(from_github_status("Canceled"), KanbanStatus::Canceled);
        assert_eq!(from_github_status("Cancelled"), KanbanStatus::Canceled);
        assert_eq!(from_github_status("canceled"), KanbanStatus::Canceled);
        assert_eq!(to_github_status(KanbanStatus::Canceled), "Canceled");
        assert_eq!(to_grok_status_id(KanbanStatus::Canceled), "canceled");
        assert_eq!(from_grok_status_id("canceled"), KanbanStatus::Canceled);
        assert_ne!(KanbanStatus::Canceled, KanbanStatus::Done);
        assert_ne!(KanbanStatus::Canceled, KanbanStatus::Backlog);
    }
}
