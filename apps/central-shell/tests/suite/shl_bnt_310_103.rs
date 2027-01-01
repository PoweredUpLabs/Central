//! Dewey: `SHL.BNT.310.103.DSK` — PinnedObjectsCard.

use std::rc::Rc;

use central_shell::dashboard::format_pinned;
use slint::platform::PointerEventButton;
use slint::{ComponentHandle, ModelRc, VecModel};

fn pin(id: &str, title: &str) -> central_shell::UiObjectCard {
    central_shell::UiObjectCard {
        id: id.into(),
        space_id: "space-personal-vault".into(),
        title: title.into(),
        type_key: "note".into(),
        type_name: "Note".into(),
        status: String::new().into(),
        priority: String::new().into(),
        updated_at_label: "Today".into(),
        summary_props: String::new().into(),
        is_private: true,
        start_minute_24h: 0,
        duration_minutes: 0,
        thumbnail_cid: String::new().into(),
        thumbnail_bytes: 0,
        is_done: false,
    }
}

pub fn shl_bnt_310_103_pinned_objects_card() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralShell::new().expect("shell window");
        let bridge = window.global::<central_shell::CentralUiBridge>();
        let dash = window.global::<central_shell::ShlBnt>();
        dash.set_pin_to_enabled(true);
        central_shell::dashboard::refresh_routed_slots(&dash);
        bridge.set_recent_objects(ModelRc::from(Rc::new(VecModel::from(vec![
            pin("pin-a", "Vault notes"),
            pin("pin-b", "Sprint board"),
        ]))));
        dash.set_open(true);
        window
            .window()
            .set_size(slint::LogicalSize::new(1680.0, 920.0));
        window.show().unwrap();

        let card: Vec<_> = dewey_select(&window, "SHL.BNT.310.103.DSK#text");
        assert_eq!(card.len(), 1);
        assert_eq!(
            card[0].accessible_value().as_deref(),
            Some(format_pinned(2, "").as_str())
        );

        let unpin: Vec<_> = dewey_select(&window, "SHL.BNT.310.103.DSK@unpin:pin-a");
        assert_eq!(unpin.len(), 1);
        unpin[0].single_click(PointerEventButton::Left).await;

        assert_eq!(dash.get_hidden_pin_id().as_str(), "pin-a");
        assert_eq!(
            card[0].accessible_value().as_deref(),
            Some(format_pinned(2, "pin-a").as_str())
        );
        let hidden: Vec<_> = dewey_select(&window, "SHL.BNT.310.103.DSK@unpin:pin-a");
        assert!(hidden.is_empty(), "unpinned row should leave the card");

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}

include!("support/dewey_select.rs");
