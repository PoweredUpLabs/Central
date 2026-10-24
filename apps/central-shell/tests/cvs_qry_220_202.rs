//! Dewey shell check `cvs_qry_220_202_kanban_move_status`.

#[path = "common/cvs_qry_cases.rs"]
mod cases;

#[test]
fn cvs_qry_220_202_kanban_move_status() {
    cases::run(cases::kanban_move_status);
}
