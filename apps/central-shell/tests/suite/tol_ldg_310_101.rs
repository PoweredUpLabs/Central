//! Dewey: `TOL.LDG.310.101.DSK` — Net worth and budget bento card.

use i_slint_backend_testing::ElementHandle;
use slint::ComponentHandle;
use tool_ledger_finance::{format_cents, net_worth_budget, AccountKind, BudgetAccountSnapshot};

pub fn tol_ldg_310_101_net_worth_budget_bento() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    slint::spawn_local(async move {
        let card = net_worth_budget(&[
            BudgetAccountSnapshot {
                name: "Checking".into(),
                kind: AccountKind::Asset,
                balance_cents: 1_000_000,
                budget_limit_cents: None,
            },
            BudgetAccountSnapshot {
                name: "Card".into(),
                kind: AccountKind::Liability,
                balance_cents: 100_000,
                budget_limit_cents: None,
            },
            BudgetAccountSnapshot {
                name: "Software".into(),
                kind: AccountKind::Expense,
                balance_cents: 50_000,
                budget_limit_cents: Some(200_000),
            },
        ]);
        let window = central_shell::TolLedgerTools::new().expect("ledger window");
        window
            .window()
            .set_size(slint::LogicalSize::new(1040.0, 960.0));
        let state = window.global::<central_shell::TolLedgerState>();
        state.set_net_cents(card.net_worth_cents.to_string().into());
        state.set_budget_cents(card.budget_cents.to_string().into());
        state.set_remaining_cents(card.remaining_cents.to_string().into());
        state.set_net_label(format_cents(card.net_worth_cents).into());
        state.set_budget_label(format_cents(card.budget_cents).into());
        state.set_remaining_label(format_cents(card.remaining_cents).into());
        window.show().unwrap();

        let card_el: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "TOL.LDG.310.101.DSK").collect();
        assert_eq!(card_el.len(), 1);
        assert_eq!(
            card_el[0].accessible_value().as_deref(),
            Some("net:900000|budget:200000|remaining:150000")
        );
        assert_eq!(
            card_el[0].accessible_description().as_deref(),
            Some("$9000.00")
        );
        assert_eq!(
            card.accessible_value(),
            "net:900000|budget:200000|remaining:150000"
        );
        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}
