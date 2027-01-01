//! Dewey: `SHL.SHR.410.101.DSK` — Share menu B (Home).

use slint::platform::PointerEventButton;
use slint::ComponentHandle;

pub fn shl_shr_410_101_marketplace_hidden_when_disabled() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralShell::new().expect("shell window");
        window.show().unwrap();
        window
            .window()
            .set_size(slint::LogicalSize::new(1280.0, 800.0));
        let bridge = window.global::<central_shell::CentralUiBridge>();
        assert_eq!(
            bridge.get_marketplace_enabled(),
            ui_bridge::MARKETPLACE_ENABLED
        );
        assert!(!bridge.get_marketplace_enabled());

        bridge.set_selected_template_id("tmpl-demo".into());

        let share: Vec<_> = dewey_select(&window, "SHL.TOP.140.401.DSK@!grant");
        assert_eq!(share.len(), 1);
        share[0].single_click(PointerEventButton::Left).await;

        assert_eq!(
            dewey_select(&window, "SHL.SHR.410.101.DSK@publish-marketplace").len(),
            0,
            "marketplace publish stays hidden while marketplace_enabled is false"
        );
        assert_eq!(
            dewey_select(&window, "SHL.SHR.410.101.DSK@publish-web").len(),
            1
        );
        assert_eq!(
            dewey_select(&window, "SHL.SHR.410.101.DSK@open-permissions").len(),
            1
        );

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}

include!("support/dewey_select.rs");
