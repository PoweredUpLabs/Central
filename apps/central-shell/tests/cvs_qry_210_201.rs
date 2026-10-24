//! Dewey shell check `cvs_qry_210_201_table_grid`.

#[path = "common/cvs_qry_cases.rs"]
mod cases;

#[test]
fn cvs_qry_210_201_table_grid() {
    cases::run(cases::table_grid);
}
