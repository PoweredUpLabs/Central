//! Dewey shell check `cvs_qry_230_201_timeline_grid`.

#[path = "common/cvs_qry_cases.rs"]
mod cases;

#[test]
fn cvs_qry_230_201_timeline_grid() {
    cases::run(cases::timeline_grid);
}
