//! Dewey: `PCK.CRM.110.201.DSK`

#[path = "installed/common.rs"]
mod common;

use db_core::{ObjectType, QueryCapability};
use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;

pub fn pck_crm_110_201_sovereign_crm_pack_injection() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    slint::spawn_local(async move {
        let session = common::Session::open();
        session.show_panel("crm");
        let buttons: Vec<_> =
            ElementHandle::find_by_accessible_label(&session.window, "PCK.CRM.110.201.DSK")
                .collect();
        assert_eq!(buttons.len(), 1);
        assert!(buttons[0].size().height > 20.0);
        buttons[0].single_click(PointerEventButton::Left).await;
        assert_eq!(
            session.window.get_crm_status().as_str(),
            "injected:pack-sovereign-crm;types:crm_account,crm_deal;pipeline:Lead|Qualified|Proposal|Won|Lost"
        );
        let layouts = session
            .vault
            .indexer()
            .list_type_layouts("space-personal-vault")
            .unwrap();
        assert!(layouts
            .iter()
            .any(|layout| layout.object_type == ObjectType::Custom("crm_deal".to_string())));
        let views = session
            .vault
            .query_objects(
                "space-personal-vault",
                Some(&ObjectType::View),
                &[],
                Some(&QueryCapability::owner()),
            )
            .unwrap();
        assert_eq!(views.len(), 1);
        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}
