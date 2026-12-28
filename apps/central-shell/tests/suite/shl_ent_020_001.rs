//! Dewey: `SHL.ENT.020.001` — elastic desktop resize + adaptive mobile bottom navigation.

use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;

fn near(actual: f32, expected: f32) -> bool {
    (actual - expected).abs() < 2.0
}

pub fn shl_ent_020_001_mobile_bottom_navigation() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralShell::new().expect("shell window");
        central_shell::apply_shell_initial_window_size(&window);
        window.show().unwrap();

        let contract: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.ENT.020.001.DSK").collect();
        assert_eq!(contract.len(), 1, "desktop resize contract marker");
        assert_eq!(
            contract[0].accessible_value().as_deref(),
            Some("elastic:min360x480")
        );

        // Default first-show size is a hint only; the window must grow past it (no Slint max cap).
        window
            .window()
            .set_size(slint::LogicalSize::new(2560.0, 1440.0));
        slint::platform::update_timers_and_animations();
        let win_size = window
            .window()
            .size()
            .to_logical(window.window().scale_factor());
        assert!(
            win_size.width >= 2550.0 && win_size.height >= 1430.0,
            "window stuck below ultra-wide size: {win_size:?}"
        );
        let frame: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.ENT.010.001.DSK").collect();
        assert_eq!(frame.len(), 1);
        assert!(
            near(frame[0].size().width, win_size.width),
            "shell frame width {} vs window {}",
            frame[0].size().width,
            win_size.width
        );
        // The shell's frame fills everything under the 44px title bar.
        assert!(
            near(frame[0].size().height, win_size.height - 44.0),
            "shell frame height {} vs window {}",
            frame[0].size().height,
            win_size.height
        );

        central_shell::apply_shell_initial_window_size(&window);
        slint::platform::update_timers_and_animations();

        let hidden: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.ENT.020.001.MOB").collect();
        assert!(
            hidden.is_empty(),
            "bottom nav stays hidden at the desktop window size"
        );

        window
            .window()
            .set_size(slint::LogicalSize::new(390.0, 844.0));
        let bridge = window.global::<central_shell::CentralUiBridge>();

        // The bar itself; its four buttons share the code with a tab name as value.
        let nav: Vec<_> = ElementHandle::find_by_accessible_label(&window, "SHL.ENT.020.001.MOB")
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
