//! Dewey shell check `cvs_qry_010_001_view_tab_switcher`.

#[path = "common/cvs_qry_cases.rs"]
mod cases;

pub fn cvs_qry_010_001_view_tab_switcher() {
    cases::run(cases::view_tab_switcher);
}

pub fn cvs_qry_010_001_anytype_view_bar_layout() {
    cases::run(cases::anytype_view_bar_layout);
}
