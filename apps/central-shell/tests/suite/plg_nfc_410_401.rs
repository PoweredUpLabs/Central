//! Dewey: `PLG.NFC.410.401.AND`

#[path = "installed/common.rs"]
mod common;

use db_core::{ObjectType, QueryCapability};
use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;

pub fn plg_nfc_410_401_ntag424_tag_tap_verification() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    slint::spawn_local(async move {
        let session = common::Session::open();
        session.show_panel("nfc");
        let buttons: Vec<_> =
            ElementHandle::find_by_accessible_label(&session.window, "PLG.NFC.410.401.AND")
                .collect();
        assert_eq!(buttons.len(), 1);
        buttons[0].single_click(PointerEventButton::Left).await;
        assert_eq!(
            session.window.get_nfc_status().as_str(),
            "verified:central-member"
        );
        let logs = session
            .vault
            .query_objects(
                "space-personal-vault",
                Some(&ObjectType::ShowLog),
                &[],
                Some(&QueryCapability::owner()),
            )
            .unwrap();
        assert_eq!(logs.len(), 1);
        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}
