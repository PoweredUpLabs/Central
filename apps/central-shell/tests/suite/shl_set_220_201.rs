//! Dewey: `SHL.SET.220.201.DSK` — reset / wipe local vault.

use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

pub fn shl_set_220_201_reset_wipe_local_vault() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralWin11Shell::new().expect("shell window");
        window.show().unwrap();
        let wiped = Arc::new(AtomicBool::new(false));
        let flag = wiped.clone();
        window
            .global::<central_shell::CentralUiBridge>()
            .on_reset_vault(move || {
                flag.store(true, Ordering::SeqCst);
            });

        let opener: Vec<_> =
            ElementHandle::find_by_element_id(&window, "CentralWin11Shell::open-settings")
                .collect();
        opener[0].single_click(PointerEventButton::Left).await;

        let reset: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.SET.220.201.DSK").collect();
        assert_eq!(reset.len(), 1);
        assert_eq!(reset[0].accessible_value().as_deref(), Some("armed"));
        reset[0].single_click(PointerEventButton::Left).await;
        assert!(!wiped.load(Ordering::SeqCst), "first click arms confirm");

        let confirm: Vec<_> =
            ElementHandle::find_by_element_id(&window, "CentralWin11Shell::confirm-wipe").collect();
        assert_eq!(confirm.len(), 1);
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
