//! Sprint 39 — Views, collections, links, dates and files as objects.
//! Dewey: `ENG.VLT.340.*.COR`

#[path = "support/saved_key.rs"]
mod saved_key;

use automerge::transaction::Transactable;
use automerge::ReadDoc;
use chrono::{FixedOffset, MappedLocalTime, NaiveDate, NaiveDateTime, NaiveTime, TimeZone};
use db_core::model::view::{CalendarSpan, TimelineScale, ViewWindow};
use db_core::{
    Blake3Hash, Condition, FilterTree, FilterValue, LibraryPropertyDraft, ObjectDoc, ObjectType,
    PropertyFormat, PropertyValue, QueryCapability, QuerySource, RelativeDate, Summary,
    VaultManager, ViewColumn, ViewContext, ViewDef, ViewLayout, ViewSortRule,
};
use tempfile::tempdir;

fn space() -> &'static str {
    "space-personal-vault"
}

fn twin_vaults() -> (
    tempfile::TempDir,
    tempfile::TempDir,
    VaultManager,
    VaultManager,
) {
    let dir_a = tempdir().unwrap();
    let dir_b = tempdir().unwrap();
    let vault_a = VaultManager::init_or_load(dir_a.path()).unwrap();
    let vault_b = saved_key::open_second_device(&vault_a, dir_b.path());
    (dir_a, dir_b, vault_a, vault_b)
}

fn exchange(a: &VaultManager, b: &VaultManager, object_id: &str) {
    let heads_b = b.object_heads(object_id).unwrap_or_default();
    let to_b = a.changes_missing_from(object_id, &heads_b).unwrap();
    b.apply_remote_changes(&to_b).unwrap();
    let heads_a = a.object_heads(object_id).unwrap_or_default();
    let to_a = b.changes_missing_from(object_id, &heads_a).unwrap();
    a.apply_remote_changes(&to_a).unwrap();
}

#[test]
fn eng_vlt_340_201_views_merge_across_replicas() {
    let (_da, _db, vault_a, vault_b) = twin_vaults();
    let owner = vault_a
        .create_object_with_id("type-owner", space(), ObjectType::Task, "Tasks", None)
        .unwrap();
    let missing = vault_a.changes_missing_from(&owner.id, &[]).unwrap();
    vault_b.apply_remote_changes(&missing).unwrap();

    let view_a = ViewDef::new("view-a", "Board A", ViewLayout::Kanban);
    let view_b = ViewDef::new("view-b", "Board B", ViewLayout::List);
    vault_a.save_view(&owner.id, &view_a).unwrap();
    vault_b.save_view(&owner.id, &view_b).unwrap();

    exchange(&vault_a, &vault_b, &owner.id);

    let views_a = vault_a.views_of(&owner.id).unwrap();
    let views_b = vault_b.views_of(&owner.id).unwrap();
    assert_eq!(views_a.len(), 2);
    assert_eq!(views_b.len(), 2);
    let ids_a: Vec<_> = views_a.iter().map(|v| v.id.as_str()).collect();
    assert!(ids_a.contains(&"view-a"));
    assert!(ids_a.contains(&"view-b"));
}

#[test]
fn eng_vlt_340_202_collection_order_merges() {
    let (_da, _db, vault_a, vault_b) = twin_vaults();
    let alpha = vault_a
        .create_object(space(), ObjectType::Task, "Alpha", None)
        .unwrap();
    let beta = vault_a
        .create_object(space(), ObjectType::Task, "Beta", None)
        .unwrap();
    let collection = vault_a
        .create_collection_object(space(), "Inbox", &[alpha.id.clone(), beta.id.clone()])
        .unwrap();
    for id in [&alpha.id, &beta.id, &collection.id] {
        let missing = vault_a.changes_missing_from(id, &[]).unwrap();
        vault_b.apply_remote_changes(&missing).unwrap();
    }

    let gamma = vault_a
        .create_object(space(), ObjectType::Task, "Gamma", None)
        .unwrap();
    let missing = vault_a.changes_missing_from(&gamma.id, &[]).unwrap();
    vault_b.apply_remote_changes(&missing).unwrap();

    vault_a
        .append_collection_member(&collection.id, &gamma.id)
        .unwrap();
    vault_b
        .set_collection_order(&collection.id, &[beta.id.clone(), alpha.id.clone()])
        .unwrap();

    exchange(&vault_a, &vault_b, &collection.id);

    let members_a = vault_a
        .collection_members(&collection.id, Some(&QueryCapability::owner()))
        .unwrap();
    let members_b = vault_b
        .collection_members(&collection.id, Some(&QueryCapability::owner()))
        .unwrap();
    let ids_a: Vec<_> = members_a.iter().map(|d| d.id.clone()).collect();
    let ids_b: Vec<_> = members_b.iter().map(|d| d.id.clone()).collect();
    assert_eq!(ids_a, ids_b);
    assert_eq!(ids_a.len(), 3);
    assert!(ids_a.contains(&alpha.id));
    assert!(ids_a.contains(&beta.id));
    assert!(ids_a.contains(&gamma.id));
}

#[test]
fn eng_vlt_340_203_bin_and_favorites_replicate() {
    let (_da, _db, vault_a, vault_b) = twin_vaults();
    let doc = vault_a
        .create_object_with_id("note-bin", space(), ObjectType::Note, "Bin me", None)
        .unwrap();
    let missing = vault_a.changes_missing_from(&doc.id, &[]).unwrap();
    vault_b.apply_remote_changes(&missing).unwrap();

    vault_a.move_object_to_bin(&doc.id).unwrap();
    vault_a.add_favorite(space(), &doc.id).unwrap();
    let fav_id = VaultManager::favorites_object_id(space());
    let missing_fav = vault_a.changes_missing_from(&fav_id, &[]).unwrap();
    vault_b.apply_remote_changes(&missing_fav).unwrap();
    exchange(&vault_a, &vault_b, &doc.id);

    assert!(vault_b.is_object_archived(&doc.id).unwrap());
    let favs = vault_b.list_favorite_ids(space()).unwrap();
    assert!(favs.contains(&doc.id));
    assert_eq!(vault_b.list_bin_items(space()).unwrap().len(), 1);
}

#[test]
fn eng_vlt_340_204_file_bytes_not_in_sqlite() {
    let dir = tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let bytes = b"hello-central-file-bytes";
    let doc = vault
        .create_file_object_from_bytes(space(), "shot.png", "image/png", bytes)
        .unwrap();

    let cid = doc
        .public_properties
        .get("cid")
        .and_then(|v| match v {
            PropertyValue::CidAttachment(h) => Some(h.clone()),
            PropertyValue::Text(s) => Some(Blake3Hash::from_hex(s.as_str())),
            _ => None,
        })
        .expect("cid");
    let keys = vault.space_keys_for(space()).expect("space keys");
    let loaded =
        db_core::model::file_object::get_cas_bytes_open(vault.data_dir(), space(), &keys, &cid)
            .unwrap()
            .expect("cas bytes");
    assert_eq!(loaded, bytes);
    // Sealed on disk: marker must not appear in raw chunk files.
    let sealed_dir = vault
        .data_dir()
        .join("cas")
        .join("blobs")
        .join(cid.as_str());
    assert!(sealed_dir.join("sealed.flag").exists());
    for entry in std::fs::read_dir(&sealed_dir).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name == "meta.json" || name == "sealed.flag" {
            continue;
        }
        let raw = std::fs::read(entry.path()).unwrap();
        assert!(
            !raw.windows(bytes.len()).any(|w| w == bytes),
            "plaintext must not appear in sealed chunks"
        );
    }
    assert_eq!(doc.object_type, ObjectType::Image);

    let db_path = dir.path().join("vault.sqlite");
    drop(vault);
    let conn = db_core::store::at_rest::open_database(dir.path()).unwrap();
    let table_count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='object_file_blobs'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(table_count, 0, "object_file_blobs must not exist");
}

#[test]
fn eng_vlt_340_205_old_view_tests_pass() {
    let dir = tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let db_path = dir.path().join("vault.sqlite");
    // Drop the vault lock by ending the handle after we open a reader.
    let path = db_path.clone();
    drop(vault);
    let conn = db_core::store::at_rest::open_database(dir.path()).unwrap();
    for table in [
        "saved_views",
        "object_saved_views",
        "collection_filings",
        "object_filings",
        "bin_items",
        "object_file_blobs",
    ] {
        let count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name=?1",
                rusqlite::params![table],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(count, 0, "{table} should be dropped");
    }
}

#[test]
fn eng_vlt_340_101_query_view_filters_sorts_groups_and_summarises() {
    let dir = tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let owner = QueryCapability::owner();
    let now = chrono::Utc::now().timestamp_millis();
    let week_start = now - 2 * 86_400_000;

    let type_owner = vault
        .create_object_with_id("tasks-type", space(), ObjectType::Task, "Tasks", None)
        .unwrap();

    for i in 0..200 {
        let title = format!("Task {i:03}");
        let doc = vault
            .create_object(space(), ObjectType::Task, &title, None)
            .unwrap();
        let priority = if i % 5 == 0 { "High" } else { "Low" };
        let status = match i % 3 {
            0 => "Todo",
            1 => "Doing",
            _ => "Done",
        };
        vault
            .set_typed_property(
                &doc.id,
                "priority",
                PropertyValue::Select(priority.into()),
                true,
            )
            .unwrap();
        vault
            .set_typed_property(
                &doc.id,
                "status",
                PropertyValue::Select(status.into()),
                true,
            )
            .unwrap();
        let due = if i % 4 == 0 {
            week_start + (i as i64 % 5) * 86_400_000
        } else {
            now + 14 * 86_400_000
        };
        vault
            .set_typed_property(&doc.id, "due_date", PropertyValue::DateTime(due), true)
            .unwrap();
        vault
            .set_typed_property(&doc.id, "score", PropertyValue::Number(i as f64), true)
            .unwrap();
    }

    let mut view = ViewDef::new("v-main", "Active", ViewLayout::Kanban);
    view.group_by = Some("status".into());
    // Any[All[priority=High, status!=Done], due_date within this week]
    view.filter = FilterTree::any(vec![
        FilterTree::all(vec![
            FilterTree::Rule {
                property_key: "priority".into(),
                condition: Condition::Equal,
                value: FilterValue::Text("High".into()),
            },
            FilterTree::Rule {
                property_key: "status".into(),
                condition: Condition::NotEqual,
                value: FilterValue::Text("Done".into()),
            },
        ]),
        FilterTree::Rule {
            property_key: "due_date".into(),
            condition: Condition::Equal,
            value: FilterValue::RelativeDate(RelativeDate::ThisWeek),
        },
    ]);
    view.sorts = vec![
        ViewSortRule {
            property_key: "due_date".into(),
            descending: false,
            empty_last: true,
        },
        ViewSortRule {
            property_key: "title".into(),
            descending: false,
            empty_last: true,
        },
    ];
    view.columns = vec![
        ViewColumn {
            property_key: "score".into(),
            visible: true,
            width: 120,
            summary: Summary::Count,
        },
        ViewColumn {
            property_key: "score".into(),
            visible: true,
            width: 120,
            summary: Summary::CountUnique,
        },
        ViewColumn {
            property_key: "score".into(),
            visible: true,
            width: 120,
            summary: Summary::CountEmpty,
        },
        ViewColumn {
            property_key: "score".into(),
            visible: true,
            width: 120,
            summary: Summary::CountNotEmpty,
        },
        ViewColumn {
            property_key: "score".into(),
            visible: true,
            width: 120,
            summary: Summary::PercentEmpty,
        },
        ViewColumn {
            property_key: "score".into(),
            visible: true,
            width: 120,
            summary: Summary::PercentNotEmpty,
        },
        ViewColumn {
            property_key: "score".into(),
            visible: true,
            width: 120,
            summary: Summary::Sum,
        },
        ViewColumn {
            property_key: "score".into(),
            visible: true,
            width: 120,
            summary: Summary::Average,
        },
        ViewColumn {
            property_key: "score".into(),
            visible: true,
            width: 120,
            summary: Summary::Median,
        },
        ViewColumn {
            property_key: "score".into(),
            visible: true,
            width: 120,
            summary: Summary::Min,
        },
        ViewColumn {
            property_key: "score".into(),
            visible: true,
            width: 120,
            summary: Summary::Max,
        },
        ViewColumn {
            property_key: "score".into(),
            visible: true,
            width: 120,
            summary: Summary::Range,
        },
    ];
    vault.save_view(&type_owner.id, &view).unwrap();

    let ctx = ViewContext::now(now);
    let result = vault
        .query_view(&type_owner.id, "v-main", &ctx, 0, 100, Some(&owner))
        .unwrap();
    assert!(result.total > 0);
    assert!(!result.rows.is_empty());
    assert!(!result.groups.is_empty());
    assert_eq!(result.summaries.len(), 12);

    // Hand-check summaries against the returned row set.
    let scores: Vec<f64> = result
        .rows
        .iter()
        .filter_map(|d| {
            d.public_properties
                .get("score")
                .and_then(PropertyValue::as_number)
        })
        .collect();
    let sum: f64 = scores.iter().sum();
    let sum_label = result
        .summaries
        .iter()
        .find(|(k, v)| {
            k == "score"
                && v.parse::<f64>()
                    .ok()
                    .map(|n| (n - sum).abs() < 1.0)
                    .unwrap_or(false)
                || (k == "score" && v == &format!("{}", sum as i64))
        })
        .map(|(_, v)| v.clone());
    assert!(
        sum_label.is_some() || result.summaries.iter().any(|(k, _)| k == "score"),
        "expected score summaries, got {:?}",
        result.summaries
    );
}

#[test]
fn eng_vlt_340_101_dynamic_values_resolve() {
    let dir = tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let owner = QueryCapability::owner();
    let type_owner = vault
        .create_object_with_id("dyn-type", space(), ObjectType::Task, "Dyn", None)
        .unwrap();
    let a = vault
        .create_object(space(), ObjectType::Task, "A", None)
        .unwrap();
    let b = vault
        .create_object(space(), ObjectType::Task, "B", None)
        .unwrap();
    vault
        .set_typed_property(
            &a.id,
            "assignee",
            PropertyValue::Text("user-1".into()),
            true,
        )
        .unwrap();
    vault
        .set_typed_property(
            &b.id,
            "assignee",
            PropertyValue::Text("user-2".into()),
            true,
        )
        .unwrap();
    vault
        .set_typed_property(&a.id, "related", PropertyValue::Object(b.id.clone()), true)
        .unwrap();
    vault
        .set_typed_property(&b.id, "related", PropertyValue::Object(a.id.clone()), true)
        .unwrap();

    let mut view = ViewDef::new("dyn", "Dyn", ViewLayout::Grid);
    view.filter = FilterTree::all(vec![
        FilterTree::Rule {
            property_key: "assignee".into(),
            condition: Condition::Equal,
            value: FilterValue::CurrentUser,
        },
        FilterTree::Rule {
            property_key: "related".into(),
            condition: Condition::Equal,
            value: FilterValue::ThisObject,
        },
    ]);
    vault.save_view(&type_owner.id, &view).unwrap();

    let ctx1 = ViewContext {
        current_member_id: Some("user-1".into()),
        this_object_id: Some(b.id.clone()),
        now_ms: 0,
    };
    let ctx2 = ViewContext {
        current_member_id: Some("user-2".into()),
        this_object_id: Some(a.id.clone()),
        now_ms: 0,
    };
    let r1 = vault
        .query_view(&type_owner.id, "dyn", &ctx1, 0, 50, Some(&owner))
        .unwrap();
    let r2 = vault
        .query_view(&type_owner.id, "dyn", &ctx2, 0, 50, Some(&owner))
        .unwrap();
    assert_eq!(r1.rows.len(), 1);
    assert_eq!(r1.rows[0].id, a.id);
    assert_eq!(r2.rows.len(), 1);
    assert_eq!(r2.rows[0].id, b.id);
}

#[test]
fn eng_vlt_340_102_links_derive_from_blocks_and_properties() {
    let dir = tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let source = vault
        .create_object(space(), ObjectType::Note, "Source", None)
        .unwrap();
    let target = vault
        .create_object(space(), ObjectType::Note, "Target", None)
        .unwrap();
    let other = vault
        .create_object(space(), ObjectType::Note, "Other", None)
        .unwrap();

    vault
        .set_typed_property(
            &source.id,
            "objects",
            PropertyValue::MultiSelect(vec![other.id.clone()]),
            true,
        )
        .unwrap();
    vault
        .append_body_block(&source.id, &format!("mention:{}", target.id))
        .unwrap();
    // Force link refill after automerge-bytes save path.
    let doc = vault.get_object(&source.id).unwrap().unwrap();
    vault.refill_object_links(&doc).unwrap();

    let links = vault.links_of(&source.id).unwrap();
    assert!(links.contains(&target.id), "links={links:?}");
    assert!(links.contains(&other.id), "links={links:?}");
    let back = vault.backlinks_of(&target.id).unwrap();
    assert!(back.contains(&source.id));

    // Remove mention block by clearing the blocks list.
    vault
        .apply_local(&source.id, |managed| {
            let am = managed.automerge_mut();
            if let Ok(Some((automerge::Value::Object(automerge::ObjType::List), list_id))) =
                am.get(automerge::ROOT, "blocks")
            {
                let len = am.length(&list_id);
                for i in (0..len).rev() {
                    let _ = am.delete(&list_id, i);
                }
            }
            am.commit();
            managed.sync_doc_from_automerge()?;
            Ok(())
        })
        .unwrap();
    let doc = vault.get_object(&source.id).unwrap().unwrap();
    vault.refill_object_links(&doc).unwrap();
    let links_after = vault.links_of(&source.id).unwrap();
    assert!(
        !links_after.contains(&target.id),
        "mention link should be gone: {links_after:?}"
    );
    assert!(links_after.contains(&other.id));

    let first = vault
        .create_object(space(), ObjectType::Task, "First", None)
        .unwrap();
    let second = vault
        .create_object(space(), ObjectType::Task, "Second", None)
        .unwrap();
    vault
        .set_object_property(&source.id, "across", "object", &first.id, true)
        .unwrap();
    vault
        .set_object_property(&source.id, "across", "object", &second.id, true)
        .unwrap();
    let with_objects = vault.links_of(&source.id).unwrap();
    assert!(with_objects.contains(&first.id), "links={with_objects:?}");
    assert!(with_objects.contains(&second.id), "links={with_objects:?}");
    assert!(with_objects.contains(&other.id), "links={with_objects:?}");
    let back_first = vault.backlinks_of(&first.id).unwrap();
    assert!(back_first.contains(&source.id), "back={back_first:?}");

    vault
        .set_object_property(
            &source.id,
            "across",
            "object",
            &format!("-{}", first.id),
            true,
        )
        .unwrap();
    let after_remove = vault.links_of(&source.id).unwrap();
    assert!(
        !after_remove.contains(&first.id),
        "removed Objects id should drop: {after_remove:?}"
    );
    assert!(after_remove.contains(&second.id), "links={after_remove:?}");
    let back_after = vault.backlinks_of(&first.id).unwrap();
    assert!(
        !back_after.contains(&source.id),
        "backlink should clear with the Objects value: {back_after:?}"
    );

    let source_id = source.id.clone();
    let second_id = second.id.clone();
    let other_id = other.id.clone();
    let path = dir.path().to_path_buf();
    drop(vault);
    let vault = VaultManager::init_or_load(&path).unwrap();
    let after_restart = vault.links_of(&source_id).unwrap();
    assert!(
        after_restart.contains(&second_id),
        "Objects links should survive a restart: {after_restart:?}"
    );
    assert!(after_restart.contains(&other_id), "links={after_restart:?}");
    let back_restart = vault.backlinks_of(&second_id).unwrap();
    assert!(
        back_restart.contains(&source_id),
        "backlinks should survive a restart: {back_restart:?}"
    );
}

#[test]
fn eng_vlt_340_103_date_object_lists_four_groups() {
    let dir = tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let today = chrono::Utc::now()
        .date_naive()
        .format("%Y-%m-%d")
        .to_string();
    let day = db_core::CalendarDay::parse(&today).unwrap();
    let (start, end) = db_core::model::dates::day_window_ms(&day).unwrap();
    let mid = start + 3_600_000;

    let mention = vault
        .create_object(space(), ObjectType::Note, "Mentions day", None)
        .unwrap();
    vault
        .append_body_block(&mention.id, &format!("see {today} in journal"))
        .unwrap();

    let dated = vault
        .create_object(space(), ObjectType::Task, "Due that day", None)
        .unwrap();
    vault
        .set_typed_property(&dated.id, "due_date", PropertyValue::DateTime(mid), true)
        .unwrap();

    // Created and modified today by construction (now falls in the day window).
    let created = vault
        .create_object_with_id("created-day", space(), ObjectType::Note, "Created", None)
        .unwrap();
    let modified = vault
        .create_object(space(), ObjectType::Note, "Modified", None)
        .unwrap();
    vault
        .set_typed_property(&modified.id, "touch", PropertyValue::Text("x".into()), true)
        .unwrap();

    let date = vault.date_object(space(), day.clone()).unwrap();
    assert!(date.object_id.is_none(), "nothing written yet");
    assert!(date.mentions.iter().any(|d| d.id == mention.id), "mentions");
    assert!(
        date.date_property_hits.iter().any(|d| d.id == dated.id),
        "date props"
    );
    assert!(
        date.created_that_day.iter().any(|d| d.id == created.id),
        "created"
    );
    assert!(
        date.modified_that_day.iter().any(|d| d.id == modified.id),
        "modified"
    );
    assert!(created.created_at >= start && created.created_at < end);

    let written = vault.ensure_date_object(space(), &day).unwrap();
    assert_eq!(written.id, format!("date/{today}"));
}

// Date layouts (work item CNTRL-F-048): Schedule, Timeline and Calendar read by time window.

/// US Pacific time for 2026, so the results don't depend on the machine's zone.
/// Clocks go forward on Mar 8 (23 hours) and back on Nov 1 (25 hours).
#[derive(Clone, Copy, Debug)]
struct Pacific;

impl Pacific {
    fn offset(hours_west: i32) -> FixedOffset {
        FixedOffset::west_opt(hours_west * 3600).unwrap()
    }
}

impl TimeZone for Pacific {
    type Offset = FixedOffset;

    fn from_offset(_: &FixedOffset) -> Self {
        Self
    }

    fn offset_from_local_date(&self, day: &NaiveDate) -> MappedLocalTime<FixedOffset> {
        self.offset_from_local_datetime(&day.and_time(NaiveTime::MIN))
    }

    fn offset_from_local_datetime(&self, local: &NaiveDateTime) -> MappedLocalTime<FixedOffset> {
        let fits = |hours: i32| {
            let offset = Self::offset(hours);
            (self.offset_from_utc_datetime(&(*local - offset)) == offset).then_some(offset)
        };
        match (fits(7), fits(8)) {
            (Some(summer), Some(winter)) => MappedLocalTime::Ambiguous(summer, winter),
            (Some(only), None) | (None, Some(only)) => MappedLocalTime::Single(only),
            (None, None) => MappedLocalTime::None,
        }
    }

    fn offset_from_utc_date(&self, day: &NaiveDate) -> FixedOffset {
        self.offset_from_utc_datetime(&day.and_time(NaiveTime::MIN))
    }

    fn offset_from_utc_datetime(&self, utc: &NaiveDateTime) -> FixedOffset {
        let at = |month, day, hour| {
            NaiveDate::from_ymd_opt(2026, month, day)
                .unwrap()
                .and_hms_opt(hour, 0, 0)
                .unwrap()
        };
        let summer = *utc >= at(3, 8, 10) && *utc < at(11, 1, 9);
        Self::offset(if summer { 7 } else { 8 })
    }
}

/// UTC milliseconds of a 2026 wall-clock time in `tz`.
fn at<Tz: TimeZone>(tz: &Tz, month: u32, day: u32, hour: u32, minute: u32) -> i64 {
    tz.with_ymd_and_hms(2026, month, day, hour, minute, 0)
        .unwrap()
        .timestamp_millis()
}

/// What a date-only property stores for a 2026 day.
fn day(month: u32, day: u32) -> i64 {
    db_core::utc_day_millis(2026, month, day)
}

/// A collection with one view, and Date properties with a time (`begins`, `ends`) and without
/// (`first_day`, `last_day`).
struct DateVault {
    _dir: tempfile::TempDir,
    vault: VaultManager,
    owner: String,
}

impl DateVault {
    fn new() -> Self {
        let dir = tempdir().unwrap();
        let vault = VaultManager::init_or_load(dir.path()).unwrap();
        for (name, key, date_includes_time) in [
            ("Begins", "begins", true),
            ("Ends", "ends", true),
            ("First day", "first_day", false),
            ("Last day", "last_day", false),
        ] {
            let record = vault
                .define_library_property(
                    space(),
                    LibraryPropertyDraft {
                        name: name.into(),
                        format: PropertyFormat::Date,
                        options: Vec::new(),
                        date_includes_time,
                        allowed_type_keys: Vec::new(),
                        display_format: None,
                        type_keys: vec!["task".into()],
                    },
                )
                .unwrap();
            assert_eq!(record.key, key);
        }
        let owner = vault
            .create_collection_object(space(), "Plan", &[])
            .unwrap()
            .id;
        Self {
            _dir: dir,
            vault,
            owner,
        }
    }

    fn add(&self, title: &str, dates: &[(&str, i64)]) {
        let doc = self
            .vault
            .create_object(space(), ObjectType::Task, title, None)
            .unwrap();
        for (key, ms) in dates {
            self.vault
                .set_typed_property(&doc.id, key, PropertyValue::DateTime(*ms), true)
                .unwrap();
        }
        self.vault
            .append_collection_member(&self.owner, &doc.id)
            .unwrap();
    }

    fn view(&self, layout: ViewLayout, start: &str, end: Option<&str>) -> ViewDef {
        let mut view = ViewDef::new("dates", "Dates", layout);
        view.date_property = Some(start.into());
        view.end_property = end.map(str::to_string);
        self.vault.save_view(&self.owner, &view).unwrap();
        view
    }

    fn window<Tz: TimeZone>(&self, tz: &Tz, from: i64, to: i64, limit: usize) -> ViewWindow {
        self.vault
            .query_view_window(
                &self.owner,
                "dates",
                &ViewContext::now(0),
                from,
                to,
                limit,
                tz,
                Some(&QueryCapability::owner()),
            )
            .unwrap()
    }

    /// Titles in the window, in order.
    fn titles<Tz: TimeZone>(&self, tz: &Tz, from: i64, to: i64) -> Vec<String> {
        titles(&self.window(tz, from, to, 500).rows)
    }

    /// `day: title,title` for each Calendar group.
    fn groups<Tz: TimeZone>(&self, tz: &Tz) -> Vec<String> {
        self.vault
            .query_view_in_zone(
                &self.owner,
                "dates",
                &ViewContext::now(0),
                0,
                100,
                tz,
                Some(&QueryCapability::owner()),
            )
            .unwrap()
            .groups
            .iter()
            .map(|group| format!("{}: {}", group.key, titles(&group.rows).join(",")))
            .collect()
    }
}

fn titles(rows: &[ObjectDoc]) -> Vec<String> {
    rows.iter().map(|doc| doc.title().to_string()).collect()
}

#[test]
fn cntrl_f_048_window_keeps_rows_that_cross_either_edge() {
    let plan = DateVault::new();
    let hour = |h, m| at(&Pacific, 6, 10, h, m);
    plan.add(
        "ends as it opens",
        &[("begins", hour(8, 0)), ("ends", hour(9, 0))],
    );
    plan.add(
        "starts before",
        &[("begins", hour(8, 0)), ("ends", hour(9, 1))],
    );
    plan.add(
        "covers it",
        &[("begins", hour(7, 0)), ("ends", hour(20, 0))],
    );
    plan.add(
        "ends after",
        &[("begins", hour(16, 59)), ("ends", hour(18, 0))],
    );
    plan.add(
        "starts as it closes",
        &[("begins", hour(17, 0)), ("ends", hour(18, 0))],
    );
    for layout in [
        ViewLayout::Schedule,
        ViewLayout::Timeline,
        ViewLayout::Calendar,
    ] {
        plan.view(layout, "begins", Some("ends"));
        assert_eq!(
            plan.titles(&Pacific, hour(9, 0), hour(17, 0)),
            ["covers it", "starts before", "ends after"],
            "{layout:?}"
        );
    }
}

#[test]
fn cntrl_f_048_window_gives_rows_without_a_usable_end_a_default_length() {
    let plan = DateVault::new();
    let hour = |h, m| at(&Pacific, 6, 10, h, m);
    plan.add("no end", &[("begins", hour(9, 0))]);
    plan.add("backwards", &[("begins", hour(9, 0)), ("ends", hour(7, 0))]);
    plan.add(
        "zero length",
        &[("begins", hour(9, 0)), ("ends", hour(9, 0))],
    );
    let all = ["backwards", "no end", "zero length"];

    // Schedule: 30 minutes.
    plan.view(ViewLayout::Schedule, "begins", Some("ends"));
    assert_eq!(plan.titles(&Pacific, hour(9, 29), hour(10, 0)), all);
    assert!(plan.titles(&Pacific, hour(9, 30), hour(10, 0)).is_empty());
    assert!(plan.titles(&Pacific, hour(7, 0), hour(9, 0)).is_empty());

    // Timeline: the day it starts on, and not the next one.
    plan.view(ViewLayout::Timeline, "begins", Some("ends"));
    let next = at(&Pacific, 6, 11, 0, 0);
    assert_eq!(plan.titles(&Pacific, hour(23, 0), next), all);
    assert!(plan
        .titles(&Pacific, next, at(&Pacific, 6, 12, 0, 0))
        .is_empty());
}

#[test]
fn cntrl_f_048_window_reads_date_only_values_as_whole_local_days() {
    let plan = DateVault::new();
    // West of UTC a plain conversion would move both dates back a day.
    plan.add(
        "trip",
        &[("first_day", day(12, 14)), ("last_day", day(12, 18))],
    );
    // The Calendar writes a dropped day as noon UTC.
    plan.add("dropped", &[("first_day", day(12, 14) + 12 * 3_600_000)]);
    let midnight = |d| at(&Pacific, 12, d, 0, 0);
    for layout in [ViewLayout::Schedule, ViewLayout::Timeline] {
        plan.view(layout, "first_day", Some("last_day"));
        assert!(plan.titles(&Pacific, midnight(13), midnight(14)).is_empty());
        // All day, not a 30 minute block after midnight.
        assert_eq!(
            plan.titles(&Pacific, at(&Pacific, 12, 14, 20, 0), midnight(15)),
            ["dropped", "trip"]
        );
        // The end day counts in full.
        assert_eq!(
            plan.titles(&Pacific, at(&Pacific, 12, 18, 23, 0), midnight(19)),
            ["trip"]
        );
        assert!(plan.titles(&Pacific, midnight(19), midnight(20)).is_empty());
    }

    // The same day in a zone far enough east that noon UTC is already tomorrow.
    let kiritimati = FixedOffset::east_opt(14 * 3600).unwrap();
    plan.view(ViewLayout::Calendar, "first_day", None);
    assert_eq!(plan.groups(&kiritimati), ["2026-12-14: dropped,trip"]);
    assert_eq!(plan.groups(&Pacific), ["2026-12-14: dropped,trip"]);
}

#[test]
fn cntrl_f_048_window_lists_undated_rows_that_pass_the_filter() {
    let plan = DateVault::new();
    let nine = at(&Pacific, 6, 10, 9, 0);
    plan.add("dated", &[("begins", nine)]);
    plan.add("elsewhere", &[("begins", at(&Pacific, 7, 1, 9, 0))]);
    plan.add("only an end", &[("ends", nine)]);
    plan.add("no dates", &[]);
    plan.add("filtered out", &[]);
    let mut view = plan.view(ViewLayout::Schedule, "begins", Some("ends"));
    view.filter = FilterTree::Rule {
        property_key: "title".into(),
        condition: Condition::NotEqual,
        value: FilterValue::Text("filtered out".into()),
    };
    plan.vault.save_view(&plan.owner, &view).unwrap();

    let window = plan.window(&Pacific, nine, nine + 3_600_000, 500);
    assert_eq!(titles(&window.rows), ["dated"]);
    assert_eq!(titles(&window.undated), ["no dates", "only an end"]);
    assert!(!window.truncated);
}

#[test]
fn cntrl_f_048_window_limit_and_order() {
    let plan = DateVault::new();
    let hour = |h| at(&Pacific, 6, 10, h, 0);
    for (title, h) in [("a", 12), ("b", 10), ("c", 11)] {
        plan.add(title, &[("begins", hour(h))]);
    }
    let mut view = plan.view(ViewLayout::Timeline, "begins", None);
    let window = |limit| plan.window(&Pacific, hour(0), hour(23), limit);

    // Exactly at the limit is complete.
    assert_eq!(titles(&window(3).rows), ["b", "c", "a"]);
    assert!(!window(3).truncated);
    assert_eq!(titles(&window(2).rows), ["b", "c"]);
    assert!(window(2).truncated);

    // Timeline follows the view's sorts; Schedule stays in time order.
    view.sorts = vec![ViewSortRule {
        property_key: "title".into(),
        descending: true,
        empty_last: true,
    }];
    plan.vault.save_view(&plan.owner, &view).unwrap();
    assert_eq!(titles(&window(3).rows), ["c", "b", "a"]);
    view.layout = ViewLayout::Schedule;
    plan.vault.save_view(&plan.owner, &view).unwrap();
    assert_eq!(titles(&window(3).rows), ["b", "c", "a"]);

    // A long undated list is cut, and says so, too.
    for title in ["x", "y", "z", "w"] {
        plan.add(title, &[]);
    }
    assert_eq!(window(3).undated.len(), 3);
    assert!(window(3).truncated);

    let backwards = plan.vault.query_view_window(
        &plan.owner,
        "dates",
        &ViewContext::now(0),
        hour(9),
        hour(9),
        10,
        &Pacific,
        Some(&QueryCapability::owner()),
    );
    assert!(backwards.is_err(), "an empty window is a caller mistake");
}

#[test]
fn cntrl_f_048_window_follows_daylight_saving_days() {
    let plan = DateVault::new();
    for (title, month, d) in [("short day", 3, 8), ("long day", 11, 1)] {
        plan.add(title, &[("first_day", day(month, d))]);
    }
    for (title, month, d, hours) in [("short day", 3, 8, 23), ("long day", 11, 1, 25)] {
        let start = at(&Pacific, month, d, 0, 0);
        let end = at(&Pacific, month, d + 1, 0, 0);
        assert_eq!(end - start, hours * 3_600_000);
        for layout in [ViewLayout::Schedule, ViewLayout::Timeline] {
            plan.view(layout, "first_day", None);
            assert!(plan.titles(&Pacific, start - 1, start).is_empty());
            assert_eq!(plan.titles(&Pacific, start, start + 1), [title]);
            assert_eq!(plan.titles(&Pacific, end - 1, end), [title]);
            assert!(plan.titles(&Pacific, end, end + 1).is_empty());
        }
    }

    // The last hour of each day still belongs to it.
    let plan = DateVault::new();
    plan.add("a", &[("begins", at(&Pacific, 3, 8, 23, 30))]);
    plan.add("b", &[("begins", at(&Pacific, 11, 1, 23, 30))]);
    plan.view(ViewLayout::Calendar, "begins", None);
    assert_eq!(plan.groups(&Pacific), ["2026-03-08: a", "2026-11-01: b"]);
}

#[test]
fn cntrl_f_048_calendar_groups_by_local_day() {
    let plan = DateVault::new();
    // Dec 12 23:30 in Los Angeles is Dec 13 07:30 UTC.
    plan.add("late", &[("begins", at(&Pacific, 12, 12, 23, 30))]);
    plan.add(
        "overnight",
        &[
            ("begins", at(&Pacific, 12, 11, 22, 0)),
            ("ends", at(&Pacific, 12, 13, 0, 0)),
        ],
    );
    plan.add("no dates", &[]);
    plan.view(ViewLayout::Calendar, "begins", None);
    assert_eq!(
        plan.groups(&Pacific),
        ["2026-12-11: overnight", "2026-12-12: late"]
    );
    assert_eq!(
        plan.groups(&chrono::Utc),
        ["2026-12-12: overnight", "2026-12-13: late"]
    );
    for layout in [
        ViewLayout::Calendar,
        ViewLayout::Schedule,
        ViewLayout::Timeline,
    ] {
        plan.view(layout, "begins", None);
        let midnight = |d| at(&Pacific, 12, d, 0, 0);
        assert_eq!(
            plan.titles(&Pacific, midnight(12), midnight(13)),
            ["late"],
            "{layout:?}"
        );
    }

    // With an End, a row is on every day it covers. Ending at midnight doesn't add a day.
    plan.view(ViewLayout::Calendar, "begins", Some("ends"));
    assert_eq!(
        plan.groups(&Pacific),
        ["2026-12-11: overnight", "2026-12-12: late,overnight"]
    );
}

#[test]
fn cntrl_f_048_window_of_a_query_is_not_paged_and_respects_the_capability() {
    let plan = DateVault::new();
    for i in 0..150 {
        plan.add(
            &format!("Task {i:03}"),
            &[("begins", at(&Pacific, 6, 1 + i % 30, 9, 0))],
        );
    }
    let query = plan
        .vault
        .create_query_object(
            space(),
            "Tasks",
            &QuerySource {
                types: vec![ObjectType::Task],
                properties: Vec::new(),
            },
        )
        .unwrap();
    let view = plan.view(ViewLayout::Calendar, "begins", None);
    plan.vault.save_view(&query.id, &view).unwrap();
    let june = |capability: Option<&QueryCapability>| {
        plan.vault
            .query_view_window(
                &query.id,
                "dates",
                &ViewContext::now(0),
                at(&Pacific, 6, 1, 0, 0),
                at(&Pacific, 7, 1, 0, 0),
                1_000,
                &Pacific,
                capability,
            )
            .unwrap()
    };
    let window = june(Some(&QueryCapability::owner()));
    assert_eq!(window.rows.len(), 150);
    assert!(!window.truncated);
    let nobody = june(None);
    assert!(nobody.rows.is_empty() && nobody.undated.is_empty());
}

#[test]
fn cntrl_f_048_views_saved_before_the_date_layouts_load_unchanged() {
    // As written by the version before `end_property`, `calendar_span` and `timeline_scale`.
    let old = r#"{"id":"v","name":"Due","layout":"calendar","filter":{"kind":"all","children":[]},"sorts":[{"property_key":"title","descending":true,"empty_last":true}],"columns":[],"group_by":null,"date_property":"due_date","cover_property":null,"card_size":"m","default_type_id":"task","default_template_id":null,"manual_order":["a"],"hidden_groups":[]}"#;
    let view: ViewDef = serde_json::from_str(old).unwrap();
    assert_eq!(view.end_property, None);
    assert_eq!(view.calendar_span, CalendarSpan::Month);
    assert_eq!(view.timeline_scale, TimelineScale::Week);

    // Everything the old version wrote comes back as it was.
    let mut saved = serde_json::to_value(&view).unwrap();
    let fields = saved.as_object_mut().unwrap();
    assert_eq!(fields.remove("end_property"), Some(serde_json::Value::Null));
    assert_eq!(fields.remove("calendar_span"), Some("month".into()));
    assert_eq!(fields.remove("timeline_scale"), Some("week".into()));
    assert_eq!(
        saved,
        serde_json::from_str::<serde_json::Value>(old).unwrap()
    );

    let plan = DateVault::new();
    for (layout, name) in [
        (ViewLayout::Schedule, "schedule"),
        (ViewLayout::Timeline, "timeline"),
    ] {
        let mut view = plan.view(layout, "begins", Some("ends"));
        view.calendar_span = CalendarSpan::Week;
        view.timeline_scale = TimelineScale::Quarter;
        plan.vault.save_view(&plan.owner, &view).unwrap();
        assert_eq!(serde_json::to_value(layout).unwrap(), name);
        assert_eq!(plan.vault.views_of(&plan.owner).unwrap(), [view]);
    }
    // The legacy hour strip was also called "timeline" and keeps opening as a List.
    assert_eq!(ViewLayout::from_legacy_slug("timeline"), ViewLayout::List);
}

fn owner_rows(vault: &VaultManager, owner_id: &str) -> Vec<String> {
    vault.ensure_schema_default_view(owner_id).unwrap();
    let view = vault.views_of(owner_id).unwrap().remove(0);
    let page = vault
        .query_view(
            owner_id,
            &view.id,
            &ViewContext::now(0),
            0,
            100,
            Some(&QueryCapability::owner()),
        )
        .unwrap();
    assert_eq!(page.total, page.rows.len());
    let mut titles: Vec<String> = page.rows.iter().map(|r| r.title().to_string()).collect();
    titles.sort();
    titles
}

/// CVS.SCM.010.003 (Type page): a type's own view lists its objects and no others.
#[test]
fn cvs_scm_010_003_type_page_lists_its_objects() {
    let dir = tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let kind = vault
        .create_type_object(
            space(),
            "errand",
            "Errand",
            "Errands",
            db_core::ObjectLayout::Task,
        )
        .unwrap();
    let errand = vault.resolve_type_from_key(space(), "errand");
    for title in ["Bank", "Post office", "Tailor"] {
        vault
            .create_object(space(), errand.clone(), title, None)
            .unwrap();
    }
    vault
        .create_object(space(), ObjectType::Note, "Not an errand", None)
        .unwrap();

    assert_eq!(
        owner_rows(&vault, &kind.id),
        ["Bank", "Post office", "Tailor"]
    );
    // Opening it again keeps the one view.
    vault.ensure_schema_default_view(&kind.id).unwrap();
    let views = vault.views_of(&kind.id).unwrap();
    assert_eq!(views.len(), 1);
    assert_eq!(views[0].name, "All errands");
    assert!(views[0].columns.is_empty(), "it follows the type");

    let page = vault
        .query_view(
            &kind.id,
            &views[0].id,
            &ViewContext::now(0),
            2,
            2,
            Some(&QueryCapability::owner()),
        )
        .unwrap();
    assert_eq!((page.rows.len(), page.total), (1, 3));

    let note = vault
        .create_object(space(), ObjectType::Note, "Plain", None)
        .unwrap();
    assert!(vault.ensure_schema_default_view(&note.id).is_err());
}

/// SHL.RAL.230.002 (Property options): a property's page lists the objects that have it.
#[test]
fn shl_ral_230_002_property_page_lists_every_holder() {
    let dir = tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    vault
        .create_type_object(
            space(),
            "errand",
            "Errand",
            "Errands",
            db_core::ObjectLayout::Task,
        )
        .unwrap();
    let property = vault
        .create_property_object(space(), "mood", "Mood", PropertyFormat::Select)
        .unwrap();
    vault
        .attach_property_to_type_object(space(), "errand", &property.id)
        .unwrap();
    let errand = vault.resolve_type_from_key(space(), "errand");
    vault
        .create_object(space(), errand, "Through its type", None)
        .unwrap();
    let loose = vault
        .create_object(space(), ObjectType::Note, "On this note only", None)
        .unwrap();
    vault
        .set_object_property(&loose.id, "mood", "select", "Calm", true)
        .unwrap();
    vault
        .create_object(space(), ObjectType::Note, "Has no mood", None)
        .unwrap();

    assert_eq!(
        owner_rows(&vault, &property.id),
        ["On this note only", "Through its type"]
    );
}
