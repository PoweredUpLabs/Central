//! Dewey test `agt_obj_210_502_agent_to_agent_query_hooks`.

include!("../harness.rs");

pub fn agt_obj_210_502_agent_to_agent_query_hooks() {
    run(|window| async move {
        let bridge = window.global::<central_plugin_ai::agt_ui::AgtBridge>();
        bridge.set_hub_delegated_summary("task-1|To do|Summarise open tasks".into());
        assert_value(
            &window,
            "AGT.OBJ.210.502.DSK",
            "task-1|To do|Summarise open tasks",
        );
    });
}
