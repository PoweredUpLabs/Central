//! Dewey: `SHL.BNT.310.102.DSK` — TodayScheduleCard.

use std::rc::Rc;

use central_shell::dashboard::{bento_span_px, format_schedule_items};
use slint::{ComponentHandle, ModelRc, VecModel};

fn entry(title: &str, minute: i32) -> central_shell::UiObjectCard {
    central_shell::UiObjectCard {
        id: title.into(),
        space_id: "space-personal-vault".into(),
        title: title.into(),
        type_key: "task".into(),
        type_name: "Task".into(),
        status: "Todo".into(),
        priority: "High".into(),
        updated_at_label: "Today".into(),
        summary_props: String::new().into(),
        is_private: true,
        start_minute_24h: minute,
        duration_minutes: 45,
        thumbnail_cid: String::new().into(),
        thumbnail_bytes: 0,
        is_done: false,
    }
}

pub fn shl_bnt_310_102_today_schedule_card() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = new_bento_shell();
        let bridge = window.global::<central_shell::CentralUiBridge>();
        bridge.set_query_objects(ModelRc::from(Rc::new(VecModel::from(vec![
            entry("Standup", 540),
            entry("Deep work", 780),
        ]))));
        let dash = window.global::<central_shell::ShlBnt>();
        dash.set_open(true);
        window
            .window()
            .set_size(slint::LogicalSize::new(1680.0, 2400.0));
        window.show().unwrap();

        let card: Vec<_> = dewey_select(&window, "SHL.BNT.310.102.DSK#text");
        assert_eq!(card.len(), 1);
        assert_eq!(
            card[0].accessible_value().as_deref(),
            Some(format!("{}|rows:10", format_schedule_items(2)).as_str())
        );
        let min_today = bento_span_px(10) as f32;
        assert!(
            card[0].size().height >= min_today,
            "Today rendered height {} should reach span(10) {}",
            card[0].size().height,
            min_today
        );

        // Three equal columns: Today takes a third of the canvas, not its text width.
        let canvas = dewey_select(&window, "SHL.BNT.010.002.DSK#text");
        let third = canvas[0].size().width / 3.0;
        assert!(
            (card[0].size().width - third).abs() < 8.0,
            "Today width {} should be about a third of the canvas ({third})",
            card[0].size().width
        );

        let standup = dewey_select(&window, "SHL.BNT.310.102.DSK@Standup|540");
        let deep = dewey_select(&window, "SHL.BNT.310.102.DSK@Deep work|780");
        assert_eq!(standup.len(), 1);
        assert_eq!(deep.len(), 1);

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}

include!("support/dewey_select.rs");
include!("support/shl_bnt_window.rs");
