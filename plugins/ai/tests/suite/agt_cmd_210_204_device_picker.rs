//! Dewey: `AGT.CMD.210.204.DSK` — Run on device picker on a Schedule object.

include!("../harness.rs");

pub fn agt_cmd_210_204_device_picker() {
    run(|window| async move {
        let bridge = window.global::<central_plugin_ai::agt_ui::AgtBridge>();
        bridge.set_schedule_device_picker(
            "device-self|Studio|online|selected\ndevice-laptop|Laptop|offline|".into(),
        );
        assert_value(
            &window,
            "AGT.CMD.210.204.DSK",
            "device-self|Studio|online|selected\ndevice-laptop|Laptop|offline|",
        );
    });
}
