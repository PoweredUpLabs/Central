//! Dewey: `TOL.BIL.510.501.DSK` — Register the generate_invoice MCP tool.

use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;
use tool_billbot::{
    invoice_total_cents, BillbotMcpRegistry, GenerateInvoiceRequest, GENERATE_INVOICE,
};

pub fn tol_bil_510_501_register_generate_invoice() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    slint::spawn_local(async move {
        let request = GenerateInvoiceRequest {
            invoice_id: "invoice-1042".into(),
            space_id: "space-personal-vault".into(),
            invoice_number: "INV-1042".into(),
            client_id: "client-northwind".into(),
            hourly_rate_cents: 15_000,
            billable_minutes: 120,
            issued_at_ms: 1_700_000_000_000,
        };
        let mut registry = BillbotMcpRegistry::default();
        registry.register_generate_invoice();
        let doc = registry.generate_invoice(&request).unwrap();
        let total = invoice_total_cents(&doc).unwrap();
        let window = central_shell::TolBillbotTools::new().expect("billbot window");
        window
            .window()
            .set_size(slint::LogicalSize::new(1040.0, 960.0));
        let state = window.global::<central_shell::TolBillbotState>();
        state.set_tool_name(GENERATE_INVOICE.into());
        state.set_pending_total(total.to_string().into());
        window.show().unwrap();

        let control: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "TOL.BIL.510.501.DSK").collect();
        assert_eq!(control.len(), 1);
        assert_eq!(
            control[0].accessible_value().as_deref(),
            Some("unregistered")
        );
        control[0].single_click(PointerEventButton::Left).await;
        assert!(state.get_tool_registered());
        assert_eq!(
            control[0].accessible_value().as_deref(),
            Some("generate_invoice|30000")
        );
        assert_eq!(
            BillbotMcpRegistry::accessible_value(total),
            "generate_invoice|30000"
        );
        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}
