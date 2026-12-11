//! Dewey: `SHL.CHN.110.201.DSK` — Command Center pin is always present; plugin pins are separate.

use i_slint_backend_testing::ElementHandle;
use slint::ComponentHandle;

pub fn shl_chn_110_201_command_center_pin() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralShell::new().expect("shell");
        window.show().unwrap();
        let cc: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.CHN.110.201.DSK").collect();
        assert_eq!(cc.len(), 1);
        assert!(
            ElementHandle::find_by_accessible_label(&window, "SHL.CHN.120.201.DSK")
                .next()
                .is_none()
        );
        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}
