//! Dewey: `SHL.SET.220.101.DSK` — Ed25519 identity / vault key inspector.

use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;

pub fn shl_set_220_101_ed25519_vault_key_inspector() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralWin11Shell::new().expect("shell window");
        window.show().unwrap();
        let bridge = window.global::<central_shell::CentralUiBridge>();
        let public_key = "ab".repeat(32);
        assert_eq!(public_key.len(), 64);
        bridge.set_profile_username("ed25519:ababcdab…".into());
        bridge.set_vault_public_key(public_key.clone().into());

        let opener: Vec<_> =
            ElementHandle::find_by_element_id(&window, "CentralWin11Shell::open-settings")
                .collect();
        opener[0].single_click(PointerEventButton::Left).await;

        let identity: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.SET.220.101.DSK").collect();
        assert_eq!(identity.len(), 1);
        assert_eq!(
            identity[0].accessible_value().as_deref(),
            Some(public_key.as_str())
        );
        assert!(identity[0].size().height > 20.0);

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
