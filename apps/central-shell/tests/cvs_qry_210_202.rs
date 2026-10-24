//! Dewey shell check `cvs_qry_210_202_inline_title_edit`.

#[path = "common/cvs_qry_cases.rs"]
mod cases;

#[test]
fn cvs_qry_210_202_inline_title_edit() {
    cases::run(cases::inline_title_edit);
}
