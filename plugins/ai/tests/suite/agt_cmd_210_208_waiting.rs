//! Dewey test `agt_cmd_210_208_waiting_on_you`.

include!("../harness.rs");

pub fn agt_cmd_210_208_waiting_on_you() {
    run(|window| async move {
        let bridge = window.global::<central_plugin_ai::agt_ui::AgtBridge>();
        bridge.invoke_stage_approval();
        bridge.set_waiting_count(2);
        bridge.invoke_sync_waiting_rows();
        assert_value(&window, "AGT.CMD.210.208.DSK", "2|send_mail|create_task");
        click_id(&window, "AgtCommandCenter::wait-row-0").await;
        assert!(bridge.get_approval_visible(), "row opens the approval card");
    });
}
