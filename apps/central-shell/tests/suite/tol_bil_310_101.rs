//! Dewey: `TOL.BIL.310.101.DSK` — Unpaid invoices bento widget.

use i_slint_backend_testing::ElementHandle;
use slint::ComponentHandle;
use tool_billbot::{invoice_object, unpaid_invoices};

pub fn tol_bil_310_101_unpaid_invoices_bento() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    slint::spawn_local(async move {
        let widget = unpaid_invoices(&[
            invoice_object(
                "invoice-1042",
                "space-personal-vault",
                "INV-1042",
                "client-northwind",
                180_000,
                "Sent",
                1,
            ),
            invoice_object(
                "invoice-1043",
                "space-personal-vault",
                "INV-1043",
                "client-contoso",
                60_000,
                "Overdue",
                2,
            ),
            invoice_object(
                "invoice-1044",
                "space-personal-vault",
                "INV-1044",
                "client-fabrikam",
                5_000,
                "Paid",
                3,
            ),
        ]);
        let window = central_shell::TolBillbotTools::new().expect("billbot window");
        window
            .window()
            .set_size(slint::LogicalSize::new(1040.0, 960.0));
        let state = window.global::<central_shell::TolBillbotState>();
        state.set_unpaid_count(widget.count.to_string().into());
        state.set_unpaid_total(widget.total_cents.to_string().into());
        state.set_unpaid_headline(widget.headline.as_str().into());
        state.set_unpaid_amount_label(widget.amount_label.as_str().into());
        window.show().unwrap();

        let card: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "TOL.BIL.310.101.DSK").collect();
        assert_eq!(card.len(), 1);
        assert_eq!(
            card[0].accessible_value().as_deref(),
            Some("count:2|total:240000")
        );
        assert_eq!(
            card[0].accessible_description().as_deref(),
            Some("$2400.00")
        );
        assert_eq!(widget.accessible_value(), "count:2|total:240000");
        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}
