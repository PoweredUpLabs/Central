//! Dewey: `SHL.HST.010.002.DSK` — Material 3 surface tokens.

use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;

pub fn shl_hst_010_002_material3_surface_tokens() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralWin11Shell::new().expect("shell window");
        window.show().unwrap();
        let opener: Vec<_> =
            ElementHandle::find_by_element_id(&window, "CentralWin11Shell::open-settings")
                .collect();
        assert_eq!(opener.len(), 1);
        opener[0].single_click(PointerEventButton::Left).await;

        let tokens: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.HST.010.002.DSK").collect();
        assert_eq!(tokens.len(), 1);
        let value = tokens[0].accessible_value().unwrap().to_string();
        assert!(
            value.starts_with("#09090B|#111114|#1C1C21|#3B82F6"),
            "token strip {value}"
        );
        assert!(tokens[0].size().width > 40.0);

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
