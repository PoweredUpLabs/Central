//! Dewey: `SHL.HST.010.003.DSK` — typography and icon font loader.

use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;

#[test]
fn shl_hst_010_003_typography_and_icon_loader() {
    i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralWin11Shell::new().expect("shell window");
        window.show().unwrap();
        let catalog = central_shell::load_shell_font_catalog();
        let bridge = window.global::<central_shell::CentralUiBridge>();
        bridge.set_icon_count(catalog.icon_count as i32);

        let opener: Vec<_> =
            ElementHandle::find_by_element_id(&window, "CentralWin11Shell::open-settings")
                .collect();
        opener[0].single_click(PointerEventButton::Left).await;

        let loader: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.HST.010.003.DSK").collect();
        assert_eq!(loader.len(), 1);
        assert_eq!(loader[0].accessible_value().as_deref(), Some("unloaded"));

        loader[0].single_click(PointerEventButton::Left).await;
        let loaded = loader[0].accessible_value().unwrap().to_string();
        assert_eq!(loaded, "JetBrainsMono NF|Material Symbols|17");
        assert_eq!(bridge.get_ui_font_family().as_str(), "JetBrainsMono NF");
        assert!(bridge.get_fonts_loaded());

        loader[0].single_click(PointerEventButton::Left).await;
        assert_eq!(
            loader[0].accessible_value().as_deref(),
            Some("monospace|Material Symbols|17")
        );
        assert_eq!(bridge.get_ui_font_family().as_str(), "monospace");

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
