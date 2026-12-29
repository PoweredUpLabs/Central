//! Dewey test `plg_cht_110_101_focus_audio_badge`.

include!("../harness.rs");

pub fn plg_cht_110_101_focus_audio_badge() {
    run(|window| async move {
        let bridge = window.global::<central_plugin_ai::agt_ui::AgtBridge>();
        bridge.set_voice_focus_label("Audio on".into());
        assert_value(&window, "PLG.CHT.110.101.DSK", "Audio on");
        bridge.set_voice_focus_label("Silent (background)".into());
        assert_value(&window, "PLG.CHT.110.101.DSK", "Silent (background)");
    });
}
