//! Dewey: `CVS.DSH.310.102.DSK` — TodayScheduleCard.

use std::rc::Rc;

use central_shell::dashboard::format_schedule_items;
use i_slint_backend_testing::ElementHandle;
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
    }
}

pub fn cvs_dsh_310_102_today_schedule_card() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralWin11Shell::new().expect("shell window");
        let bridge = window.global::<central_shell::CentralUiBridge>();
        bridge.set_query_objects(ModelRc::from(Rc::new(VecModel::from(vec![
            entry("Standup", 540),
            entry("Deep work", 780),
        ]))));
        window.global::<central_shell::CvsDsh>().set_open(true);
        window
            .window()
            .set_size(slint::LogicalSize::new(1680.0, 920.0));
        window.show().unwrap();

        let card: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "CVS.DSH.310.102.DSK").collect();
        assert_eq!(card.len(), 1);
        assert_eq!(
            card[0].accessible_value().as_deref(),
            Some(format_schedule_items(2).as_str())
        );

        let standup: Vec<_> = ElementHandle::find_by_accessible_label(&window, "Standup")
            .filter(|item| item.accessible_value().as_deref() == Some("540"))
            .collect();
        let deep: Vec<_> = ElementHandle::find_by_accessible_label(&window, "Deep work")
            .filter(|item| item.accessible_value().as_deref() == Some("780"))
            .collect();
        assert_eq!(standup.len(), 1);
        assert_eq!(deep.len(), 1);

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
