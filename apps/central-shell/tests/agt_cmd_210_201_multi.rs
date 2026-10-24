//! Dewey test `agt_cmd_210_201_multi_agent_command_center`.

include!("agt/harness.rs");

#[test]
fn agt_cmd_210_201_multi_agent_command_center() {
    run(|window| async move {
        assert_value(&window, "AGT.CMD.210.201.DSK", "agent-pepper|Pepper|3");
        click_id(&window, "AgtCommandCenter::agent-row-1").await;
        assert_value(
            &window,
            "AGT.CMD.210.201.DSK",
            "agent-ledger|Ledger Clerk|3",
        );
        assert_eq!(
            window
                .global::<central_shell::AgtBridge>()
                .get_selected_agent_id()
                .as_str(),
            "agent-ledger"
        );
    });
}
