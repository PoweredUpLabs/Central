//! Dewey: `SHL.HST.020.001.MOB` — adaptive mobile bottom navigation.

use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;

pub fn shl_hst_020_001_mobile_bottom_navigation() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralShell::new().expect("shell window");
        window.show().unwrap();

        let hidden: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.HST.020.001.MOB").collect();
        assert!(
            hidden.is_empty(),
            "bottom nav stays hidden at the desktop window size"
        );

        window
            .window()
            .set_size(slint::LogicalSize::new(390.0, 844.0));
        let bridge = window.global::<central_shell::CentralUiBridge>();

        // The bar itself; its four buttons share the code with a tab name as value.
        let nav: Vec<_> = ElementHandle::find_by_accessible_label(&window, "SHL.HST.020.001.MOB")
            .filter(|e| {
                e.accessible_role() != Some(i_slint_backend_testing::AccessibleRole::Button)
            })
            .collect();
        assert_eq!(nav.len(), 1, "mobile bottom nav should appear");
        let value = nav[0].accessible_value().unwrap().to_string();
        assert!(value.contains("home|spaces|search|settings"), "{value}");
        assert!(
            nav[0].size().height >= 48.0,
            "nav height {}",
            nav[0].size().height
        );
        assert!(
            nav[0].size().width >= 300.0,
            "nav width {}",
            nav[0].size().width
        );

        let channels: Vec<_> =
            ElementHandle::find_by_element_id(&window, "CentralShell::zone-channels").collect();
        assert!(
            channels[0].size().width < 2.0,
            "desktop rails hide on the mobile width, got {}",
            channels[0].size().width
        );

        let settings: Vec<_> =
            ElementHandle::find_by_element_id(&window, "CentralShell::mobile-nav-settings")
                .collect();
        assert_eq!(settings.len(), 1);
        settings[0].single_click(PointerEventButton::Left).await;
        assert!(bridge.get_settings_modal_open());
        assert_eq!(bridge.get_mobile_nav_tab().as_str(), "settings");

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
