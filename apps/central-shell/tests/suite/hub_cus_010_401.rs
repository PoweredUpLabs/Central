//! Dewey: `HUB.CUS.010.401.DSK`

#[path = "installed/common.rs"]
mod common;

use db_core::Visibility;
use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;

pub fn hub_cus_010_401_custom_hub_join_host() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    slint::spawn_local(async move {
        let session = common::Session::open();
        session.show_panel("hub");
        let buttons: Vec<_> =
            ElementHandle::find_by_accessible_label(&session.window, "HUB.CUS.010.401.DSK")
                .collect();
        assert_eq!(buttons.len(), 1);
        buttons[0].single_click(PointerEventButton::Left).await;
        let status = session.window.get_hub_status().to_string();
        assert!(status.starts_with("hosted:space-"), "{status}");
        assert!(status.contains(";joined:space-"), "{status}");
        let spaces = session.vault.list_spaces().unwrap();
        assert!(spaces.iter().any(|space| {
            space.visibility == Visibility::SharedSpace
                && space.relay_url.as_deref() == Some("https://relay.central.local/custom")
        }));
        assert!(spaces.iter().any(|space| {
            space.visibility == Visibility::Private
                && space.relay_url.as_deref() == Some("https://relay.central.local/custom")
        }));
        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}
