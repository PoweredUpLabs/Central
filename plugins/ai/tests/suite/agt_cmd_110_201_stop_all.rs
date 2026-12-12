//! Dewey test `agt_cmd_110_201_stop_all`.

include!("../harness.rs");

pub fn agt_cmd_110_201_stop_all() {
    run(|window| async move {
        let bridge = window.global::<central_plugin_ai::agt_ui::AgtBridge>();
        bridge.set_running_sessions(2);
        bridge.invoke_stage_approval();
        bridge.invoke_refresh_safety_line();
        assert_value(&window, "AGT.CMD.110.201.DSK", "2 running · 1 waiting|");
        click_id(&window, "AgtWorkspaceHost::stop-all-btn").await;
        assert_value(
            &window,
            "AGT.CMD.110.201.DSK",
            "0 running · 0 waiting|All agents stopped",
        );
        assert_eq!(bridge.get_run_status().as_str(), "Stopped");
    });
}
