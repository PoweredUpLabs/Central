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
    bridge.set_find_index(if count > 0 { 1 } else { 0 });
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
    fn stepping_wraps_in_both_directions() {
        assert_eq!(step_index(0, 3, 1), 1);
        assert_eq!(step_index(3, 3, 1), 1);
        assert_eq!(step_index(1, 3, -1), 3);
        assert_eq!(step_index(2, 0, 1), 0);
    }
}
