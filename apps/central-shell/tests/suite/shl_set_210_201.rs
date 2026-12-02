//! Dewey: `SHL.SET.210.201.DSK` — appearance / M3 accent theme.

use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;

pub fn shl_set_210_201_appearance_accent_theme() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralWin11Shell::new().expect("shell window");
        window.show().unwrap();
        let bridge = window.global::<central_shell::CentralUiBridge>();
        let opener: Vec<_> =
            ElementHandle::find_by_element_id(&window, "CentralWin11Shell::open-settings")
                .collect();
        opener[0].single_click(PointerEventButton::Left).await;

        let accent: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.SET.210.201.DSK").collect();
        assert_eq!(accent.len(), 1);
        assert_eq!(
            accent[0].accessible_value().as_deref(),
            Some("blue|#3B82F6")
        );

        accent[0].single_click(PointerEventButton::Left).await;
        assert_eq!(
            accent[0].accessible_value().as_deref(),
            Some("violet|#8B5CF6")
        );
        assert_eq!(bridge.get_accent_theme().as_str(), "violet");

        accent[0].single_click(PointerEventButton::Left).await;
        assert_eq!(bridge.get_accent_theme().as_str(), "teal");
        assert_eq!(bridge.get_accent_hex().as_str(), "#14B8A6");

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
