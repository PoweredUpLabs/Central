//! Dewey: `SHL.CHN.110.201.DSK` — Master Command Center pin.

use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;

pub fn shl_chn_110_201_command_center_pin() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralWin11Shell::new().expect("shell window");
        window.show().unwrap();
        let bridge = window.global::<central_shell::CentralUiBridge>();
        let space_before = bridge.get_active_space_id().to_string();

        let pin: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.CHN.110.201.DSK").collect();
        assert_eq!(pin.len(), 1);
        assert_eq!(
            pin[0].accessible_label().as_deref(),
            Some("SHL.CHN.110.201.DSK")
        );
        assert_eq!(pin[0].accessible_checked(), Some(false));

        pin[0].single_click(PointerEventButton::Left).await;
        assert_eq!(bridge.get_channels_active_pin().as_str(), "command_center");
        assert_eq!(pin[0].accessible_checked(), Some(true));
        assert_eq!(bridge.get_active_space_id().as_str(), space_before);

        // Pepper HQ is absent until Sprint 33 AI opt-in (`AGT.CMD.210.207.DSK`).
        let pepper_hidden: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.CHN.120.201.DSK").collect();
        assert!(pepper_hidden.is_empty());

        window
            .global::<central_shell::Sprint33Bridge>()
            .set_ai_enabled(true);
        let pepper: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.CHN.120.201.DSK").collect();
        assert_eq!(pepper.len(), 1);
        assert_eq!(pepper[0].accessible_checked(), Some(false));

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
