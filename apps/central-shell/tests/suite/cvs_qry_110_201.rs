//! Dewey shell check `cvs_qry_110_201_status_filter_bar`.

#[path = "common/cvs_qry_cases.rs"]
mod cases;

pub fn cvs_qry_110_201_status_filter_bar() {
    cases::run(cases::status_filter_bar);
}
