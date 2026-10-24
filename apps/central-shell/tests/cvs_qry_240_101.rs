//! Dewey shell check `cvs_qry_240_101_gallery_grid`.

#[path = "common/cvs_qry_cases.rs"]
mod cases;

#[test]
fn cvs_qry_240_101_gallery_grid() {
    cases::run(cases::gallery_grid);
}
