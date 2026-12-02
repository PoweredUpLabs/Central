//! Dewey: `PLG.BNK.610.201.DSK`

#[path = "installed/common.rs"]
mod common;

use db_core::{ObjectType, QueryCapability};
use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;

pub fn plg_bnk_610_201_banking_sync_encrypted_ingestion() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    slint::spawn_local(async move {
        let session = common::Session::open();
        session.show_panel("bnk");
        let buttons: Vec<_> =
            ElementHandle::find_by_accessible_label(&session.window, "PLG.BNK.610.201.DSK")
                .collect();
        assert_eq!(buttons.len(), 1);
        buttons[0].single_click(PointerEventButton::Left).await;
        assert_eq!(
            session.window.get_bnk_status().as_str(),
            "sealed:1;ingested:1"
        );
        let transactions = session
            .vault
            .query_objects(
                "space-personal-vault",
                Some(&ObjectType::Transaction),
                &[],
                Some(&QueryCapability::owner()),
            )
            .unwrap();
        assert_eq!(transactions.len(), 1);
        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}
