//! Dewey: `AGT.CMD.320.201.DSK` — front-desk chat in Agents Central.

include!("../harness.rs");

pub fn agt_cmd_320_201_front_desk_chat() {
    run(|window| async move {
        let bridge = window.global::<central_plugin_ai::agt_ui::AgtBridge>();
        assert_value(
            &window,
            "AGT.CMD.320.201.DSK",
            bridge.invoke_front_desk_chat_value().as_str(),
        );
    });
}
