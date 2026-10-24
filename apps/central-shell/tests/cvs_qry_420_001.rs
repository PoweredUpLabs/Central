//! Dewey shell check `cvs_qry_420_001_radial_clock`.

#[path = "common/cvs_qry_cases.rs"]
mod cases;

#[test]
fn cvs_qry_420_001_radial_clock() {
    cases::run(cases::radial_clock);
}
