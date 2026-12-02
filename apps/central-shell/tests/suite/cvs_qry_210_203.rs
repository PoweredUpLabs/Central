//! Dewey: `CVS.QRY.210.203.DSK` — table columns shown, hidden, resized, wrapped, and dated.

#[path = "support/sprint22.rs"]
mod support;

use central_shell::Sprint22Surface;
use db_core::sprint22::{column_label, format_column_date, TableColumn};
use db_core::{ObjectType, VaultManager};
use support::{drive, show, SPACE};

pub fn cvs_qry_210_203_table_columns() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let view = vault
        .create_object(SPACE, ObjectType::View, "Table", None)
        .expect("view");
    let sample = db_core::utc_day_millis(2026, 10, 24);
    let columns = vec![
        TableColumn {
            key: "status".to_string(),
            shown: true,
            width: 160,
            wrap: true,
            date_display: "month_day".to_string(),
        },
        TableColumn {
            key: "notes".to_string(),
            shown: false,
            width: 90,
            wrap: false,
            date_display: String::new(),
        },
    ];
    assert_eq!(format_column_date(sample, "month_day"), "10-24");
    let summary = column_label(&columns, Some(sample));
    assert_eq!(
        summary,
        "status:shown:160:wrap:month_day:10-24|notes:hidden:90:plain:-"
    );
    vault
        .save_table_columns(&view.id, &columns)
        .expect("save columns");
    assert_eq!(vault.table_columns(&view.id).expect("load"), columns);

    let expected = summary.clone();
    drive(move |window| async move {
        show(
            &window,
            Sprint22Surface {
                columns: summary,
                ..Sprint22Surface::default()
            },
            "CVS.QRY.210.203.DSK",
            &expected,
        )
    });
}
