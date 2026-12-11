//! Dewey v4 parsing for work items (`LLL.MMM.SSS.FFF.PPP`).

use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum DeweyParseError {
    #[error("invalid Dewey segment count")]
    SegmentCount,
    #[error("invalid Dewey grammar: {0}")]
    Grammar(String),
}

/// Returns true for locked v4 ids (no incident suffix in Kanban sync).
pub fn is_dewey_v4_id(s: &str) -> bool {
    let s = s.trim();
    let parts: Vec<&str> = s.split('.').collect();
    if parts.len() != 5 {
        return false;
    }
    for (idx, part) in parts.iter().enumerate() {
        let ok = match idx {
            0 | 1 => part.len() == 3 && part.chars().all(|c| c.is_ascii_uppercase()),
            2 | 3 => part.len() == 3 && part.chars().all(|c| c.is_ascii_digit()),
            4 => part.len() == 3 && part.chars().all(|c| c.is_ascii_uppercase()),
            _ => false,
        };
        if !ok {
            return false;
        }
    }
    true
}

pub fn parse_dewey_line(line: &str) -> Result<String, DeweyParseError> {
    let line = line.trim();
    if line.is_empty() || line.starts_with('#') {
        return Err(DeweyParseError::Grammar("empty".into()));
    }
    let code = line
        .strip_suffix("(proposed)")
        .map(str::trim)
        .unwrap_or(line)
        .trim();
    if !is_dewey_v4_id(code) {
        return Err(DeweyParseError::Grammar(code.to_string()));
    }
    Ok(code.to_string())
}

/// Normalize and dedupe while preserving order.
pub fn normalize_dewey_codes(lines: impl IntoIterator<Item = impl AsRef<str>>) -> Vec<String> {
    let mut out = Vec::new();
    for line in lines {
        let line = line.as_ref().trim();
        if line.is_empty() {
            continue;
        }
        if let Ok(code) = parse_dewey_line(line) {
            if !out.iter().any(|c| c == &code) {
                out.push(code);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_v4() {
        assert!(is_dewey_v4_id("ENG.VLT.220.101.COR"));
        assert!(is_dewey_v4_id("CVS.QRY.220.201.DSK"));
    }

    #[test]
    fn proposed_suffix() {
        let codes = normalize_dewey_codes(["ENG.VLT.220.101.COR (proposed)"]);
        assert_eq!(codes, vec!["ENG.VLT.220.101.COR"]);
    }
}
