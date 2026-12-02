//! Dewey: `CVS.QRY.210.105.DSK` — column summaries for count, empty, and numbers.

#[path = "support/sprint22.rs"]
mod support;

use central_shell::Sprint22Surface;
use db_core::sprint22::summarize_column;
use db_core::{ObjectType, PropertyValue, QueryCapability, VaultManager};
use support::{drive, show, SPACE};

fn task_amount(vault: &VaultManager, title: &str, amount: Option<f64>) {
    let doc = vault
        .create_object(SPACE, ObjectType::Task, title, Some("Todo"))
        .expect(title);
    if let Some(amount) = amount {
        vault
            .set_typed_property(&doc.id, "amount", PropertyValue::Number(amount), true)
            .expect("amount");
    }
}

pub fn cvs_qry_210_105_column_summaries() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let owner = QueryCapability::owner();
    task_amount(&vault, "Apple", Some(10.0));
    task_amount(&vault, "Mango", Some(2.0));
    task_amount(&vault, "Pear", None);
    let docs = vault
        .query_objects(SPACE, Some(&ObjectType::Task), &[], Some(&owner))
        .expect("tasks");
    assert_eq!(docs.len(), 3);
    let summary = summarize_column(&docs, "amount");
    assert_eq!(
        summary.label(),
        "count:2|empty:1|sum:12|average:6|median:6|minimum:2|maximum:10"
    );
    let text = summary.label();
    let expected = text.clone();
    drive(move |window| async move {
        show(
            &window,
            Sprint22Surface {
                totals: text,
                ..Sprint22Surface::default()
            },
            "CVS.QRY.210.105.DSK",
            &expected,
        )
    });
}
