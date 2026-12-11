//! Dewey: `SHL.SPC.260.201.DSK` — retired in CNTRL-F-034 (#196).
//! The Sprint 23 wiki folder panel has been removed; hierarchy is Up (#198).

pub fn shl_spc_260_201_create_a_folder_in_the_wiki_tree() {
    let source = include_str!("../../ui/sprint-23.slint");
    assert!(
        !source.contains("SHL.SPC.260.201.DSK"),
        "retired wiki folder panel must be removed from sprint-23.slint"
    );
}
