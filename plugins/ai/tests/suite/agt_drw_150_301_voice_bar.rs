//! Dewey test `agt_drw_150_301_voice_control_bar`.

include!("../harness.rs");

pub fn agt_drw_150_301_voice_control_bar() {
    run(|window| async move {
        let bridge = window.global::<central_plugin_ai::agt_ui::AgtBridge>();
        bridge.set_voice_state("listening".into());
        bridge.set_voice_bar_value(
            "state:listening|mode:push-to-talk|muted:false|background:false".into(),
        );
        assert_value_id(
            &window,
            "AgtCentralTalkDrawer::voice-bar",
            "state:listening|mode:push-to-talk|muted:false|background:false",
        );
        click_id(&window, "AgtCentralTalkDrawer::mute-btn").await;
        central_plugin_ai::voice::app::voice_controller().apply_to(&bridge);
        assert!(bridge.get_voice_muted());
    });
}
