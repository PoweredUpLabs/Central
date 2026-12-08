//! Dewey: `SHL.HST.010.003.DSK` — typography and icon font loader, driven by the
//! Font picker on Settings · Editor (`SHL.SET.070.004.DSK`, feature `SHL.SET.210.203`).

use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;

pub fn shl_hst_010_003_typography_and_icon_loader() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralShell::new().expect("shell window");
        window.show().unwrap();
        let catalog = central_shell::load_shell_font_catalog();
        let bridge = window.global::<central_shell::CentralUiBridge>();
        bridge.set_icon_count(catalog.icon_count as i32);

        let opener: Vec<_> =
            ElementHandle::find_by_element_id(&window, "CentralShell::open-settings").collect();
        opener[0].single_click(PointerEventButton::Left).await;
        ElementHandle::find_by_accessible_label(&window, "SHL.SET.070.004.DSK-nav")
            .next()
            .expect("Editor page")
            .single_click(PointerEventButton::Left)
            .await;

        // Settings · Editor: the Font picker (SHL.SET.210.203) drives the font loader.
        let loader: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.HST.010.003.DSK").collect();
        assert_eq!(loader.len(), 1);
        assert_eq!(loader[0].accessible_value().as_deref(), Some("unloaded"));
        let fonts: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.SET.210.203.DSK").collect();
        let names: Vec<String> = fonts
            .iter()
            .map(|f| f.accessible_value().unwrap_or_default().to_string())
            .collect();
        assert_eq!(names, ["Sans serif", "Monospace"]);

        fonts[0].single_click(PointerEventButton::Left).await;
        let loaded = loader[0].accessible_value().unwrap().to_string();
        assert_eq!(loaded, "JetBrainsMono NF|Material Symbols|17");
        assert_eq!(bridge.get_ui_font_family().as_str(), "JetBrainsMono NF");
        assert!(bridge.get_fonts_loaded());

        fonts[1].single_click(PointerEventButton::Left).await;
        assert_eq!(
            loader[0].accessible_value().as_deref(),
            Some("monospace|Material Symbols|17")
        );
        assert_eq!(bridge.get_ui_font_family().as_str(), "monospace");
        assert_eq!(fonts[1].accessible_checked(), Some(true));

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
