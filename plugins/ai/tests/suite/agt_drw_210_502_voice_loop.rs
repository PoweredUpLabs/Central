//! Dewey test `agt_drw_210_502_voice_turn_loop_ui`.

include!("../harness.rs");

pub fn agt_drw_210_502_voice_turn_loop_ui() {
    run(|window| async move {
        let bridge = window.global::<central_plugin_ai::agt_ui::AgtBridge>();
        assert_value(
            &window,
            "AGT.DRW.210.502.DSK",
            "state:idle|mode:push-to-talk|muted:false|background:false",
        );
        let ctrl = central_plugin_ai::voice::app::voice_controller();
        use central_plugin_ai::voice::app::PttAction;
        ctrl.on_ptt(PttAction::Press);
        ctrl.apply_to(&bridge);
        assert_eq!(bridge.get_voice_state(), "listening");
        assert_value(
            &window,
            "AGT.DRW.210.502.DSK",
            "state:listening|mode:push-to-talk|muted:false|background:false",
        );
        ctrl.on_ptt(PttAction::Release);
        ctrl.apply_to(&bridge);
        assert_eq!(bridge.get_voice_state(), "thinking");
        click_id(&window, "AgtCentralTalkDrawer::stop-btn").await;
        central_plugin_ai::voice::app::voice_controller().apply_to(&bridge);
        assert_eq!(bridge.get_voice_state(), "idle");
    });
}
