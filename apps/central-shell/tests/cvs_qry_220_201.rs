//! Dewey shell check `cvs_qry_220_201_kanban_columns`.

#[path = "common/cvs_qry_cases.rs"]
mod cases;

#[test]
fn cvs_qry_220_201_kanban_columns() {
    cases::run(cases::kanban_columns);
}
