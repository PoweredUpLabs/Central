//! Pull requests linked to issues or present on the Projects board.

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PullRequestLinkage {
    /// PR text contains "Fixes #N" / development branch link.
    ClosesIssue,
    /// Timeline cross-reference or connect event.
    CrossReferenced,
    /// PR is its own row on the same Projects board.
    OnProjectBoard,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LinkedPullRequest {
    pub number: u32,
    pub title: String,
    pub url: String,
    pub state: String,
    pub is_draft: bool,
    pub linkage: PullRequestLinkage,
}

impl LinkedPullRequest {
    pub fn from_pull_request_value(pr: &Value, linkage: PullRequestLinkage) -> Option<Self> {
        let number = pr.get("number")?.as_u64()? as u32;
        Some(Self {
            number,
            title: pr
                .get("title")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
            url: pr
                .get("url")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
            state: pr
                .get("state")
                .and_then(|v| v.as_str())
                .unwrap_or("UNKNOWN")
                .to_string(),
            is_draft: pr.get("isDraft").and_then(|v| v.as_bool()).unwrap_or(false),
            linkage,
        })
    }
}

pub fn parse_issue_linked_pull_requests(issue_content: &Value) -> Vec<LinkedPullRequest> {
    let mut out = Vec::new();
    let mut seen = std::collections::BTreeSet::new();

    let mut push_pr = |pr: &Value, linkage: PullRequestLinkage| {
        if let Some(linked) = LinkedPullRequest::from_pull_request_value(pr, linkage) {
            if seen.insert(linked.number) {
                out.push(linked);
            }
        }
    };

    if let Some(nodes) = issue_content
        .pointer("/closedByPullRequestsReferences/nodes")
        .and_then(|v| v.as_array())
    {
        for node in nodes {
            push_pr(node, PullRequestLinkage::ClosesIssue);
        }
    }

    if let Some(nodes) = issue_content
        .pointer("/timelineItems/nodes")
        .and_then(|v| v.as_array())
    {
        for node in nodes {
            if let Some(source) = node.get("source") {
                if source.get("number").is_some() {
                    push_pr(source, PullRequestLinkage::CrossReferenced);
                }
            }
            if let Some(subject) = node.pointer("/subject") {
                if subject.get("number").is_some() {
                    push_pr(subject, PullRequestLinkage::CrossReferenced);
                }
            }
        }
    }

    out.sort_by_key(|pr| pr.number);
    out
}

/// Board-level PR row → issues it closes (for attaching to issue items).
pub fn parse_pull_request_closing_issues(pr_content: &Value) -> Vec<u32> {
    let mut issues = Vec::new();
    if let Some(nodes) = pr_content
        .pointer("/closingIssuesReferences/nodes")
        .and_then(|v| v.as_array())
    {
        for node in nodes {
            if let Some(n) = node.get("number").and_then(|v| v.as_u64()) {
                issues.push(n as u32);
            }
        }
    }
    issues.sort_unstable();
    issues.dedup();
    issues
}

/// Merge standalone PR board items into sibling issues on the same board.
pub fn attach_on_board_pull_requests(items: &mut [crate::graphql::ProjectBoardItem]) {
    let pr_rows: Vec<(u32, LinkedPullRequest, Vec<u32>)> = items
        .iter()
        .filter(|i| i.is_pull_request)
        .filter_map(|i| {
            let pr_num = i.pull_request_number?;
            let linked = LinkedPullRequest {
                number: pr_num,
                title: i.title.clone(),
                url: i.url.clone().unwrap_or_default(),
                state: i.state.clone().unwrap_or_else(|| "OPEN".into()),
                is_draft: i.pull_request_is_draft,
                linkage: PullRequestLinkage::OnProjectBoard,
            };
            let closes = i.pull_request_closes_issues.clone();
            Some((pr_num, linked, closes))
        })
        .collect();

    for item in items.iter_mut() {
        if item.is_pull_request {
            continue;
        }
        let Some(issue_num) = item.issue_number else {
            continue;
        };
        for (pr_num, linked, closes) in &pr_rows {
            if !closes.contains(&issue_num) {
                continue;
            }
            if !item
                .linked_pull_requests
                .iter()
                .any(|p| p.number == *pr_num)
            {
                item.linked_pull_requests.push(linked.clone());
            }
        }
    }

    for item in items.iter_mut() {
        item.linked_pull_requests.sort_by_key(|p| p.number);
        item.linked_pull_requests
            .dedup_by(|a, b| a.number == b.number);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_closing_and_timeline_prs() {
        let issue = json!({
            "number": 114,
            "closedByPullRequestsReferences": {
                "nodes": [{ "number": 148, "title": "Sync", "url": "https://github.com/o/r/pull/148", "state": "OPEN", "isDraft": false }]
            },
            "timelineItems": {
                "nodes": [{
                    "source": { "number": 147, "title": "Docs", "url": "https://github.com/o/r/pull/147", "state": "MERGED", "isDraft": false }
                }]
            }
        });
        let prs = parse_issue_linked_pull_requests(&issue);
        assert_eq!(prs.len(), 2);
        assert_eq!(prs[0].number, 147);
        assert_eq!(prs[1].linkage, PullRequestLinkage::ClosesIssue);
        assert_eq!(prs[1].number, 148);
    }
}
