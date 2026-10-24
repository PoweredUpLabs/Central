//! Dewey test `agt_cmd_210_203_procedural_memory_browser`.

include!("agt/harness.rs");

#[test]
fn agt_cmd_210_203_procedural_memory_browser() {
    run(|window| async move {
        assert_value(
            &window,
            "AGT.CMD.210.203.DSK",
            "Monthly 1099 reconciliation|1. Ingest receipts. 2. Match transactions. 3. Export the period close.",
        );
        click_id(&window, "AgtCommandCenter::memory-row-1").await;
        assert_value(
            &window,
            "AGT.CMD.210.203.DSK",
            "Weekly Space review|1. Open the Space dashboard. 2. Review unresolved objects. 3. File a note.",
        );
    });
}
