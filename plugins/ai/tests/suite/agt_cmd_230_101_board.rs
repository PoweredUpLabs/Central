//! Dewey: `AGT.CMD.230.101.DSK` — agent task board.

include!("../harness.rs");

pub fn agt_cmd_230_101_agent_task_board() {
    run(|window| async move {
        assert_value(
            &window,
            "AGT.CMD.230.101.DSK",
            "todo:1|running:1|done:1",
        );
    });
}