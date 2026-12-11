//! Dewey test `agt_drw_210_501_context_aware_chat`.

include!("../harness.rs");

pub fn agt_drw_210_501_context_aware_chat() {
    run(|window| async move {
        let bridge = window.global::<central_plugin_ai::agt_ui::AgtBridge>();
        bridge.set_context_title("Launch Plan".into());
        bridge.set_context_type_name("Page".into());
        bridge.set_context_object_id("page-launch".into());
        assert_value(&window, "AGT.DRW.210.501.DSK", "grounded:Launch Plan|last:");
        click_id(&window, "AgtCentralTalkDrawer::send-central-talk").await;
        assert_value(
            &window,
            "AGT.DRW.210.501.DSK",
            "grounded:Launch Plan|last:Launch Plan: Summarize this object",
        );
    });
}
