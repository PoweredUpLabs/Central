//! Dewey: `SHL.RAL.020.001.DSK` — retired in CNTRL-F-034 (#196).
//! The Sprint 23 wiki folder panel has been removed; hierarchy is Up (#198).

pub fn shl_ral_020_001_create_a_folder_in_the_wiki_tree() {
    let source = include_str!("../../ui/sprint-23.slint");
    assert!(
        !source.contains("SHL.RAL.020.001.DSK"),
        "retired wiki folder panel must be removed from sprint-23.slint"
    );
}
