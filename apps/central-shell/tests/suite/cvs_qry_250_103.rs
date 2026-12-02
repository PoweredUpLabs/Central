//! Dewey: `CVS.QRY.250.103.DSK` — a list row is one line, or a title with a description.

#[path = "support/sprint22.rs"]
mod support;

use central_shell::Sprint22Surface;
use db_core::sprint22::{list_row_label, ListRowStyle};
use db_core::{ObjectType, PropertyValue, VaultManager};
use support::{drive, show, SPACE};

pub fn cvs_qry_250_103_list_row_single_or_description() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let apple = vault
        .create_object(SPACE, ObjectType::Task, "Apple", Some("Todo"))
        .expect("apple");
    let apple = vault
        .set_typed_property(
            &apple.id,
            "description",
            PropertyValue::Text("A fruit".to_string()),
            true,
        )
        .expect("description");
    let single = list_row_label(&apple, ListRowStyle::SingleLine);
    let both = list_row_label(&apple, ListRowStyle::TitleAndDescription);
    assert_eq!(single, "single:Apple");
    assert_eq!(both, "title_description:Apple/A fruit");
    let view = vault
        .create_object(SPACE, ObjectType::View, "List", None)
        .expect("view");
    vault
        .save_list_style(&view.id, ListRowStyle::TitleAndDescription)
        .expect("save style");
    assert_eq!(
        vault.list_style(&view.id).expect("style"),
        ListRowStyle::TitleAndDescription
    );
    let summary = format!("{single}|{both}");
    let expected = summary.clone();
    drive(move |window| async move {
        show(
            &window,
            Sprint22Surface {
                list_row: summary,
                ..Sprint22Surface::default()
            },
            "CVS.QRY.250.103.DSK",
            &expected,
        )
    });
}
