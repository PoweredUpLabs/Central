//! Dewey: `TOL.BIL.350.201.DSK` — `/invoice` slash embed.

use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;
use tool_billbot::parse_invoice_slash;

pub fn tol_bil_350_201_invoice_slash_embed() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    slint::spawn_local(async move {
        let embed = parse_invoice_slash("/invoice INV-1042").unwrap();
        let window = central_shell::TolBillbotTools::new().expect("billbot window");
        window
            .window()
            .set_size(slint::LogicalSize::new(1040.0, 960.0));
        let state = window.global::<central_shell::TolBillbotState>();
        state.set_draft_invoice_ref(embed.invoice_ref.as_str().into());
        window.show().unwrap();

        let control: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "TOL.BIL.350.201.DSK").collect();
        assert_eq!(control.len(), 1);
        assert_eq!(control[0].accessible_value().as_deref(), Some("closed"));
        control[0].single_click(PointerEventButton::Left).await;
        assert!(state.get_embed_open());
        assert_eq!(
            control[0].accessible_value().as_deref(),
            Some("/invoice|INV-1042")
        );
        assert_eq!(
            control[0].accessible_description().as_deref(),
            Some("/invoice INV-1042")
        );
        assert_eq!(embed.accessible_value(), "/invoice|INV-1042");
        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}
