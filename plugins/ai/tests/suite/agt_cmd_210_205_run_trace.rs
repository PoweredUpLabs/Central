//! Dewey test `agt_cmd_210_205_run_trace_undo`.

include!("../harness.rs");

pub fn agt_cmd_210_205_run_trace_undo() {
    run(|window| async move {
        let bridge = window.global::<central_plugin_ai::agt_ui::AgtBridge>();
        assert_labeled_value(
            &window,
            "AGT.CMD.210.205.DSK",
            "Done|create_task · set_property|task-draft-1|undo:",
        );
        click_id(&window, "AgtCommandCenter::undo-run-btn").await;
        assert_labeled_value(
            &window,
            "AGT.CMD.210.205.DSK",
            "Undone|create_task · set_property|task-draft-1|undo:Undone",
        );
        bridge.set_run_provider_on(false);
        bridge.set_run_status(slint::SharedString::from("Done"));
        bridge.set_run_undo_line(slint::SharedString::new());
        bridge.invoke_invoke_undo_run();
        assert_eq!(
            bridge.get_run_undo_line().as_str(),
            "Turn the provider back on to undo"
        );
        assert_labeled_value(
            &window,
            "AGT.CMD.210.205.DSK",
            "Done|create_task · set_property|task-draft-1|undo:Turn the provider back on to undo",
        );
    });
}
