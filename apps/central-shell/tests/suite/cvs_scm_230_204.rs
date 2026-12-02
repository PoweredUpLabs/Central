//! Dewey: `CVS.SCM.230.204.DSK` — a property default and a maximum number of values.

#[path = "support/sprint22.rs"]
mod support;

use central_shell::Sprint22Surface;
use db_core::sprint22::{LimitedWrite, PropertyConstraint};
use db_core::{ObjectType, PropertyValue, QueryCapability, VaultManager};
use support::{drive, show, SPACE};

pub fn cvs_scm_230_204_default_and_max_values() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let owner = QueryCapability::owner();
    vault
        .set_property_constraint(
            SPACE,
            &PropertyConstraint {
                key: "lane".to_string(),
                default_value: Some(PropertyValue::Select("Todo".to_string())),
                max_values: None,
            },
        )
        .expect("lane");
    vault
        .set_property_constraint(
            SPACE,
            &PropertyConstraint {
                key: "tags".to_string(),
                default_value: None,
                max_values: Some(2),
            },
        )
        .expect("tags");
    let note = vault
        .create_object(SPACE, ObjectType::Note, "Slip", None)
        .expect("note");
    let applied = vault.apply_property_defaults(&note.id).expect("defaults");
    assert_eq!(
        applied.public_properties.get("lane"),
        Some(&PropertyValue::Select("Todo".to_string()))
    );
    match vault
        .write_limited_multi(&note.id, "tags", &["red".to_string(), "blue".to_string()])
        .expect("store")
    {
        LimitedWrite::Stored(values) => {
            assert_eq!(values, vec!["red".to_string(), "blue".to_string()]);
        }
        other => panic!("expected a stored write, got {other:?}"),
    }
    match vault
        .write_limited_multi(
            &note.id,
            "tags",
            &["red".to_string(), "blue".to_string(), "green".to_string()],
        )
        .expect("reject")
    {
        LimitedWrite::Rejected {
            max,
            attempted,
            stored,
        } => {
            assert_eq!(max, 2);
            assert_eq!(attempted, 3);
            assert_eq!(stored, vec!["red".to_string(), "blue".to_string()]);
        }
        other => panic!("expected a rejected write, got {other:?}"),
    }
    let notes = vault
        .query_objects(SPACE, Some(&ObjectType::Note), &[], Some(&owner))
        .expect("notes");
    let row = notes
        .iter()
        .find(|doc| doc.id == note.id)
        .expect("note row");
    assert_eq!(
        row.public_properties.get("tags"),
        Some(&PropertyValue::MultiSelect(vec![
            "red".to_string(),
            "blue".to_string()
        ]))
    );
    let summary = "default:Todo|max:2|applied:Todo|stored:red,blue|rejected:1".to_string();
    let expected = summary.clone();
    drive(move |window| async move {
        show(
            &window,
            Sprint22Surface {
                property_limits: summary,
                ..Sprint22Surface::default()
            },
            "CVS.SCM.230.204.DSK",
            &expected,
        )
    });
}
