//! CVS.BLK.440.101 — Ctrl+F find in the open object: counts the matches and steps between them.

use slint::{ComponentHandle, Model};

use crate::{CentralShell, CentralUiBridge};

/// Number of case-insensitive matches of `query` across the title and the block texts.
pub fn count_matches(query: &str, title: &str, blocks: &[String]) -> usize {
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return 0;
    }
    std::iter::once(title)
        .chain(blocks.iter().map(String::as_str))
        .map(|text| text.to_lowercase().matches(needle.as_str()).count())
        .sum()
}

/// Index of the block holding the 1-based `nth` match, or None when it is in the title.
pub fn block_of_match(query: &str, title: &str, blocks: &[String], nth: usize) -> Option<usize> {
    let needle = query.trim().to_lowercase();
    if needle.is_empty() || nth == 0 {
        return None;
    }
    let mut seen = title.to_lowercase().matches(needle.as_str()).count();
    if nth <= seen {
        return None;
    }
    for (i, text) in blocks.iter().enumerate() {
        seen += text.to_lowercase().matches(needle.as_str()).count();
        if nth <= seen {
            return Some(i);
        }
    }
    None
}

/// The 1-based match to show after stepping `delta`, wrapping round. 0 when nothing matches.
pub fn step_index(current: i32, count: i32, delta: i32) -> i32 {
    if count <= 0 {
        return 0;
    }
    if current < 1 {
        return if delta >= 0 { 1 } else { count };
    }
    (current - 1 + delta).rem_euclid(count) + 1
}

/// Shows the block of match `index` as highlighted (none when the match is in the title).
fn mark_active(win: &CentralShell, index: i32) {
    let bridge = win.global::<CentralUiBridge>();
    let ids: Vec<String> = bridge
        .get_active_object_blocks()
        .iter()
        .map(|b| b.id.to_string())
        .collect();
    let blocks: Vec<String> = bridge
        .get_active_object_blocks()
        .iter()
        .map(|b| b.text.to_string())
        .collect();
    let title = bridge.get_active_object().title.to_string();
    let id = block_of_match(
        &bridge.get_find_query(),
        &title,
        &blocks,
        index.max(0) as usize,
    )
    .and_then(|i| ids.get(i).cloned())
    .unwrap_or_default();
    bridge.set_find_active_block_id(id.into());
}

fn recount(win: &CentralShell) {
    let bridge = win.global::<CentralUiBridge>();
    let blocks: Vec<String> = bridge
        .get_active_object_blocks()
        .iter()
        .map(|b| b.text.to_string())
        .collect();
    let title = bridge.get_active_object().title.to_string();
    let count = count_matches(&bridge.get_find_query(), &title, &blocks) as i32;
    bridge.set_find_count(count);
    let first = if count > 0 { 1 } else { 0 };
    bridge.set_find_index(first);
    mark_active(win, first);
}

/// Wires the find bar's callbacks. Called once when the top bar is installed.
pub fn install_find(window: &CentralShell) {
    let weak = window.as_weak();
    window
        .global::<CentralUiBridge>()
        .on_find_edited(move |query| {
            let Some(win) = weak.upgrade() else {
                return;
            };
            win.global::<CentralUiBridge>().set_find_query(query);
            recount(&win);
        });
    let weak = window.as_weak();
    window
        .global::<CentralUiBridge>()
        .on_find_step(move |delta| {
            let Some(win) = weak.upgrade() else {
                return;
            };
            let bridge = win.global::<CentralUiBridge>();
            let next = step_index(bridge.get_find_index(), bridge.get_find_count(), delta);
            bridge.set_find_index(next);
            mark_active(&win, next);
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_matches_in_title_and_blocks_ignoring_case() {
        let blocks = vec!["Alpha beta".to_string(), "BETA beta".to_string()];
        assert_eq!(count_matches("beta", "Beta plan", &blocks), 4);
        assert_eq!(count_matches("  ", "Beta", &blocks), 0);
        assert_eq!(count_matches("zzz", "Beta", &blocks), 0);
    }

    #[test]
    fn finds_the_block_that_holds_a_match() {
        let blocks = vec![
            "no".to_string(),
            "beta beta".to_string(),
            "beta".to_string(),
        ];
        assert_eq!(block_of_match("beta", "Beta plan", &blocks, 1), None);
        assert_eq!(block_of_match("beta", "Beta plan", &blocks, 2), Some(1));
        assert_eq!(block_of_match("beta", "Beta plan", &blocks, 3), Some(1));
        assert_eq!(block_of_match("beta", "Beta plan", &blocks, 4), Some(2));
        assert_eq!(block_of_match("beta", "Beta plan", &blocks, 5), None);
    }

    #[test]
    fn stepping_wraps_in_both_directions() {
        assert_eq!(step_index(0, 3, 1), 1);
        assert_eq!(step_index(3, 3, 1), 1);
        assert_eq!(step_index(1, 3, -1), 3);
        assert_eq!(step_index(2, 0, 1), 0);
    }
}
