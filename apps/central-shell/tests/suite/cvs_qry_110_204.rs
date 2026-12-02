//! Dewey: `CVS.QRY.110.204.DSK` — filter builder with and/or, comparisons, text, empty, and relative dates.

#[path = "support/sprint22.rs"]
mod support;

use central_shell::Sprint22Surface;
use db_core::sprint22::{
    titles_of, ComparisonOp, FilterClause, FilterGroup, FilterJoin, FilterNode, RelativeDate,
    TextMatchMode,
};
use db_core::{ObjectType, PropertyValue, QueryCapability, VaultManager};
use support::{drive, show, SPACE};

fn comparison(property: &str, op: ComparisonOp, value: PropertyValue) -> FilterNode {
    FilterNode::Clause {
        clause: FilterClause::Comparison {
            property: property.to_string(),
            op,
            value,
        },
    }
}

fn text_match(property: &str, mode: TextMatchMode, needle: &str) -> FilterNode {
    FilterNode::Clause {
        clause: FilterClause::TextMatch {
            property: property.to_string(),
            mode,
            needle: needle.to_string(),
        },
    }
}

fn empty(property: &str, is_empty: bool) -> FilterNode {
    FilterNode::Clause {
        clause: FilterClause::Empty {
            property: property.to_string(),
            is_empty,
        },
    }
}

fn relative(property: &str, relative: RelativeDate) -> FilterNode {
    FilterNode::Clause {
        clause: FilterClause::RelativeDate {
            property: property.to_string(),
            relative,
        },
    }
}

fn group(join: FilterJoin, children: Vec<FilterNode>) -> FilterGroup {
    FilterGroup { join, children }
}

fn due(vault: &VaultManager, object_id: &str, year: i32, month: u32, day: u32) {
    vault
        .set_typed_property(
            object_id,
            "due",
            PropertyValue::DateTime(db_core::utc_day_millis(year, month, day)),
            true,
        )
        .expect("due");
}

pub fn cvs_qry_110_204_filter_builder() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let owner = QueryCapability::owner();
    let now = db_core::utc_day_millis(2026, 10, 24) + 12 * 60 * 60 * 1000;

    let apple = vault
        .create_object(SPACE, ObjectType::Task, "Apple", Some("Todo"))
        .expect("apple");
    due(&vault, &apple.id, 2026, 10, 24);
    vault
        .set_typed_property(&apple.id, "amount", PropertyValue::Number(5.0), true)
        .expect("amount");
    let application = vault
        .create_object(SPACE, ObjectType::Task, "Application", Some("Todo"))
        .expect("application");
    due(&vault, &application.id, 2026, 10, 24);
    vault
        .set_typed_property(
            &application.id,
            "description",
            PropertyValue::Text("notes".to_string()),
            true,
        )
        .expect("description");
    let nope = vault
        .create_object(SPACE, ObjectType::Task, "Nope", Some("Todo"))
        .expect("nope");
    due(&vault, &nope.id, 2026, 10, 24);
    let mango = vault
        .create_object(SPACE, ObjectType::Task, "Mango", Some("Todo"))
        .expect("mango");
    due(&vault, &mango.id, 2026, 10, 23);
    let kiwi = vault
        .create_object(SPACE, ObjectType::Task, "Kiwi", Some("Todo"))
        .expect("kiwi");
    due(&vault, &kiwi.id, 2026, 10, 21);
    let berry = vault
        .create_object(SPACE, ObjectType::Task, "Berry", Some("Done"))
        .expect("berry");
    due(&vault, &berry.id, 2026, 10, 24);
    let pear = vault
        .create_object(SPACE, ObjectType::Task, "Pear", Some("Todo"))
        .expect("pear");
    due(&vault, &pear.id, 2026, 10, 1);
    let fig = vault
        .create_object(SPACE, ObjectType::Task, "Fig", Some("Todo"))
        .expect("fig");
    due(&vault, &fig.id, 2026, 10, 26);

    let filter = group(
        FilterJoin::And,
        vec![
            comparison(
                "status",
                ComparisonOp::Eq,
                PropertyValue::Select("Todo".into()),
            ),
            FilterNode::Group {
                group: group(
                    FilterJoin::Or,
                    vec![
                        text_match("title", TextMatchMode::Contains, "pp"),
                        text_match("title", TextMatchMode::Equals, "Nope"),
                    ],
                ),
            },
            empty("description", true),
            relative("due", RelativeDate::Today),
        ],
    );
    let label = filter.label();
    assert!(label.starts_with("and("), "{label}");
    assert!(label.contains("or("), "{label}");
    assert!(label.contains("cmp:status=Todo"), "{label}");
    assert!(label.contains("text:title~pp"), "{label}");
    assert!(label.contains("text:title=Nope"), "{label}");
    assert!(label.contains("empty:description"), "{label}");
    assert!(label.contains("rel:due:today"), "{label}");

    let today = vault
        .filter_objects(SPACE, Some(&ObjectType::Task), &filter, now, Some(&owner))
        .expect("today");
    assert_eq!(
        titles_of(&today),
        vec!["Apple".to_string(), "Nope".to_string()]
    );
    assert!(vault
        .filter_objects(SPACE, Some(&ObjectType::Task), &filter, now, None)
        .expect("no capability")
        .is_empty());

    let view = vault
        .create_object(SPACE, ObjectType::View, "Filtered", None)
        .expect("view");
    vault.save_view_filter(&view.id, &filter).expect("save");
    assert_eq!(vault.load_view_filter(&view.id).expect("load"), filter);

    let yesterday = vault
        .filter_objects(
            SPACE,
            Some(&ObjectType::Task),
            &group(
                FilterJoin::And,
                vec![relative("due", RelativeDate::Yesterday)],
            ),
            now,
            Some(&owner),
        )
        .expect("yesterday");
    assert_eq!(titles_of(&yesterday), vec!["Mango".to_string()]);

    let days_ago = vault
        .filter_objects(
            SPACE,
            Some(&ObjectType::Task),
            &group(
                FilterJoin::And,
                vec![relative("due", RelativeDate::DaysAgo { days: 3 })],
            ),
            now,
            Some(&owner),
        )
        .expect("days ago");
    assert_eq!(titles_of(&days_ago), vec!["Kiwi".to_string()]);

    let this_week = vault
        .filter_objects(
            SPACE,
            Some(&ObjectType::Task),
            &group(
                FilterJoin::And,
                vec![relative("due", RelativeDate::ThisWeek)],
            ),
            now,
            Some(&owner),
        )
        .expect("this week");
    assert_eq!(
        titles_of(&this_week),
        vec![
            "Apple".to_string(),
            "Application".to_string(),
            "Berry".to_string(),
            "Kiwi".to_string(),
            "Mango".to_string(),
            "Nope".to_string(),
        ]
    );

    let greater = vault
        .filter_objects(
            SPACE,
            Some(&ObjectType::Task),
            &group(
                FilterJoin::And,
                vec![comparison(
                    "amount",
                    ComparisonOp::Gt,
                    PropertyValue::Number(3.0),
                )],
            ),
            now,
            Some(&owner),
        )
        .expect("greater");
    assert_eq!(titles_of(&greater), vec!["Apple".to_string()]);

    let starts = vault
        .filter_objects(
            SPACE,
            Some(&ObjectType::Task),
            &group(
                FilterJoin::And,
                vec![text_match("title", TextMatchMode::StartsWith, "App")],
            ),
            now,
            Some(&owner),
        )
        .expect("starts");
    assert_eq!(
        titles_of(&starts),
        vec!["Apple".to_string(), "Application".to_string()]
    );

    let summary = format!(
        "{label}|today:Apple,Nope|yesterday:Mango|days_ago:Kiwi|this_week:Apple,Application,Berry,Kiwi,Mango,Nope|gt:Apple|starts:Apple,Application"
    );
    let expected = summary.clone();
    drive(move |window| async move {
        show(
            &window,
            Sprint22Surface {
                filter: summary,
                ..Sprint22Surface::default()
            },
            "CVS.QRY.110.204.DSK",
            &expected,
        )
    });
}
