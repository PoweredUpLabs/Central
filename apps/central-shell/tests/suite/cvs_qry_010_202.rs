//! Dewey: `CVS.QRY.010.202.DSK` — a row created in a view uses that view's type and template.

#[path = "support/sprint22.rs"]
mod support;

use std::collections::BTreeMap;

use central_shell::Sprint22Surface;
use db_core::sprint22::ViewCreateDefaults;
use db_core::{ObjectType, PropertyValue, QueryCapability, VaultManager, SOURCE_TEMPLATE_ID_KEY};
use support::{drive, show, SPACE};

pub fn cvs_qry_010_202_row_uses_view_default_type_and_template() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let owner = QueryCapability::owner();
    let mut content = BTreeMap::new();
    content.insert(
        "starter".to_string(),
        PropertyValue::Text("weekly".to_string()),
    );
    let template = vault
        .create_type_template(SPACE, "task", "Weekly", content, false)
        .expect("template");
    let view = vault
        .create_object(SPACE, ObjectType::View, "Tasks", None)
        .expect("view");
    vault
        .save_view_defaults(
            &view.id,
            &ViewCreateDefaults {
                object_type: ObjectType::Task,
                template_id: template.id.clone(),
            },
        )
        .expect("defaults");
    let row = vault
        .create_row_in_view(&view.id, "Follow up", Some(&owner))
        .expect("row");
    assert_eq!(row.object_type, ObjectType::Task);
    assert_eq!(row.title(), "Follow up");
    assert_eq!(
        row.public_properties
            .get(SOURCE_TEMPLATE_ID_KEY)
            .and_then(PropertyValue::as_text),
        Some(template.id.as_str())
    );
    assert_eq!(
        row.public_properties
            .get("starter")
            .and_then(PropertyValue::as_text),
        Some("weekly")
    );
    let summary = format!(
        "type:task|template:{}|title:Follow up|starter:weekly",
        template.id
    );
    let expected = summary.clone();
    drive(move |window| async move {
        show(
            &window,
            Sprint22Surface {
                new_row: summary,
                ..Sprint22Surface::default()
            },
            "CVS.QRY.010.202.DSK",
            &expected,
        )
    });
}
