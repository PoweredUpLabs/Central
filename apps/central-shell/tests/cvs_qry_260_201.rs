//! Dewey: `CVS.QRY.260.201.DSK` — calendar view grouped by one date property.

mod common;

use common::{label, show_sprint17, SPACE};
use db_core::{utc_day_millis, ObjectType, QueryCapability, QuerySource, VaultManager};

/// Dewey: `CVS.QRY.260.201.DSK`
#[test]
fn cvs_qry_260_201_calendar_grouped_by_one_date_property() {
    let dir = tempfile::tempdir().expect("vault dir");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let owner = QueryCapability::owner();
    let october = utc_day_millis(2026, 10, 24).to_string();
    let next_day = utc_day_millis(2026, 10, 25).to_string();
    let other = utc_day_millis(2026, 10, 1).to_string();

    let alpha = vault
        .create_object(SPACE, ObjectType::Task, "Alpha", Some("Todo"))
        .expect("alpha");
    vault
        .set_object_property(&alpha.id, "due", "date", &october, true)
        .expect("alpha due");
    vault
        .set_object_property(&alpha.id, "start", "date", &other, true)
        .expect("alpha start");
    let beta = vault
        .create_object(SPACE, ObjectType::Task, "Beta", Some("Todo"))
        .expect("beta");
    vault
        .set_object_property(&beta.id, "due", "date", &october, true)
        .expect("beta due");
    let gamma = vault
        .create_object(SPACE, ObjectType::Task, "Gamma", Some("Todo"))
        .expect("gamma");
    vault
        .set_object_property(&gamma.id, "due", "date", &next_day, true)
        .expect("gamma due");
    let undated = vault
        .create_object(SPACE, ObjectType::Task, "Undated", Some("Todo"))
        .expect("undated");

    let query = vault
        .create_query_object(
            SPACE,
            "Dates",
            &QuerySource {
                types: vec![ObjectType::Task],
                properties: vec!["due".to_string()],
            },
        )
        .expect("query");
    let groups = vault
        .calendar_view(&query.id, "due", Some(&owner))
        .expect("calendar");
    assert_eq!(groups.len(), 2);
    assert_eq!(groups[0].day, "2026-10-24");
    assert_eq!(
        groups[0]
            .objects
            .iter()
            .map(|doc| doc.title())
            .collect::<Vec<_>>(),
        vec!["Alpha", "Beta"]
    );
    assert_eq!(groups[1].day, "2026-10-25");
    assert_eq!(groups[1].objects[0].id, gamma.id);
    assert!(groups
        .iter()
        .all(|group| group.objects.iter().all(|doc| doc.id != undated.id)));

    common::with_shell(move |window| async move {
        show_sprint17(&window);
        central_shell::publish_calendar(&window, "due", &groups);
        let control = label(&window, "CVS.QRY.260.201.DSK");
        assert_eq!(control.len(), 1);
        assert_eq!(
            control[0].accessible_value().as_deref(),
            Some("due:2026-10-24:Alpha,Beta|2026-10-25:Gamma")
        );
        let value = control[0].accessible_value().unwrap().to_string();
        assert!(!value.contains("2026-10-01"));
        assert!(!value.contains("Undated"));
        assert!(control[0].size().height > 20.0);
    });
}
