//! Dewey: `SHL.SET.210.201.DSK` — appearance / accent theme.

use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;

pub fn shl_set_210_201_appearance_accent_theme() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralShell::new().expect("shell window");
        window.show().unwrap();
        let bridge = window.global::<central_shell::CentralUiBridge>();
        let opener: Vec<_> =
            ElementHandle::find_by_element_id(&window, "CentralShell::open-settings").collect();
        opener[0].single_click(PointerEventButton::Left).await;
        ElementHandle::find_by_accessible_label(&window, "SHL.SET.070.003.DSK-nav")
            .next()
            .expect("settings page Appearance")
            .single_click(PointerEventButton::Left)
            .await;

        let accent: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.SET.210.201.DSK").collect();
        assert_eq!(accent.len(), 1);
        assert_eq!(
            accent[0].accessible_value().as_deref(),
            Some("blue|#3B82F6")
        );

        // One swatch per accent; the chosen one is checked.
        let swatches: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.SET.210.201.DSK-swatch")
                .collect();
        let names: Vec<String> = swatches
            .iter()
            .map(|s| s.accessible_value().unwrap_or_default().to_string())
            .collect();
        assert_eq!(names, ["blue", "violet", "teal", "rose"]);
        assert_eq!(swatches[0].accessible_checked(), Some(true));

        swatches[1].single_click(PointerEventButton::Left).await;
        assert_eq!(
            accent[0].accessible_value().as_deref(),
            Some("violet|#8B5CF6")
        );
        assert_eq!(bridge.get_accent_theme().as_str(), "violet");
        assert_eq!(swatches[1].accessible_checked(), Some(true));
        assert_eq!(swatches[0].accessible_checked(), Some(false));

        swatches[2].single_click(PointerEventButton::Left).await;
        assert_eq!(bridge.get_accent_theme().as_str(), "teal");
        assert_eq!(bridge.get_accent_hex().as_str(), "#14B8A6");

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
