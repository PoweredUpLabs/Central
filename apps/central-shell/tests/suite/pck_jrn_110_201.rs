//! Dewey: `PCK.JRN.110.201.DSK`

#[path = "installed/common.rs"]
mod common;

use db_core::ObjectType;
use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;

pub fn pck_jrn_110_201_second_brain_journal_templates() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    slint::spawn_local(async move {
        let session = common::Session::open();
        session.show_panel("jrn");
        let buttons: Vec<_> =
            ElementHandle::find_by_accessible_label(&session.window, "PCK.JRN.110.201.DSK")
                .collect();
        assert_eq!(buttons.len(), 1);
        buttons[0].single_click(PointerEventButton::Left).await;
        assert_eq!(
            session.window.get_jrn_status().as_str(),
            "injected:pack-second-brain-journal;templates:daily-log,weekly-review,source-note"
        );
        let layout = session
            .vault
            .indexer()
            .get_type_layout(
                "space-personal-vault",
                &ObjectType::Custom("journal_entry".to_string()),
            )
            .unwrap()
            .unwrap();
        assert_eq!(layout.template_ids.len(), 3);
        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}
