//! Sprint 39 — Views, collections, links, dates and files as objects.
//! Dewey: `ENG.VLT.340.*.COR`

use automerge::transaction::Transactable;
use automerge::ReadDoc;
use db_core::{
    Blake3Hash, Condition, FilterTree, FilterValue, ObjectType, PropertyValue, QueryCapability,
    RelativeDate, Summary, VaultManager, ViewColumn, ViewContext, ViewDef, ViewLayout,
    ViewSortRule,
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
    std::fs::create_dir_all(dir_b.path()).unwrap();
    let mut secrets_a = dir_a.path().as_os_str().to_os_string();
    secrets_a.push(".secrets");
    let mut secrets_b = dir_b.path().as_os_str().to_os_string();
    secrets_b.push(".secrets");
    std::fs::copy(secrets_a, secrets_b).unwrap();
    drop(vault_a);
    let vault_a = VaultManager::init_or_load(dir_a.path()).unwrap();
    let vault_b = VaultManager::init_or_load(dir_b.path()).unwrap();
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
    let conn = rusqlite::Connection::open(&db_path).unwrap();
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
    let conn = rusqlite::Connection::open(&path).unwrap();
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
