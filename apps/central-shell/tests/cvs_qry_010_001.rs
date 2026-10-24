//! Dewey shell check `cvs_qry_010_001_view_tab_switcher`.

#[path = "common/cvs_qry_cases.rs"]
mod cases;

#[test]
fn cvs_qry_010_001_view_tab_switcher() {
    cases::run(cases::view_tab_switcher);
}
