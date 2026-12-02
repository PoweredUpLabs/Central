//! Dewey: `TOL.BIL.110.201.DSK` — Inject Invoice schemas.

use db_core::schema::SchemaRegistry;
use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;
use tool_billbot::inject_invoice_schemas;

pub fn tol_bil_110_201_inject_invoice_schemas() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    slint::spawn_local(async move {
        let mut registry = SchemaRegistry::default();
        let summary = inject_invoice_schemas(&mut registry);
        let window = central_shell::TolBillbotTools::new().expect("billbot window");
        window
            .window()
            .set_size(slint::LogicalSize::new(1040.0, 960.0));
        let state = window.global::<central_shell::TolBillbotState>();
        state.set_schema_summary(summary.as_str().into());
        window.show().unwrap();

        let control: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "TOL.BIL.110.201.DSK").collect();
        assert_eq!(control.len(), 1);
        assert_eq!(control[0].accessible_value().as_deref(), Some("pending"));
        control[0].single_click(PointerEventButton::Left).await;
        assert!(state.get_schemas_injected());
        assert_eq!(
            control[0].accessible_value().as_deref(),
            Some("Invoice|invoice_number|client_id|total_cents|status|issued_at")
        );
        assert_eq!(
            summary,
            "Invoice|invoice_number|client_id|total_cents|status|issued_at"
        );
        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}
