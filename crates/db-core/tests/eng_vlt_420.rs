//! Access ledger, permissions query, audit trail and the Shared with property (#218).
//! Dewey: `ENG.VLT.420.201.COR`, `ENG.VLT.420.101.COR`, `ENG.VLT.420.403.COR`,
//! `ENG.VLT.320.287.COR`.

use db_core::{
    AccessGroupBy, AccessLogFilter, AccessQuery, AccessState, GrantAccess, GrantScope, Grantee,
    GranteeKind, LocalApiKeyAccess, ObjectType, PropertyValue, QueryCapability,
    UcanMemberCapability, VaultManager, Visibility,
};
use tempfile::tempdir;

struct Fixture {
    _dir: tempfile::TempDir,
    v: VaultManager,
    space: String,
    team: String,
    note: String,
    task: String,
}

fn fixture() -> Fixture {
    let dir = tempdir().unwrap();
    let v = VaultManager::init_or_load(dir.path()).unwrap();
    let space = v.list_spaces().unwrap()[0].space_id.clone();
    let team = v.create_space("Team", false).unwrap().space_id;
    let note = v
        .create_object(&space, ObjectType::Page, "Plan", None)
        .unwrap()
        .id;
    let task = v
        .create_object(&space, ObjectType::Task, "Ship", None)
        .unwrap()
        .id;
    v.set_property_value(&note, "pin", PropertyValue::Text("canary".into()), false)
        .unwrap();
    Fixture {
        _dir: dir,
        v,
        space,
        team,
        note,
        task,
    }
}

fn owner() -> QueryCapability {
    QueryCapability::Owner
}

fn plugin(id: &str) -> Grantee {
    Grantee {
        key: format!("plugin:{id}"),
        kind: GranteeKind::Plugin,
        label: id.to_string(),
        tier: None,
    }
}

fn active_by_source(v: &VaultManager, prefix: &str) -> usize {
    v.list_access_grants(None)
        .unwrap()
        .iter()
        .filter(|g| g.is_active() && g.source.as_deref().unwrap_or("").starts_with(prefix))
        .count()
}

#[test]
fn eng_vlt_420_201_ledger_backfills_and_tracks_sources() {
    let f = fixture();
    let v = &f.v;
    // Case 1: share grant -> one Space row; revoking it revokes the row.
    let share = v.create_share_grant(&f.note, &f.team).unwrap();
    assert_eq!(active_by_source(v, "share_grant:"), 1);
    let row = v
        .list_access_grants(Some(&format!("space:{}", f.team)))
        .unwrap();
    assert_eq!(row[0].grantee.kind, GranteeKind::Space);
    assert_eq!(
        row[0].ucan_cid.as_deref(),
        Some(share.ucan_token_cid.as_str())
    );
    v.revoke_share_grant(&share.grant_id).unwrap();
    assert_eq!(active_by_source(v, "share_grant:"), 0);

    // Case 2: member -> one Person row; leaving revokes it.
    let member = v
        .invite_space_member(&f.team, "Sam", "ab12cd34", UcanMemberCapability::Write)
        .unwrap();
    assert_eq!(active_by_source(v, "member:"), 1);
    v.leave_space_member(&member.member_id).unwrap();
    assert_eq!(active_by_source(v, "member:"), 0);

    // Case 3: API key -> one AI row per Space, tier Public remote, private never.
    let key = v
        .create_local_api_key(
            &[f.space.clone(), f.team.clone()],
            LocalApiKeyAccess::ReadWrite,
        )
        .unwrap();
    let rows = v.list_access_grants(Some(&key.grantee_key())).unwrap();
    assert_eq!(rows.len(), 2);
    assert!(rows.iter().all(|g| g.grantee.kind == GranteeKind::Ai
        && g.grantee.tier == Some(db_core::Tier::PublicRemote)
        && g.access == GrantAccess::ReadWrite
        && !g.include_private));
    // Case 4: changing the key's access keeps the row current; deleting it revokes.
    v.set_local_api_key_access(&key.key_id, LocalApiKeyAccess::Read)
        .unwrap();
    assert!(v
        .list_access_grants(Some(&key.grantee_key()))
        .unwrap()
        .iter()
        .all(|g| g.access == GrantAccess::Read));
    v.revoke_local_api_key(&key.key_id).unwrap();
    assert_eq!(active_by_source(v, "key:"), 0);

    // Case 5: publishing a page -> one Public row; taking it down revokes it.
    let focus = format!("{{\"object_id\":\"{}\"}}", f.note);
    v.apply_object_chrome(&f.space, "focus", &focus).unwrap();
    v.apply_object_chrome(&f.space, "publish", "").unwrap();
    assert_eq!(active_by_source(v, "publish:"), 1);
    v.apply_object_chrome(&f.space, "publish", "").unwrap();
    assert_eq!(active_by_source(v, "publish:"), 0);

    // Case 6: a public Space -> one Public row (backfilled on the next reconcile).
    let mut cfg = v
        .list_spaces()
        .unwrap()
        .into_iter()
        .find(|s| s.space_id == f.team)
        .unwrap();
    cfg.visibility = Visibility::Public;
    v.indexer().upsert_space(&cfg).unwrap();
    v.reconcile_access_ledger().unwrap();
    assert_eq!(active_by_source(v, "public_space:"), 1);
    // Reconcile is idempotent: running again adds nothing.
    let before = v.list_access_grants(None).unwrap().len();
    v.reconcile_access_ledger().unwrap();
    assert_eq!(v.list_access_grants(None).unwrap().len(), before);
}

#[test]
fn eng_vlt_420_101_permissions_query_filters() {
    let f = fixture();
    let v = &f.v;
    let finance = v
        .grant_access(
            &plugin("finance"),
            &GrantScope::Type {
                space_id: Some(f.space.clone()),
                type_key: "task".into(),
            },
            GrantAccess::Read,
        )
        .unwrap();
    let key = v
        .create_local_api_key(&[f.space.clone()], LocalApiKeyAccess::Read)
        .unwrap();
    v.create_share_grant(&f.note, &f.team).unwrap();
    let q = |q: AccessQuery| v.access_query(&owner(), &q).unwrap();

    // 1: everything on: every object in the Space for the key (n), plus the shared
    // note and the plugin's task.
    let n = q(AccessQuery {
        grantee_keys: vec![key.grantee_key()],
        ..Default::default()
    })
    .total;
    assert!(n >= 2);
    assert_eq!(q(AccessQuery::default()).total, n + 2);
    // 2: by kind.
    let ai = q(AccessQuery {
        kinds: vec![GranteeKind::Ai],
        ..Default::default()
    });
    assert_eq!(ai.total, n);
    // 3: by tier.
    assert_eq!(
        q(AccessQuery {
            tiers: vec![db_core::Tier::PublicRemote],
            ..Default::default()
        })
        .total,
        n
    );
    // 4: by grantee.
    assert_eq!(
        q(AccessQuery {
            grantee_keys: vec![finance.grantee.key.clone()],
            ..Default::default()
        })
        .total,
        1
    );
    // 5: by Space.
    assert_eq!(
        q(AccessQuery {
            space_ids: vec![f.team.clone()],
            ..Default::default()
        })
        .total,
        0
    );
    // 6: by type.
    assert_eq!(
        q(AccessQuery {
            type_keys: vec!["task".into()],
            ..Default::default()
        })
        .total,
        2
    );
    // 7: by object.
    assert_eq!(
        q(AccessQuery {
            object_ids: vec![f.note.clone()],
            ..Default::default()
        })
        .total,
        2
    );
    // 8: by private: only the on-device plugin sees private properties.
    assert_eq!(
        q(AccessQuery {
            private: Some(true),
            ..Default::default()
        })
        .total,
        1
    );
    // 9: by state, after leaving the task out of the plugin's grant.
    v.exclude_object(&finance.grant_id, &f.task).unwrap();
    let off = q(AccessQuery {
        state: AccessState::Off,
        ..Default::default()
    });
    assert_eq!(off.total, 1);
    assert!(!off.rows[0].on);
    // 10: by text, combined with kind.
    assert_eq!(
        q(AccessQuery {
            text: "plan".into(),
            kinds: vec![GranteeKind::Ai],
            ..Default::default()
        })
        .total,
        1
    );
    // 11: grouped by grantee, with counts by kind.
    let grouped = q(AccessQuery {
        group_by: AccessGroupBy::Grantee,
        state: AccessState::All,
        ..Default::default()
    });
    assert_eq!(grouped.total, 3);
    assert_eq!(grouped.counts_by_kind.get("ai"), Some(&1));
    let key_row = grouped
        .rows
        .iter()
        .find(|r| r.grantee_key == key.grantee_key())
        .unwrap();
    assert_eq!(key_row.object_count, n);
    // 12: owner only.
    let not_owner = v.grantee_capability(&key.grantee_key()).unwrap();
    assert!(v.access_query(&not_owner, &AccessQuery::default()).is_err());
}

#[test]
fn eng_vlt_420_403_audit_trail_is_append_only() {
    let f = fixture();
    let v = &f.v;
    let g = v
        .grant_access(
            &plugin("notes"),
            &GrantScope::Space {
                space_id: f.space.clone(),
            },
            GrantAccess::Read,
        )
        .unwrap();
    v.exclude_object(&g.grant_id, &f.note).unwrap();
    v.restore_object(&g.grant_id, &f.note).unwrap();
    v.revoke_access_grant(&g.grant_id).unwrap();
    v.restore_access_grant(&g.grant_id).unwrap();
    let log = v
        .access_log(&AccessLogFilter {
            grantee_key: Some(g.grantee.key.clone()),
            ..Default::default()
        })
        .unwrap();
    let actions: Vec<&str> = log.iter().map(|e| e.action.as_str()).collect();
    for want in ["grant", "exclude", "restore_object", "revoke", "restore"] {
        assert!(actions.contains(&want), "missing {want}: {actions:?}");
    }
    // A denied attempt is logged once per minute per grantee and object.
    v.revoke_access_grant(&g.grant_id).unwrap();
    v.check_access(&g.grantee.key, &f.note, false).unwrap();
    v.check_access(&g.grantee.key, &f.note, false).unwrap();
    let denied = v
        .access_log(&AccessLogFilter {
            object_id: Some(f.note.clone()),
            ..Default::default()
        })
        .unwrap()
        .into_iter()
        .filter(|e| e.action == "denied")
        .count();
    assert_eq!(denied, 1);
    // No path edits or removes a row.
    let Fixture { _dir: dir, v, .. } = f;
    drop(v);
    let conn = rusqlite::Connection::open(dir.path().join("vault.sqlite")).unwrap();
    assert!(conn
        .execute("UPDATE access_log SET actor = 'x'", [])
        .is_err());
    assert!(conn.execute("DELETE FROM access_log", []).is_err());
}

#[test]
fn eng_vlt_320_287_shared_with_is_computed() {
    let f = fixture();
    let v = &f.v;
    // Only you.
    assert!(v.shared_with(&f.note).unwrap().is_empty());
    let key = v
        .create_local_api_key(&[f.space.clone()], LocalApiKeyAccess::Read)
        .unwrap();
    v.create_share_grant(&f.note, &f.team).unwrap();
    let entries = v.shared_with(&f.note).unwrap();
    assert_eq!(entries.len(), 2);
    let ai = entries.iter().find(|e| e.kind == GranteeKind::Ai).unwrap();
    assert_eq!(ai.via, "space");
    assert_eq!(ai.private, "never");
    let space = entries
        .iter()
        .find(|e| e.kind == GranteeKind::Space)
        .unwrap();
    assert_eq!(space.via, "direct");
    // Updates right after a switch.
    v.exclude_object(&ai.grant_id, &f.note).unwrap();
    assert_eq!(v.shared_with(&f.note).unwrap().len(), 1);
    // Never stored: a write is refused, and the document doesn't carry it.
    assert!(v
        .set_property_value(
            &f.note,
            db_core::SHARED_WITH_KEY,
            PropertyValue::Text("x".into()),
            true
        )
        .is_err());
    // Absent for a non-owner reader.
    let doc = v.get_object(&f.note).unwrap().unwrap();
    assert!(!doc.public_properties.contains_key(db_core::SHARED_WITH_KEY));
    assert!(!doc
        .private_properties
        .contains_key(db_core::SHARED_WITH_KEY));
    let cap = v.grantee_capability(&key.grantee_key()).unwrap();
    let rows = v.query_objects(&f.space, None, &[], Some(&cap)).unwrap();
    assert!(rows
        .iter()
        .all(|d| !d.public_properties.contains_key(db_core::SHARED_WITH_KEY)));
    // The task (not excluded) is still visible to the key; the note is not.
    assert!(rows.iter().any(|d| d.id == f.task));
    assert!(!rows.iter().any(|d| d.id == f.note));
}
