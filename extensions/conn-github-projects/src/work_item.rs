//! `CNTRL-{F,B,T}-###` work item identifiers.

use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CntrlId {
    pub kind: CntrlKind,
    pub number: u32,
    pub iteration: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CntrlKind {
    Feature,
    Bug,
    Task,
}

impl CntrlId {
    pub fn parse(s: &str) -> Result<Self, CntrlParseError> {
        let s = s.trim();
        let upper = s.to_ascii_uppercase();
        let rest = upper
            .strip_prefix("CNTRL-")
            .or_else(|| upper.strip_prefix("CEN-"))
            .ok_or(CntrlParseError::Prefix)?;
        let (kind, num_part) = match rest.chars().next() {
            Some('F') => (CntrlKind::Feature, &rest[1..]),
            Some('B') => (CntrlKind::Bug, &rest[1..]),
            Some('T') => (CntrlKind::Task, &rest[1..]),
            _ => return Err(CntrlParseError::Kind),
        };
        let num_part = num_part
            .strip_prefix('-')
            .ok_or(CntrlParseError::Kind)?;
        let (base, iter) = match num_part.split_once('.') {
            Some((b, i)) => (b, Some(i.parse().map_err(|_| CntrlParseError::Number)?)),
            None => (num_part, None),
        };
        let number: u32 = base.parse().map_err(|_| CntrlParseError::Number)?;
        Ok(Self {
            kind,
            number,
            iteration: iter,
        })
    }

    pub fn display(&self) -> String {
        let letter = match self.kind {
            CntrlKind::Feature => 'F',
            CntrlKind::Bug => 'B',
            CntrlKind::Task => 'T',
        };
        match self.iteration {
            Some(n) => format!("CNTRL-{}-{:03}.{n}", letter, self.number),
            None => format!("CNTRL-{}-{:03}", letter, self.number),
        }
    }
}

/// Parse a work-item token and return the canonical **`CNTRL-`** display form.
/// Accepts legacy **`CEN-`** prefixes from pre-migration issues; exports always use `CNTRL-`.
pub fn normalize_cntrl_token(s: &str) -> Option<String> {
    CntrlId::parse(s).ok().map(|id| id.display())
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum CntrlParseError {
    #[error("missing CNTRL- or CEN- prefix")]
    Prefix,
    #[error("invalid kind letter")]
    Kind,
    #[error("invalid number")]
    Number,
}

/// Parse title prefix `CNTRL-F-008 Create notes` → (id, remainder title).
pub fn parse_title(title: &str) -> Option<(CntrlId, String)> {
    let title = title.trim();
    let parts: Vec<&str> = title.splitn(2, ' ').collect();
    if parts.is_empty() {
        return None;
    }
    let id = CntrlId::parse(parts[0]).ok()?;
    let rest = parts.get(1).unwrap_or(&"").trim().to_string();
    Some((id, rest))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regression_suffix() {
        let id = CntrlId::parse("CNTRL-B-003.2").unwrap();
        assert_eq!(id.iteration, Some(2));
        assert_eq!(id.display(), "CNTRL-B-003.2");
    }

    #[test]
    fn title_parse() {
        let (id, rest) = parse_title("CNTRL-F-008 Create notes").unwrap();
        assert_eq!(id.number, 8);
        assert_eq!(rest, "Create notes");
    }

    #[test]
    fn legacy_cen_prefix_normalizes_to_cntrl_display() {
        assert_eq!(
            normalize_cntrl_token("CEN-T-002"),
            Some("CNTRL-T-002".to_string())
        );
        assert_eq!(
            normalize_cntrl_token("CNTRL-B-004"),
            Some("CNTRL-B-004".to_string())
        );
    }
}