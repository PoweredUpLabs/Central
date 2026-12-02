//! Dewey: `PLG.ATP.610.201.DSK`

#[path = "installed/common.rs"]
mod common;

use db_core::{ObjectType, QueryCapability};
use i_slint_backend_testing::ElementHandle;
use installed_surfaces::spawn_anytype_fixture;
use slint::platform::PointerEventButton;

pub fn plg_atp_610_201_anytype_mcp_connector() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    slint::spawn_local(async move {
        let session = common::Session::open();
        let (base_url, code) = session
            .runtime
            .block_on(spawn_anytype_fixture())
            .expect("anytype fixture");
        session.window.set_atp_base_url(base_url.into());
        session.window.set_atp_code(code.into());
        session.show_panel("atp");
        let buttons: Vec<_> =
            ElementHandle::find_by_accessible_label(&session.window, "PLG.ATP.610.201.DSK")
                .collect();
        assert_eq!(buttons.len(), 1);
        buttons[0].single_click(PointerEventButton::Left).await;
        let status = session.window.get_atp_status().to_string();
        assert!(
            status.starts_with("mcp:anytype_list_spaces+anytype_search_objects;"),
            "{status}"
        );
        assert!(!status.starts_with("error:"));
        let notes = session
            .vault
            .query_objects(
                "space-personal-vault",
                Some(&ObjectType::Note),
                &[],
                Some(&QueryCapability::owner()),
            )
            .unwrap();
        assert!(!notes.is_empty());
        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}
