//! Dewey shell check `cvs_qry_240_102_gallery_thumbnail_slot`.

#[path = "common/cvs_qry_cases.rs"]
mod cases;

#[test]
fn cvs_qry_240_102_gallery_thumbnail_slot() {
    cases::run(cases::gallery_thumbnail_slot);
}
