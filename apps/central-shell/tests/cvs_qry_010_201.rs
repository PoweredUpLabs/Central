//! Dewey shell check `cvs_qry_010_201_new_view_button`.

#[path = "common/cvs_qry_cases.rs"]
mod cases;

#[test]
fn cvs_qry_010_201_new_view_button() {
    cases::run(cases::new_view_button);
}
