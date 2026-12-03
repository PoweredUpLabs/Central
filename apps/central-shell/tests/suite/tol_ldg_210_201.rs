//! Dewey: `TOL.LDG.210.201.DSK` — Mount the double-entry ledger view.

use i_slint_backend_testing::ElementHandle;
use slint::{ComponentHandle, ModelRc, VecModel};
use std::rc::Rc;
use tool_ledger_finance::{mount_double_entry_ledger, DoubleEntryPosting};

pub fn tol_ldg_210_201_mount_double_entry_ledger() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    slint::spawn_local(async move {
        let posting = DoubleEntryPosting {
            transaction_id: "txn-cloud".into(),
            description: "Cloud hosting".into(),
            debit_account: "Expenses:Software".into(),
            credit_account: "Assets:Checking".into(),
            debit_cents: 12_500,
            credit_cents: 12_500,
            posted_at_ms: 1_700_000_000_000,
        };
        let mounted = mount_double_entry_ledger("space-personal-vault", &[posting]).unwrap();
        let row = &mounted.rows[0];
        let window = central_shell::TolLedgerTools::new().expect("ledger window");
        window
            .window()
            .set_size(slint::LogicalSize::new(1040.0, 960.0));
        let state = window.global::<central_shell::TolLedgerState>();
        state.set_ledger_balanced(mounted.is_balanced);
        state.set_ledger_rows(ModelRc::from(Rc::new(VecModel::from(vec![
            central_shell::TolLedgerRow {
                description: row.description.as_str().into(),
                debit_account: row.debit_account.as_str().into(),
                credit_account: row.credit_account.as_str().into(),
                amount_cents: row.amount_cents.to_string().into(),
                amount_label: row.amount_label.as_str().into(),
            },
        ]))));
        window.show().unwrap();

        let view: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "TOL.LDG.210.201.DSK").collect();
        assert_eq!(view.len(), 1);
        assert_eq!(
            view[0].accessible_value().as_deref(),
            Some(mounted.accessible_value().as_str())
        );
        assert_eq!(
            mounted.accessible_value(),
            "balanced|Expenses:Software|Assets:Checking|12500|rows:1"
        );
        assert_eq!(
            view[0].accessible_description().as_deref(),
            Some("Cloud hosting")
        );
        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}
