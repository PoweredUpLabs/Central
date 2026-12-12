//! Dewey test `agt_obj_110_404_mcp_tool_grant_checkboxes`.

include!("../harness.rs");

pub fn agt_obj_110_404_mcp_tool_grant_checkboxes() {
    run(|window| async move {
        let bridge = window.global::<central_plugin_ai::agt_ui::AgtBridge>();
        assert_value(
            &window,
            "AGT.OBJ.110.404.DSK",
            "query_view:allow|create_task:allow|mediate_crdt_conflict:allow|send_mail:ask",
        );
        bridge.invoke_cycle_grant("create_task".into());
        bridge.invoke_cycle_grant("create_task".into());
        assert_value(
            &window,
            "AGT.OBJ.110.404.DSK",
            "query_view:allow|create_task:never|mediate_crdt_conflict:allow|send_mail:ask",
        );
        bridge.invoke_set_grant_mode("send_mail".into(), "allow".into());
        assert_value(
            &window,
            "AGT.OBJ.110.404.DSK",
            "query_view:allow|create_task:never|mediate_crdt_conflict:allow|send_mail:ask",
        );
    });
}
