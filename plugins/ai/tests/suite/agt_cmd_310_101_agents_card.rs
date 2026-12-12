//! Dewey: `AGT.CMD.310.101.DSK` — Agents card.

include!("../harness.rs");

pub fn agt_cmd_310_101_agents_card() {
    run(|window| async move {
        let bridge = window.global::<central_plugin_ai::agt_ui::AgtBridge>();
        assert!(
            bridge
                .get_hub_agents_summary()
                .as_str()
                .starts_with("3|"),
            "agents summary"
        );
        assert_value(
            &window,
            "AGT.CMD.310.101.DSK",
            bridge.get_hub_agents_summary().as_str(),
        );
    });
}