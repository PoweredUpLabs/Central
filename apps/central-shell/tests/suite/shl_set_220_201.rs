//! Dewey: `SHL.SET.220.201.DSK` — remove (wipe) the local vault from Settings · Identity.

use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

pub fn shl_set_220_201_reset_wipe_local_vault() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralShell::new().expect("shell window");
        window.show().unwrap();
        let wiped = Arc::new(AtomicBool::new(false));
        let flag = wiped.clone();
        window
            .global::<central_shell::CentralUiBridge>()
            .on_reset_vault(move || {
                flag.store(true, Ordering::SeqCst);
            });

        let opener: Vec<_> =
            ElementHandle::find_by_element_id(&window, "CentralShell::open-settings").collect();
        opener[0].single_click(PointerEventButton::Left).await;
        // Settings opens on Identity (SHL.SET.070.002), where "Remove vault" lives.
        assert_eq!(
            window
                .global::<central_shell::SettingsUiBridge>()
                .get_settings_tab(),
            "identity"
        );

        let reset: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.SET.220.201.DSK").collect();
        assert_eq!(reset.len(), 1);
        assert_eq!(reset[0].accessible_value().as_deref(), Some("armed"));
        reset[0].single_click(PointerEventButton::Left).await;
        assert!(!wiped.load(Ordering::SeqCst), "first click arms confirm");

        // The row now asks; Cancel backs out, the same button confirms.
        let confirm: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.SET.220.201.DSK").collect();
        assert_eq!(confirm.len(), 1);
        assert_eq!(confirm[0].accessible_value().as_deref(), Some("confirm"));
        ElementHandle::find_by_accessible_label(&window, "SHL.SET.220.201.DSK-cancel")
            .next()
            .expect("cancel")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(confirm[0].accessible_value().as_deref(), Some("armed"));
        assert!(!wiped.load(Ordering::SeqCst), "cancel keeps the vault");
        confirm[0].single_click(PointerEventButton::Left).await;
        confirm[0].single_click(PointerEventButton::Left).await;
        assert!(wiped.load(Ordering::SeqCst), "confirm invokes reset_vault");
        assert!(!window
            .global::<central_shell::CentralUiBridge>()
            .get_settings_modal_open());

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
