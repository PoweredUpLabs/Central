//! Dewey test `agt_cmd_220_201_schedules_list_in_pepper_hq` (#145).

include!("../harness.rs");
include!("_schedule_fixture.rs");

pub fn agt_cmd_220_201_schedules_list_in_pepper_hq() {
    run(|window| async move {
        central_plugin_ai::schedule_ui::bind_schedules(&window, &fixture_view());
        let list = "AGT.CMD.220.201.DSK";
        assert_eq!(value_of(&window, list, "schedules:"), "schedules:2|on:1");
        assert!(has_value(&window, list, "schedule:sched-mail|on"));
        assert!(has_value(&window, list, "schedule:sched-digest|off"));

        // Switching the second schedule on updates the list and queues the write.
        click_value(&window, list, "toggle:sched-digest").await;
        assert_eq!(value_of(&window, list, "schedules:"), "schedules:2|on:2");
        assert!(has_value(&window, list, "schedule:sched-digest|on"));
        assert_eq!(
            central_plugin_ai::agent::schedule::take_pending_edits(),
            vec![
                central_plugin_ai::agent::schedule::ScheduleEdit::SetEnabled {
                    schedule_id: "sched-digest".into(),
                    enabled: true,
                }
            ]
        );
    });
}
