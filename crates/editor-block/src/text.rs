//! Character-level text helpers for the block document.

use std::ops::Range;

/// Compute a minimal splice transforming `old` into `new`.
///
/// Returns `(at, delete_len, insert)`.
pub fn minimal_splice<'a>(old: &str, new: &'a str) -> (usize, usize, &'a str) {
    let old_bytes = old.as_bytes();
    let new_bytes = new.as_bytes();
    let mut prefix = 0;
    let max_prefix = old_bytes.len().min(new_bytes.len());
    while prefix < max_prefix && old_bytes[prefix] == new_bytes[prefix] {
        prefix += 1;
    }
    // Walk back to a char boundary.
    while prefix > 0 && !old.is_char_boundary(prefix) {
        prefix -= 1;
    }
    while prefix > 0 && !new.is_char_boundary(prefix) {
        prefix -= 1;
    }

    let mut old_suffix = old_bytes.len();
    let mut new_suffix = new_bytes.len();
    while old_suffix > prefix
        && new_suffix > prefix
        && old_bytes[old_suffix - 1] == new_bytes[new_suffix - 1]
    {
        old_suffix -= 1;
        new_suffix -= 1;
    }
    while old_suffix < old_bytes.len() && !old.is_char_boundary(old_suffix) {
        old_suffix += 1;
        new_suffix = (new_suffix + 1).min(new_bytes.len());
    }
    while new_suffix < new_bytes.len() && !new.is_char_boundary(new_suffix) {
        new_suffix += 1;
        old_suffix = (old_suffix + 1).min(old_bytes.len());
    }

    let delete = old_suffix.saturating_sub(prefix);
    let insert = &new[prefix..new_suffix];
    (prefix, delete, insert)
}

pub fn word_count_of(text: &str) -> usize {
    text.split_whitespace().filter(|w| !w.is_empty()).count()
}

pub fn find_in_text(haystack: &str, needle: &str) -> Vec<Range<usize>> {
    if needle.is_empty() {
        return Vec::new();
    }
    let mut hits = Vec::new();
    let mut start = 0;
    while let Some(offset) = haystack[start..].find(needle) {
        let at = start + offset;
        hits.push(at..at + needle.len());
        start = at + needle.len().max(1);
        if start > haystack.len() {
            break;
        }
    }
    hits
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minimal_splice_common_affixes() {
        let (at, del, ins) = minimal_splice("hello world", "hello brave world");
        assert_eq!(at, 6);
        assert_eq!(del, 0);
        assert_eq!(ins, "brave ");
    }
}
