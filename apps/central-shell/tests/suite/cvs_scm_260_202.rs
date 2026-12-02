//! Dewey: `CVS.SCM.260.202.DSK` — reuse a property, template, or view in another space the owner belongs to.

#[path = "support/sprint28.rs"]
mod support;

use std::collections::BTreeMap;

use central_shell::Sprint28Surface;
use db_core::sprint28::LibraryReuse;
use db_core::{
    FilterOperator, FilterPredicate, LibraryPropertyDraft, ObjectType, PropertyFormat,
    PropertyValue, SortOrder, SortRule, VaultManager,
};
use support::{drive, owner, show, SPACE};

pub fn cvs_scm_260_202_reuse_property_template_or_view_in_owner_space() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let cap = owner();
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let dest = vault.create_space("Studio", true).expect("space");
    let property = vault
        .define_library_property(
            SPACE,
            LibraryPropertyDraft {
                name: "Sprint Label".to_string(),
                format: PropertyFormat::Select,
                options: vec![db_core::SelectOptionPill {
                    option_id: "now".to_string(),
                    name: "Now".to_string(),
                    color_token: "green".to_string(),
                }],
                date_includes_time: false,
                relation_type_keys: Vec::new(),
                display_format: None,
                type_keys: vec!["task".to_string()],
            },
        )
        .expect("property");
    let mut content = BTreeMap::new();
    content.insert(
        "starter".to_string(),
        PropertyValue::Text("weekly".to_string()),
    );
    let template = vault
        .create_type_template(SPACE, "task", "Weekly", content, false)
        .expect("template");
    let filters = vec![FilterPredicate {
        property_key: "status".to_string(),
        operator: FilterOperator::Eq,
        value: PropertyValue::Select("Open".to_string()),
    }];
    let sorts = vec![SortRule {
        property_key: "priority".to_string(),
        order: SortOrder::Asc,
    }];
    let view = vault
        .save_sprint28_view(
            SPACE,
            None,
            "Open tasks",
            Some(&ObjectType::Task),
            &filters,
            &sorts,
            &["title".to_string()],
        )
        .expect("view");
    let refused = vault.reuse_in_owner_space(
        SPACE,
        "space-not-joined",
        LibraryReuse::Property,
        &property.key,
        Some(&cap),
    );
    assert!(refused.is_err());
    let copied_property = vault
        .reuse_in_owner_space(
            SPACE,
            &dest.space_id,
            LibraryReuse::Property,
            &property.key,
            Some(&cap),
        )
        .expect("reuse property");
    let copied_template = vault
        .reuse_in_owner_space(
            SPACE,
            &dest.space_id,
            LibraryReuse::Template,
            &template.id,
            Some(&cap),
        )
        .expect("reuse template");
    let copied_view = vault
        .reuse_in_owner_space(
            SPACE,
            &dest.space_id,
            LibraryReuse::View,
            &view.view_id,
            Some(&cap),
        )
        .expect("reuse view");
    let dest_property = vault
        .library_property(&dest.space_id, &copied_property.dest_id)
        .expect("load")
        .expect("property");
    assert_eq!(dest_property.name, "Sprint Label");
    assert_eq!(dest_property.options[0].name, "Now");
    let dest_template = vault
        .get_object(&copied_template.dest_id)
        .expect("load")
        .expect("template");
    assert_eq!(
        dest_template
            .public_properties
            .get("starter")
            .and_then(PropertyValue::as_text),
        Some("weekly")
    );
    assert_eq!(dest_template.space_id, dest.space_id);
    let dest_view = vault.read_shared_view(&copied_view.dest_id).expect("view");
    assert_eq!(dest_view.filters, filters);
    assert_eq!(dest_view.sorts, sorts);
    assert_eq!(dest_view.columns, vec!["title".to_string()]);
    assert_ne!(dest_view.view_id, view.view_id);
    let summary =
        "property:Sprint Label|template:weekly|view:Open tasks|foreign:refused".to_string();
    let expected = summary.clone();
    drive(move |window| async move {
        show(
            &window,
            Sprint28Surface {
                reuse: summary,
                ..Sprint28Surface::default()
            },
            "CVS.SCM.260.202.DSK",
            &expected,
        )
    });
}
