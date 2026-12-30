//! SHL.RAL.240.001 — the Bin page's view bar: search, a type filter and a sort over the Bin
//! rows and the History rows. The vault rows are kept here as published; every change to the
//! bar re-arranges them into `SidebarUiBridge.bin_rows` and `bin_history`.

use std::cell::RefCell;

use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};
use ui_bridge::UiViewportSnapshot;

use crate::{CentralShell, SidebarUiBridge, UiBinHistoryRow, UiSidebarLinkRow};

/// One object in the Bin, or one removal in History, before the bar is applied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BinSrc {
    pub id: String,
    pub title: String,
    pub kind: String,
    pub when: String,
    pub at: i64,
    pub by: String,
    pub permanent: bool,
}

#[derive(Default)]
struct Source {
    bin: Vec<BinSrc>,
    history: Vec<BinSrc>,
    selected: Vec<String>,
}

thread_local! {
    static SOURCE: RefCell<Source> = RefCell::new(Source::default());
}

/// The rows that match `query` (title or kind, any case) and `kind` ("" is every kind), in `sort`
/// order. Ties keep the order they came in.
pub fn arrange(rows: &[BinSrc], query: &str, kind: &str, sort: &str) -> Vec<BinSrc> {
    let needle = query.trim().to_lowercase();
    let mut out: Vec<BinSrc> = rows
        .iter()
        .filter(|row| kind.is_empty() || row.kind == kind)
        .filter(|row| {
            needle.is_empty()
                || row.title.to_lowercase().contains(&needle)
                || row.kind.to_lowercase().contains(&needle)
        })
        .cloned()
        .collect();
    let name = |row: &BinSrc| row.title.to_lowercase();
    match sort {
        "deleted_asc" => out.sort_by_key(|row| row.at),
        "name_asc" => out.sort_by_key(name),
        "name_desc" => out.sort_by_key(|row| std::cmp::Reverse(name(row))),
        "type" => out.sort_by_key(|row| (row.kind.to_lowercase(), name(row))),
        _ => out.sort_by_key(|row| std::cmp::Reverse(row.at)),
    }
    out
}

/// The distinct kinds in `rows`, A to Z.
pub fn kinds_of(rows: &[BinSrc]) -> Vec<String> {
    let mut kinds: Vec<String> = rows.iter().map(|row| row.kind.clone()).collect();
    kinds.sort_by_key(|kind| kind.to_lowercase());
    kinds.dedup();
    kinds.retain(|kind| !kind.is_empty());
    kinds
}

/// True while search or a type filter hides some rows from the Bin.
pub fn narrowed(bridge: &SidebarUiBridge<'_>) -> bool {
    !bridge.get_bin_query().trim().is_empty() || !bridge.get_bin_type_filter().is_empty()
}

/// Keeps the vault's rows for the page, then arranges them.
pub fn publish_bin_source(window: &CentralShell, snapshot: &UiViewportSnapshot) {
    let session = &snapshot.sidebar_session;
    let bin = snapshot
        .ui_space_bin
        .iter()
        .enumerate()
        .map(|(index, row)| BinSrc {
            id: row.id.clone(),
            title: row.title.clone(),
            kind: row.detail.clone(),
            when: snapshot
                .ui_space_bin_deleted
                .get(index)
                .cloned()
                .unwrap_or_default(),
            at: snapshot
                .ui_space_bin_deleted_at
                .get(index)
                .copied()
                .unwrap_or_default(),
            by: String::new(),
            permanent: false,
        })
        .collect();
    let history = snapshot
        .ui_space_removals
        .iter()
        .map(|row| BinSrc {
            id: row.id.clone(),
            title: row.title.clone(),
            kind: row.kind.clone(),
            when: row.removed_label.clone(),
            at: row.removed_at,
            by: row.removed_by.clone(),
            permanent: row.permanent,
        })
        .collect();
    let selected = session
        .bin_selected_csv
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect();
    SOURCE.with(|source| {
        *source.borrow_mut() = Source {
            bin,
            history,
            selected,
        };
    });
    apply(window);
}

/// Re-arranges the page from the bar's tab, search, filter and sort.
pub fn apply(window: &CentralShell) {
    let bridge = window.global::<SidebarUiBridge>();
    let tab = bridge.get_bin_tab().to_string();
    let query = bridge.get_bin_query().to_string();
    let kind = bridge.get_bin_type_filter().to_string();
    let sort = bridge.get_bin_sort().to_string();
    SOURCE.with(|source| {
        let source = source.borrow();
        let history_tab = tab == "history";
        let current = if history_tab {
            &source.history
        } else {
            &source.bin
        };
        // A kind that is no longer there can't filter; clear it rather than show nothing.
        let kinds = kinds_of(current);
        let kind = if kinds.contains(&kind) {
            kind
        } else {
            String::new()
        };
        if kind != bridge.get_bin_type_filter().as_str() {
            bridge.set_bin_type_filter(SharedString::from(kind.as_str()));
        }
        bridge.set_bin_types(ModelRc::new(VecModel::from(
            kinds
                .iter()
                .map(|kind| SharedString::from(kind.as_str()))
                .collect::<Vec<_>>(),
        )));
        bridge.set_bin_tab_count(current.len() as i32);

        let rows = arrange(
            &source.bin,
            if history_tab { "" } else { &query },
            if history_tab { "" } else { &kind },
            &sort,
        )
        .into_iter()
        .map(|row| UiSidebarLinkRow {
            selected: source.selected.contains(&row.id),
            id: row.id.into(),
            title: row.title.into(),
            detail: row.kind.into(),
            when: row.when.into(),
        })
        .collect::<Vec<_>>();
        bridge.set_bin_selected_count(rows.iter().filter(|row| row.selected).count() as i32);
        bridge.set_bin_rows(ModelRc::new(VecModel::from(rows)));

        let history = arrange(
            &source.history,
            if history_tab { &query } else { "" },
            if history_tab { &kind } else { "" },
            &sort,
        )
        .into_iter()
        .map(|row| UiBinHistoryRow {
            id: row.id.into(),
            title: row.title.into(),
            kind: row.kind.into(),
            when: row.when.into(),
            by: row.by.into(),
            permanent: row.permanent,
        })
        .collect::<Vec<_>>();
        bridge.set_bin_history(ModelRc::new(VecModel::from(history)));
    });
}

/// The ids of the Bin rows on the page that are ticked.
pub fn ticked_ids(window: &CentralShell) -> Vec<String> {
    window
        .global::<SidebarUiBridge>()
        .get_bin_rows()
        .iter()
        .filter(|row| row.selected)
        .map(|row| row.id.to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(id: &str, title: &str, kind: &str, at: i64) -> BinSrc {
        BinSrc {
            id: id.into(),
            title: title.into(),
            kind: kind.into(),
            when: String::new(),
            at,
            by: String::new(),
            permanent: false,
        }
    }

    fn sample() -> Vec<BinSrc> {
        vec![
            row("a", "Old sprint notes", "Note", 10),
            row("b", "Test task", "Task", 30),
            row("c", "draft logo ideas", "Note", 20),
        ]
    }

    fn ids(rows: &[BinSrc]) -> Vec<&str> {
        rows.iter().map(|r| r.id.as_str()).collect()
    }

    #[test]
    fn newest_first_by_default_and_oldest_first_on_request() {
        assert_eq!(
            ids(&arrange(&sample(), "", "", "deleted_desc")),
            ["b", "c", "a"]
        );
        assert_eq!(
            ids(&arrange(&sample(), "", "", "deleted_asc")),
            ["a", "c", "b"]
        );
    }

    #[test]
    fn name_and_type_sorts_ignore_case() {
        assert_eq!(
            ids(&arrange(&sample(), "", "", "name_asc")),
            ["c", "a", "b"]
        );
        assert_eq!(
            ids(&arrange(&sample(), "", "", "name_desc")),
            ["b", "a", "c"]
        );
        assert_eq!(ids(&arrange(&sample(), "", "", "type")), ["c", "a", "b"]);
    }

    #[test]
    fn search_matches_title_or_kind_in_any_case() {
        assert_eq!(ids(&arrange(&sample(), "LOGO", "", "name_asc")), ["c"]);
        assert_eq!(ids(&arrange(&sample(), "task", "", "name_asc")), ["b"]);
        assert!(arrange(&sample(), "zzz", "", "name_asc").is_empty());
    }

    #[test]
    fn the_type_filter_keeps_one_kind() {
        assert_eq!(
            ids(&arrange(&sample(), "", "Note", "deleted_desc")),
            ["c", "a"]
        );
        assert_eq!(kinds_of(&sample()), ["Note", "Task"]);
    }
}
