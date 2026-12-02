//! Dewey: `CVS.SCM.220.204.DSK` — a collection remembers its own default template.

#[path = "support/sprint22.rs"]
mod support;

use std::collections::BTreeMap;

use central_shell::Sprint22Surface;
use db_core::sprint22::joined_titles;
use db_core::{ObjectType, PropertyValue, QueryCapability, VaultManager, SOURCE_TEMPLATE_ID_KEY};
use support::{drive, show, SPACE};

pub fn cvs_scm_220_204_collection_default_template() {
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
    let collection = vault
        .create_collection_object(SPACE, "Pins", &[])
        .expect("collection");
    vault
        .set_collection_default_template(&collection.id, &template.id)
        .expect("default");
    assert_eq!(
        vault
            .collection_default_template(&collection.id)
            .expect("read default"),
        template.id
    );
    let row = vault
        .create_row_in_collection(&collection.id, "Follow up", Some(&owner))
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
    let members = vault
        .collection_members(&collection.id, Some(&owner))
        .expect("members");
    assert_eq!(joined_titles(&members), "Follow up");
    let summary = format!(
        "type:task|template:{}|title:Follow up|starter:weekly|members:Follow up",
        template.id
    );
    let expected = summary.clone();
    drive(move |window| async move {
        show(
            &window,
            Sprint22Surface {
                collection_template: summary,
                ..Sprint22Surface::default()
            },
            "CVS.SCM.220.204.DSK",
            &expected,
        )
    });
}
