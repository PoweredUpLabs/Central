//! Canonical GitHub issue body (`## Dewey` first, then `## Work item`).

use crate::dewey::normalize_dewey_codes;
use crate::work_item::{normalize_cntrl_token, CntrlId};

pub const SECTION_DEWEY: &str = "## Dewey";
pub const SECTION_WORK_ITEM: &str = "## Work item";
pub const FOOTER_CURSOR_TASK: &str = "central-cursor-task:";

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CanonicalIssueBody {
    pub dewey_codes: Vec<String>,
    pub cntrl_id: Option<String>,
    pub narrative: String,
    pub cursor_task_key: Option<String>,
}

pub fn parse_issue_body(body: &str) -> CanonicalIssueBody {
    let mut dewey_codes = Vec::new();
    let mut cntrl_id = None;
    let mut cursor_task_key = None;
    let mut narrative_lines = Vec::new();

    let mut section: Option<&str> = None;
    for line in body.lines() {
        let trimmed = line.trim();
        if trimmed == SECTION_DEWEY {
            section = Some("dewey");
            continue;
        }
        if trimmed == SECTION_WORK_ITEM {
            section = Some("work");
            continue;
        }
        if trimmed.starts_with("## ") {
            section = Some("narrative");
        }
        if let Some(stripped) = trimmed.strip_prefix(FOOTER_CURSOR_TASK) {
            if let Some(key) = parse_grok_link_token(stripped.trim()) {
                cursor_task_key = Some(key);
            }
            continue;
        }
        if trimmed.starts_with("Tracker:") || trimmed.starts_with("Tracker-CT:") {
            if let Some(val) = trimmed.split(':').nth(1) {
                if let Some(key) = parse_grok_link_token(val.trim()) {
                    cursor_task_key = Some(key);
                }
            }
            continue;
        }

        match section {
            Some("dewey") => {
                if trimmed.is_empty() {
                    section = None;
                } else if !trimmed.starts_with('#') {
                    dewey_codes.push(trimmed.to_string());
                }
            }
            Some("work") => {
                if trimmed.is_empty() {
                    section = Some("narrative");
                } else if cntrl_id.is_none() {
                    let token = trimmed.split_whitespace().next().unwrap_or(trimmed);
                    cntrl_id = normalize_cntrl_token(token).or_else(|| Some(token.to_string()));
                }
            }
            _ => narrative_lines.push(line),
        }
    }

    CanonicalIssueBody {
        dewey_codes: normalize_dewey_codes(dewey_codes),
        cntrl_id: cntrl_id.and_then(|id| normalize_cntrl_token(&id).or(Some(id))),
        narrative: narrative_lines.join("\n").trim().to_string(),
        cursor_task_key,
    }
}

pub fn render_issue_body(doc: &CanonicalIssueBody) -> String {
    let mut out = String::new();
    out.push_str(SECTION_DEWEY);
    out.push('\n');
    if doc.dewey_codes.is_empty() {
        out.push_str("<!-- add at least one Dewey code before moving on the board -->\n");
    } else {
        for code in &doc.dewey_codes {
            out.push_str(code);
            out.push('\n');
        }
    }
    out.push('\n');
    out.push_str(SECTION_WORK_ITEM);
    out.push('\n');
    if let Some(id) = &doc.cntrl_id {
        out.push_str(id);
        out.push('\n');
    }
    out.push('\n');
    if !doc.narrative.is_empty() {
        out.push_str(&doc.narrative);
        if !doc.narrative.ends_with('\n') {
            out.push('\n');
        }
        out.push('\n');
    }
    if let Some(ct) = &doc.cursor_task_key {
        out.push_str(FOOTER_CURSOR_TASK);
        out.push(' ');
        out.push_str(ct);
        out.push('\n');
    }
    out
}

/// Merge GitHub Projects multiline `Dewey Codes` field with body block; field wins order-wise as SoT tail merge.
pub fn merge_dewey_field_and_body(field_text: &str, parsed: &CanonicalIssueBody) -> Vec<String> {
    let from_field: Vec<&str> = field_text.lines().collect();
    let from_body = parsed.dewey_codes.iter().map(String::as_str);
    normalize_dewey_codes(from_field.into_iter().chain(from_body))
}

/// Grok↔GitHub link id: canonical `CNTRL-{F,B,T}-###`; legacy `CT-###` still parsed.
pub fn parse_grok_link_token(raw: &str) -> Option<String> {
    let token = raw.split_whitespace().next().unwrap_or(raw).trim();
    if token.is_empty() {
        return None;
    }
    if let Ok(id) = CntrlId::parse(token) {
        return Some(id.display());
    }
    let upper = token.to_ascii_uppercase();
    if let Some(rest) = upper.strip_prefix("CT-") {
        if !rest.is_empty() {
            return Some(format!("CT-{rest}"));
        }
    }
    None
}

pub fn infer_cntrl_from_title(title: &str) -> Option<String> {
    let head = title.split_whitespace().next()?;
    CntrlId::parse(head).ok().map(|id| id.display())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let doc = CanonicalIssueBody {
            dewey_codes: vec!["ENG.VLT.310.232.COR".into(), "SHL.CHN.010.001.DSK".into()],
            cntrl_id: Some("CNTRL-F-008".into()),
            narrative: "Create notes and wire type library.".into(),
            cursor_task_key: Some("CT-114".into()),
        };
        let body = render_issue_body(&doc);
        let parsed = parse_issue_body(&body);
        assert_eq!(parsed.dewey_codes, doc.dewey_codes);
        assert_eq!(parsed.cntrl_id.as_deref(), Some("CNTRL-F-008"));
        assert_eq!(parsed.cursor_task_key.as_deref(), Some("CT-114"));
    }

    #[test]
    fn footer_prefers_cntrl_id() {
        let body = "## Dewey\nENG.OPS.020.202.BLD\n\n## Work item\nCNTRL-T-001\n\nNotes.\n\ncentral-cursor-task: CNTRL-T-001\n";
        let parsed = parse_issue_body(body);
        assert_eq!(parsed.cntrl_id.as_deref(), Some("CNTRL-T-001"));
        assert_eq!(parsed.cursor_task_key.as_deref(), Some("CNTRL-T-001"));
    }
}
