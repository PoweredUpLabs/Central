//! Dewey: `TOL.LDG.220.201.DSK` — Mount the receipt inspector.

use i_slint_backend_testing::ElementHandle;
use slint::ComponentHandle;
use tool_ledger_finance::{mount_receipt_inspector, receipt_object};

pub fn tol_ldg_220_201_mount_receipt_inspector() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    slint::spawn_local(async move {
        let receipt = receipt_object(
            "receipt-northwind",
            "space-personal-vault",
            "Northwind Market",
            4_820,
            "b3receiptscan",
        );
        let mounted = mount_receipt_inspector("space-personal-vault", &receipt).unwrap();
        let window = central_shell::TolLedgerTools::new().expect("ledger window");
        window
            .window()
            .set_size(slint::LogicalSize::new(1040.0, 960.0));
        let state = window.global::<central_shell::TolLedgerState>();
        state.set_receipt_merchant(mounted.merchant.as_str().into());
        state.set_receipt_total_cents(mounted.total_cents.to_string().into());
        state.set_receipt_total_label(mounted.total_label.as_str().into());
        state.set_receipt_scan_cid(mounted.scan_cid.as_str().into());
        window.show().unwrap();

        let view: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "TOL.LDG.220.201.DSK").collect();
        assert_eq!(view.len(), 1);
        assert_eq!(
            view[0].accessible_value().as_deref(),
            Some("Northwind Market|4820|b3receiptscan")
        );
        assert_eq!(view[0].accessible_description().as_deref(), Some("$48.20"));
        assert_eq!(
            mounted.accessible_value(),
            "Northwind Market|4820|b3receiptscan"
        );
        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}
