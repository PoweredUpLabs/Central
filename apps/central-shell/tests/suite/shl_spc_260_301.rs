//! Dewey: `SHL.SPC.260.301.DSK` — retired in CNTRL-F-034 (#196).
//! The Sprint 23 wiki drag panel has been removed; hierarchy is Up (#198).

pub fn shl_spc_260_301_drag_a_wiki_page_to_a_new_parent_or_position() {
    let source = include_str!("../../ui/sprint-23.slint");
    assert!(
        !source.contains("SHL.SPC.260.301.DSK"),
        "retired wiki drag panel must be removed from sprint-23.slint"
    );
}
