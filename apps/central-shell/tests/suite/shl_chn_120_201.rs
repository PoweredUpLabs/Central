//! Dewey: `SHL.CHN.120.201.DSK` — Pepper HQ pin.

use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;

pub fn shl_chn_120_201_pepper_hq_pin() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralWin11Shell::new().expect("shell window");
        window.show().unwrap();
        let bridge = window.global::<central_shell::CentralUiBridge>();
        bridge.set_channels_active_pin("command_center".into());
        let space_before = bridge.get_active_space_id().to_string();

        // Pepper HQ stays absent until Sprint 33 turns AI on.
        assert!(
            ElementHandle::find_by_accessible_label(&window, "SHL.CHN.120.201.DSK")
                .next()
                .is_none()
        );
        window
            .global::<central_shell::Sprint33Bridge>()
            .set_ai_enabled(true);

        let pin: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.CHN.120.201.DSK").collect();
        assert_eq!(pin.len(), 1);
        assert_eq!(
            pin[0].accessible_label().as_deref(),
            Some("SHL.CHN.120.201.DSK")
        );
        assert_eq!(pin[0].accessible_checked(), Some(false));

        pin[0].single_click(PointerEventButton::Left).await;
        assert_eq!(bridge.get_channels_active_pin().as_str(), "pepper_hq");
        assert_eq!(pin[0].accessible_checked(), Some(true));
        assert_eq!(bridge.get_active_space_id().as_str(), space_before);

        let command: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.CHN.110.201.DSK").collect();
        assert_eq!(command[0].accessible_checked(), Some(false));

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
