//! Dewey shell check `cvs_qry_110_203_group_by_control`.

#[path = "common/cvs_qry_cases.rs"]
mod cases;

#[test]
fn cvs_qry_110_203_group_by_control() {
    cases::run(cases::group_by_control);
}
