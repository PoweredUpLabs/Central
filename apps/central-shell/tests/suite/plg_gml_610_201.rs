//! Dewey: `PLG.GML.610.201.DSK`

#[path = "installed/common.rs"]
mod common;

use db_core::{ObjectType, QueryCapability};
use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;

pub fn plg_gml_610_201_gmail_wasm_oauth_imap() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    slint::spawn_local(async move {
        let session = common::Session::open();
        session.show_panel("gml");
        let buttons: Vec<_> =
            ElementHandle::find_by_accessible_label(&session.window, "PLG.GML.610.201.DSK")
                .collect();
        assert_eq!(buttons.len(), 1);
        buttons[0].single_click(PointerEventButton::Left).await;
        assert_eq!(
            session.window.get_gml_status().as_str(),
            "sealed:1;ingested:2;guest:2"
        );
        let notes = session
            .vault
            .query_objects(
                "space-personal-vault",
                Some(&ObjectType::Note),
                &[],
                Some(&QueryCapability::owner()),
            )
            .unwrap();
        assert_eq!(notes.len(), 2);
        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}
