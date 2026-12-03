//! Dewey: `SHL.TOP.130.201.DSK` — the top bar's New button opens Anytype's New object
//! dialog (`CVS.BLK.400.201.DSK`); a click outside the dialog, here on New again,
//! closes it.

use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;

pub fn shl_top_130_201_new_object_button() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralShell::new().expect("shell window");
        window.show().unwrap();
        window
            .window()
            .set_size(slint::LogicalSize::new(1680.0, 920.0));
        let bridge = window.global::<central_shell::CentralUiBridge>();

        let button: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.TOP.130.201.DSK").collect();
        assert_eq!(button.len(), 1);
        assert_eq!(button[0].accessible_value().as_deref(), Some("closed"));
        assert!(!bridge.get_quick_new_object_open());

        button[0].single_click(PointerEventButton::Left).await;
        assert!(bridge.get_quick_new_object_open());
        assert_eq!(button[0].accessible_value().as_deref(), Some("open"));
        let dialog: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "CVS.BLK.400.201.DSK").collect();
        assert!(!dialog.is_empty(), "New opens the New object dialog");

        button[0].single_click(PointerEventButton::Left).await;
        assert!(!bridge.get_quick_new_object_open());
        assert_eq!(button[0].accessible_value().as_deref(), Some("closed"));
        let dialog: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "CVS.BLK.400.201.DSK").collect();
        assert!(dialog.is_empty(), "the dialog closed");

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
