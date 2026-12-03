//! Dewey: `TOL.LDG.110.201.DSK` — Inject Transaction, BudgetAccount, and Receipt schemas.

use db_core::schema::SchemaRegistry;
use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;
use tool_ledger_finance::inject_ledger_schemas;

pub fn tol_ldg_110_201_inject_transaction_budget_receipt_schemas() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    slint::spawn_local(async move {
        let mut registry = SchemaRegistry::default();
        let summary = inject_ledger_schemas(&mut registry);
        let window = central_shell::TolLedgerTools::new().expect("ledger window");
        window
            .window()
            .set_size(slint::LogicalSize::new(1040.0, 960.0));
        let state = window.global::<central_shell::TolLedgerState>();
        state.set_schema_summary(summary.as_str().into());
        window.show().unwrap();

        let control: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "TOL.LDG.110.201.DSK").collect();
        assert_eq!(control.len(), 1);
        assert_eq!(control[0].accessible_value().as_deref(), Some("pending"));
        control[0].single_click(PointerEventButton::Left).await;
        assert!(state.get_schemas_injected());
        assert_eq!(
            control[0].accessible_value().as_deref(),
            Some("Transaction|BudgetAccount|Receipt")
        );
        assert_eq!(summary, "Transaction|BudgetAccount|Receipt");
        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}
