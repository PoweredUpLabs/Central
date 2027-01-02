//! Dewey: `AGT.CMD.220.201.DSK` — Schedules list in Agents Central.

include!("../harness.rs");

pub fn agt_cmd_220_201_schedules_list() {
    run(|window| async move {
        let bridge = window.global::<central_plugin_ai::agt_ui::AgtBridge>();
        bridge.set_hub_schedules_summary(
            "sched-1|Weekday inbox|Central agent|2026-12-13T08:00:00+00:00|device-self|on".into(),
        );
        assert_value(
            &window,
            "AGT.CMD.220.201.DSK",
            "sched-1|Weekday inbox|Central agent|2026-12-13T08:00:00+00:00|device-self|on",
        );
    });
}
