//! Dewey: `CVS.DSH.310.101.DSK` — QuickCaptureCard.

use central_shell::dashboard::format_quick_capture;
use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;

pub fn cvs_dsh_310_101_quick_capture_card() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralWin11Shell::new().expect("shell window");
        let dash = window.global::<central_shell::CvsDsh>();
        dash.set_open(true);
        dash.set_capture_draft("Ship the brief".into());
        window
            .window()
            .set_size(slint::LogicalSize::new(1680.0, 920.0));
        window.show().unwrap();

        let card: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "CVS.DSH.310.101.DSK").collect();
        assert_eq!(card.len(), 1);
        assert_eq!(
            card[0].accessible_value().as_deref(),
            Some(format_quick_capture("").as_str())
        );

        let capture: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "Capture note").collect();
        assert_eq!(capture.len(), 1);
        capture[0].single_click(PointerEventButton::Left).await;

        assert_eq!(dash.get_captured_note().as_str(), "Ship the brief");
        assert_eq!(dash.get_capture_draft().as_str(), "");
        assert_eq!(
            card[0].accessible_value().as_deref(),
            Some(format_quick_capture("Ship the brief").as_str())
        );

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
