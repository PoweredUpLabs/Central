//! Dewey shell check `cvs_qry_110_202_sort_toggle`.

#[path = "common/cvs_qry_cases.rs"]
mod cases;

#[test]
fn cvs_qry_110_202_sort_toggle() {
    cases::run(cases::sort_toggle);
}
