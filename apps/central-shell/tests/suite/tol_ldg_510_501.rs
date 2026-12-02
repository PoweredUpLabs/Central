//! Dewey: `TOL.LDG.510.501.DSK` — Register the categorize_transactions MCP tool.

use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;
use tool_ledger_finance::{DoubleEntryPosting, LedgerMcpRegistry, CATEGORIZE_TRANSACTIONS};

pub fn tol_ldg_510_501_register_categorize_transactions() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    slint::spawn_local(async move {
        let mut registry = LedgerMcpRegistry::default();
        registry.register_categorize_transactions();
        let outcome = registry
            .categorize_transactions(&[DoubleEntryPosting {
                transaction_id: "txn-cloud".into(),
                description: "Cloud hosting".into(),
                debit_account: "Expenses:Software".into(),
                credit_account: "Assets:Checking".into(),
                debit_cents: 12_500,
                credit_cents: 12_500,
                posted_at_ms: 1_000,
            }])
            .unwrap();
        let window = central_shell::TolLedgerTools::new().expect("ledger window");
        window
            .window()
            .set_size(slint::LogicalSize::new(1040.0, 960.0));
        let state = window.global::<central_shell::TolLedgerState>();
        state.set_tool_name(CATEGORIZE_TRANSACTIONS.into());
        state.set_pending_category(outcome.transactions[0].category.as_str().into());
        state.set_pending_deductible(
            if outcome.transactions[0].tax_deductible_1099 {
                "1099:yes"
            } else {
                "1099:no"
            }
            .into(),
        );
        window.show().unwrap();

        let control: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "TOL.LDG.510.501.DSK").collect();
        assert_eq!(control.len(), 1);
        assert_eq!(
            control[0].accessible_value().as_deref(),
            Some("unregistered")
        );
        control[0].single_click(PointerEventButton::Left).await;
        assert!(state.get_tool_registered());
        assert_eq!(
            control[0].accessible_value().as_deref(),
            Some("categorize_transactions|Software|1099:yes")
        );
        assert_eq!(
            outcome.accessible_value(),
            "categorize_transactions|Software|1099:yes"
        );
        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}
