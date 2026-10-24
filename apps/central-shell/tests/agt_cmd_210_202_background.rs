//! Dewey test `agt_cmd_210_202_background_task_monitor`.

include!("agt/harness.rs");

#[test]
fn agt_cmd_210_202_background_task_monitor() {
    run(|window| async move {
        assert_value(
            &window,
            "AGT.CMD.210.202.DSK",
            "running:1|done:1|Index vault embeddings",
        );
        click_id(&window, "AgtCommandCenter::task-row-0").await;
        assert_value(
            &window,
            "AGT.CMD.210.202.DSK",
            "running:0|done:2|Index vault embeddings",
        );
    });
}
