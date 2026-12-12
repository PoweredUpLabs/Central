//! Dewey test `agt_cmd_210_204_run_on_device_picker` (#145).

include!("../harness.rs");
include!("_schedule_fixture.rs");

pub fn agt_cmd_210_204_run_on_device_picker() {
    run(|window| async move {
        central_plugin_ai::schedule_ui::bind_schedules(&window, &fixture_view());
        let picker = "AGT.CMD.210.204.DSK";
        assert_eq!(value_of(&window, picker, "for:"), "for:sched-mail|device:");
        assert!(has_value(&window, picker, "device:deandra|online"));
        assert!(has_value(&window, picker, "device:laptop|offline"));

        // An offline device can't be picked.
        click_value(&window, picker, "device:laptop|offline").await;
        assert_eq!(value_of(&window, picker, "for:"), "for:sched-mail|device:");
        assert!(central_plugin_ai::agent::schedule::take_pending_edits().is_empty());

        // An online device can, and the write is queued.
        click_value(&window, picker, "device:deandra|online").await;
        assert_eq!(
            value_of(&window, picker, "for:"),
            "for:sched-mail|device:deandra"
        );
        assert_eq!(
            central_plugin_ai::agent::schedule::take_pending_edits(),
            vec![
                central_plugin_ai::agent::schedule::ScheduleEdit::SetDevice {
                    schedule_id: "sched-mail".into(),
                    device_id: "deandra".into(),
                }
            ]
        );

        // Selecting the other schedule shows its device.
        click_value(&window, "AGT.CMD.220.201.DSK", "schedule:sched-digest|off").await;
        assert_eq!(
            value_of(&window, picker, "for:"),
            "for:sched-digest|device:laptop"
        );
    });
}
