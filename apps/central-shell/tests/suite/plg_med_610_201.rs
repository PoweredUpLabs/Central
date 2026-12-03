//! Dewey: `PLG.MED.610.201.DSK`

#[path = "installed/common.rs"]
mod common;

use db_core::{ObjectType, PropertyValue, QueryCapability};
use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;

pub fn plg_med_610_201_media_automation_ipc() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    slint::spawn_local(async move {
        let session = common::Session::open();
        session.show_panel("med");
        let buttons: Vec<_> =
            ElementHandle::find_by_accessible_label(&session.window, "PLG.MED.610.201.DSK")
                .collect();
        assert_eq!(buttons.len(), 1);
        buttons[0].single_click(PointerEventButton::Left).await;
        assert_eq!(
            session.window.get_med_status().as_str(),
            "executed:obs-scene;davinci-render"
        );
        let connectors = session
            .vault
            .query_objects(
                "space-personal-vault",
                Some(&ObjectType::Connector),
                &[],
                Some(&QueryCapability::owner()),
            )
            .unwrap();
        let detail = connectors[0]
            .public_properties
            .get("ipc_detail")
            .and_then(PropertyValue::as_text)
            .unwrap_or("");
        assert!(detail.contains("OBS scene switched"));
        assert!(detail.contains("DaVinci Resolve queued"));
        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}
