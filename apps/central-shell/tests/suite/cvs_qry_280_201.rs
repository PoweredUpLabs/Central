//! Dewey: `CVS.QRY.280.201.DSK` — manual order clears a conflicting sort. Empty values sort last.

#[path = "support/sprint28.rs"]
mod support;

use central_shell::Sprint28Surface;
use db_core::{
    FilterOperator, FilterPredicate, ObjectType, PropertyValue, SortOrder, SortRule, VaultManager,
};
use support::{drive, owner, show, tick, SPACE};

fn bucket(name: &str) -> FilterPredicate {
    FilterPredicate {
        property_key: "bucket".to_string(),
        operator: FilterOperator::Eq,
        value: PropertyValue::Select(name.to_string()),
    }
}

pub fn cvs_qry_280_201_manual_order_clears_conflicting_sort_and_empty_sorts_last() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let cap = owner();
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let gate_filter = vec![bucket("gate")];
    let view = vault
        .save_sprint28_view(
            SPACE,
            None,
            "Gate",
            Some(&ObjectType::Task),
            &gate_filter,
            &[],
            &[],
        )
        .expect("view");

    let soon = vault
        .create_object(SPACE, ObjectType::Task, "Soon", None)
        .expect("soon");
    let later = vault
        .create_object(SPACE, ObjectType::Task, "Later", None)
        .expect("later");
    let blank = vault
        .create_object(SPACE, ObjectType::Task, "Blank", None)
        .expect("blank");
    for id in [&soon.id, &later.id, &blank.id] {
        vault
            .set_typed_property(
                id,
                "bucket",
                PropertyValue::Select("gate".to_string()),
                true,
            )
            .expect("bucket");
    }
    vault
        .set_typed_property(&soon.id, "rank", PropertyValue::Number(1.0), true)
        .expect("soon rank");
    vault
        .set_typed_property(&later.id, "rank", PropertyValue::Number(2.0), true)
        .expect("later rank");

    let asc = vec![SortRule {
        property_key: "rank".to_string(),
        order: SortOrder::Asc,
    }];
    vault
        .save_sprint28_view(
            SPACE,
            Some(&view.view_id),
            "Gate",
            Some(&ObjectType::Task),
            &gate_filter,
            &asc,
            &[],
        )
        .expect("asc");
    let ascending = vault
        .ordered_view_rows(&view.view_id, Some(&cap))
        .expect("ascending");
    assert_eq!(ascending.basis, "sort");
    assert!(ascending.empty_last);
    assert_eq!(ascending.titles, vec!["Soon", "Later", "Blank"]);

    let desc = vec![SortRule {
        property_key: "rank".to_string(),
        order: SortOrder::Desc,
    }];
    vault
        .save_sprint28_view(
            SPACE,
            Some(&view.view_id),
            "Gate",
            Some(&ObjectType::Task),
            &gate_filter,
            &desc,
            &[],
        )
        .expect("desc");
    let descending = vault
        .ordered_view_rows(&view.view_id, Some(&cap))
        .expect("descending");
    assert!(descending.empty_last);
    assert_eq!(descending.titles, vec!["Later", "Soon", "Blank"]);
    assert_eq!(descending.sorts.len(), 1);

    let confirmed = vault
        .confirm_manual_order(
            &view.view_id,
            &[blank.id.clone(), later.id.clone(), soon.id.clone()],
            Some(&cap),
        )
        .expect("confirm");
    assert!(
        confirmed.sorts.is_empty(),
        "a conflicting sort stays on the view"
    );
    assert_eq!(confirmed.basis, "manual");
    assert_eq!(confirmed.titles, vec!["Blank", "Later", "Soon"]);

    tick();
    let new_b = vault
        .create_object(SPACE, ObjectType::Task, "NewB", None)
        .expect("new b");
    vault
        .set_typed_property(
            &new_b.id,
            "bucket",
            PropertyValue::Select("gate".to_string()),
            true,
        )
        .expect("bucket");
    tick();
    let new_a = vault
        .create_object(SPACE, ObjectType::Task, "NewA", None)
        .expect("new a");
    vault
        .set_typed_property(
            &new_a.id,
            "bucket",
            PropertyValue::Select("gate".to_string()),
            true,
        )
        .expect("bucket");
    assert!(new_b.created_at < new_a.created_at);
    let with_new = vault
        .ordered_view_rows(&view.view_id, Some(&cap))
        .expect("with new");
    assert_eq!(
        with_new.titles,
        vec!["Blank", "Later", "Soon", "NewB", "NewA"]
    );

    let clock_filter = vec![bucket("clock")];
    let clock = vault
        .save_sprint28_view(
            SPACE,
            None,
            "Clock",
            Some(&ObjectType::Task),
            &clock_filter,
            &[],
            &[],
        )
        .expect("clock");
    tick();
    let zed = vault
        .create_object(SPACE, ObjectType::Task, "Zed", None)
        .expect("zed");
    vault
        .set_typed_property(
            &zed.id,
            "bucket",
            PropertyValue::Select("clock".to_string()),
            true,
        )
        .expect("bucket");
    tick();
    let amy = vault
        .create_object(SPACE, ObjectType::Task, "Amy", None)
        .expect("amy");
    vault
        .set_typed_property(
            &amy.id,
            "bucket",
            PropertyValue::Select("clock".to_string()),
            true,
        )
        .expect("bucket");
    assert!(zed.created_at < amy.created_at);
    let created = vault
        .ordered_view_rows(&clock.view_id, Some(&cap))
        .expect("creation");
    assert_eq!(created.basis, "creation_time");
    assert!(created.sorts.is_empty());
    assert_eq!(created.titles, vec!["Zed", "Amy"]);

    let summary = "asc:Soon,Later,Blank|desc:Later,Soon,Blank|manual:Blank,Later,Soon|cleared:yes|new:NewB,NewA|creation:Zed,Amy|empty-last:yes".to_string();
    let expected = summary.clone();
    drive(move |window| async move {
        show(
            &window,
            Sprint28Surface {
                manual_order: summary,
                ..Sprint28Surface::default()
            },
            "CVS.QRY.280.201.DSK",
            &expected,
        )
    });
}
