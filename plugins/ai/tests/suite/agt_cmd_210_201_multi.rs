//! Dewey test `agt_cmd_210_201_multi_agent_command_center`.

include!("../harness.rs");

pub fn agt_cmd_210_201_multi_agent_command_center() {
    run(|window| async move {
        assert_value(
            &window,
            "AGT.CMD.210.201.DSK",
            "agent-central|Central agent|3",
        );
        click_id(&window, "AgtCommandCenter::agent-row-1").await;
        assert_value(
            &window,
            "AGT.CMD.210.201.DSK",
            "agent-ledger|Ledger Clerk|3",
        );
        assert_eq!(
            window
                .global::<central_plugin_ai::agt_ui::AgtBridge>()
                .get_selected_agent_id()
                .as_str(),
            "agent-ledger"
        );
    });
}
