//! Dewey: `TOL.BIL.210.201.DSK` — Mount InvoicePreview / billing board.

use i_slint_backend_testing::ElementHandle;
use slint::{ComponentHandle, ModelRc, VecModel};
use std::rc::Rc;
use tool_billbot::{invoice_object, mount_invoice_preview};

pub fn tol_bil_210_201_mount_invoice_preview() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    slint::spawn_local(async move {
        let docs = vec![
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
        ];
        let board = mount_invoice_preview("space-personal-vault", &docs);
        let rows = board
            .rows
            .iter()
            .map(|row| central_shell::TolInvoiceRow {
                invoice_number: row.invoice_number.as_str().into(),
                client_id: row.client_id.as_str().into(),
                status: row.status.as_str().into(),
                total_cents: row.total_cents.to_string().into(),
                total_label: row.total_label.as_str().into(),
            })
            .collect::<Vec<_>>();
        let window = central_shell::TolBillbotTools::new().expect("billbot window");
        window
            .window()
            .set_size(slint::LogicalSize::new(1040.0, 960.0));
        let state = window.global::<central_shell::TolBillbotState>();
        state.set_invoice_rows(ModelRc::from(Rc::new(VecModel::from(rows))));
        window.show().unwrap();

        let view: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "TOL.BIL.210.201.DSK").collect();
        assert_eq!(view.len(), 1);
        assert_eq!(
            view[0].accessible_value().as_deref(),
            Some("INV-1042|Sent|180000|rows:3")
        );
        assert_eq!(
            view[0].accessible_description().as_deref(),
            Some("INV-1042 · $1800.00")
        );
        assert_eq!(board.accessible_value(), "INV-1042|Sent|180000|rows:3");
        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}
