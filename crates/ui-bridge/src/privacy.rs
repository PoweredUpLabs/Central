//! Settings › Privacy & sharing (`SHL.SET.070.012`, `CVS.SHR.*`, #218).
//!
//! The page's view model and its intents. Everything goes through the owner-only
//! permissions query and the access ledger in `db_core::access`; errors come back
//! to the page instead of being dropped.

use std::collections::{BTreeMap, BTreeSet};

use db_core::{
    AccessEvent, AccessGroupBy, AccessLogFilter, AccessQuery, AccessRow, AccessState, GrantAccess,
    GrantScope, GranteeKind, PrivateRule, QueryCapability, Tier, VaultManager,
};
use serde::{Deserialize, Serialize};

/// Rows per Table page (decision 16).
pub const PRIVACY_PAGE_SIZE: usize = 100;

/// The page's tabs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrivacyView {
    #[default]
    Simple,
    Table,
    SharedWithYou,
    Activity,
}

impl PrivacyView {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Simple => "simple",
            Self::Table => "table",
            Self::SharedWithYou => "inbound",
            Self::Activity => "activity",
        }
    }

    pub fn parse(value: &str) -> Self {
        match value.trim() {
            "table" => Self::Table,
            "inbound" => Self::SharedWithYou,
            "activity" => Self::Activity,
            _ => Self::Simple,
        }
    }
}

/// What the page is showing: tab, chip, search, sort, page and the open grantee.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PrivacyFilter {
    pub view: PrivacyView,
    /// Chip filter: one grantee kind, or every kind.
    pub kind: Option<GranteeKind>,
    /// Space filter (the Space sidebar's Shared data link).
    pub space_id: Option<String>,
    /// One object (properties sidebar → Privacy & sharing).
    pub object_id: Option<String>,
    pub text: String,
    /// Table sort column (see `AccessQuery::sort`).
    pub sort: String,
    pub page: usize,
    pub group_by_space: bool,
    /// Table: On, Off or All rows.
    pub state: AccessState,
    /// Grantee whose detail is open.
    pub detail: Option<String>,
}

/// One change from the page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "privacy_intent", rename_all = "snake_case")]
pub enum PrivacyIntent {
    /// Switch off one grant (Space, type or object scope).
    RevokeGrant { grant_id: String },
    /// Switch a grant back on (Undo, or a switch flipped on).
    RestoreGrant { grant_id: String },
    /// Switch off everything one grantee holds ("Turn off everything").
    RevokeGrantee { grantee_key: String },
    /// Switch back on every grant of a grantee that can be switched back on.
    RestoreGrantee { grantee_key: String },
    /// Leave one object out of a grant.
    ExcludeObject { grant_id: String, object_id: String },
    /// Put one object back into a grant.
    RestoreObject { grant_id: String, object_id: String },
    /// Private properties on or off for a grantee.
    SetPrivateRule { grantee_key: String, on: bool },
}

/// What an intent did, so the page can offer Undo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrivacyOutcome {
    pub message: String,
    /// The intent that reverses this one, when it can be reversed.
    pub undo: Option<PrivacyIntent>,
}

/// Apply one intent. Errors are plain sentences for the page.
pub fn apply_privacy_intent(
    vault: &VaultManager,
    intent: &PrivacyIntent,
) -> Result<PrivacyOutcome, String> {
    let err = |e: db_core::VaultError| e.to_string();
    match intent {
        PrivacyIntent::RevokeGrant { grant_id } => {
            let grant = vault
                .access_grant(grant_id)
                .map_err(err)?
                .ok_or("That grant no longer exists.")?;
            if !vault.revoke_access_grant(grant_id).map_err(err)? {
                return Ok(PrivacyOutcome {
                    message: "Already off.".into(),
                    undo: None,
                });
            }
            Ok(PrivacyOutcome {
                message: format!("Turned off for {}.", grant.grantee.label),
                undo: can_restore(grant.grantee.kind, grant.source.as_deref()).then(|| {
                    PrivacyIntent::RestoreGrant {
                        grant_id: grant_id.clone(),
                    }
                }),
            })
        }
        PrivacyIntent::RestoreGrant { grant_id } => {
            vault.restore_access_grant(grant_id).map_err(err)?;
            Ok(PrivacyOutcome {
                message: "Turned back on.".into(),
                undo: None,
            })
        }
        PrivacyIntent::RevokeGrantee { grantee_key } => {
            let n = vault.revoke_grantee(grantee_key).map_err(err)?;
            Ok(PrivacyOutcome {
                message: format!("Turned off {n} grant{}.", if n == 1 { "" } else { "s" }),
                undo: None,
            })
        }
        PrivacyIntent::RestoreGrantee { grantee_key } => {
            let mut n = 0;
            let mut refused = None;
            for grant in vault.list_access_grants(Some(grantee_key)).map_err(err)? {
                if grant.is_active() {
                    continue;
                }
                match vault.restore_access_grant(&grant.grant_id) {
                    Ok(true) => n += 1,
                    Ok(false) => {}
                    Err(e) => refused = Some(e.to_string()),
                }
            }
            match (n, refused) {
                (0, Some(e)) => Err(e),
                _ => Ok(PrivacyOutcome {
                    message: "Turned back on.".into(),
                    undo: None,
                }),
            }
        }
        PrivacyIntent::ExcludeObject {
            grant_id,
            object_id,
        } => {
            let grant = vault
                .access_grant(grant_id)
                .map_err(err)?
                .ok_or("That grant no longer exists.")?;
            vault.exclude_object(grant_id, object_id).map_err(err)?;
            let undo = match grant.scope {
                GrantScope::Object { .. } => {
                    can_restore(grant.grantee.kind, grant.source.as_deref()).then(|| {
                        PrivacyIntent::RestoreGrant {
                            grant_id: grant_id.clone(),
                        }
                    })
                }
                _ => Some(PrivacyIntent::RestoreObject {
                    grant_id: grant_id.clone(),
                    object_id: object_id.clone(),
                }),
            };
            Ok(PrivacyOutcome {
                message: format!("Turned off for {}.", grant.grantee.label),
                undo,
            })
        }
        PrivacyIntent::RestoreObject {
            grant_id,
            object_id,
        } => {
            vault.restore_object(grant_id, object_id).map_err(err)?;
            Ok(PrivacyOutcome {
                message: "Turned back on.".into(),
                undo: None,
            })
        }
        PrivacyIntent::SetPrivateRule { grantee_key, on } => {
            vault.set_private_rule(grantee_key, *on).map_err(err)?;
            Ok(PrivacyOutcome {
                message: if *on {
                    "Private properties on.".into()
                } else {
                    "Private properties off.".into()
                },
                undo: Some(PrivacyIntent::SetPrivateRule {
                    grantee_key: grantee_key.clone(),
                    on: !on,
                }),
            })
        }
    }
}

/// Whether a switched-off grant can be switched back on (a revoked UCAN grant or a
/// taken-down page can't; share or publish again instead).
fn can_restore(kind: GranteeKind, source: Option<&str>) -> bool {
    let source = source.unwrap_or_default();
    !matches!(kind, GranteeKind::Person | GranteeKind::Space)
        && !source.starts_with("publish:")
        && !source.starts_with("public_space:")
}

/// Whether turning a switch off needs a confirm (decision 18): a whole grantee, a
/// Space- or type-wide grant, a member or a public page asks first; a single
/// object that can come back acts at once.
pub fn needs_confirm(vault: &VaultManager, intent: &PrivacyIntent) -> bool {
    match intent {
        PrivacyIntent::RevokeGrantee { .. } => true,
        PrivacyIntent::RevokeGrant { grant_id } => match vault.access_grant(grant_id) {
            Ok(Some(g)) => {
                !matches!(g.scope, GrantScope::Object { .. })
                    || !can_restore(g.grantee.kind, g.source.as_deref())
            }
            _ => true,
        },
        PrivacyIntent::ExcludeObject { grant_id, .. } => match vault.access_grant(grant_id) {
            Ok(Some(g)) => {
                matches!(g.scope, GrantScope::Object { .. })
                    && !can_restore(g.grantee.kind, g.source.as_deref())
            }
            _ => true,
        },
        _ => false,
    }
}

/// One chip: a kind and how many grantees of it can see something.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrivacyChip {
    pub kind: String,
    pub label: String,
    pub count: usize,
    pub selected: bool,
}

/// One grantee row in the Simple view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrivacyGranteeRow {
    pub key: String,
    pub kind: String,
    pub kind_label: String,
    pub label: String,
    /// Local, Private remote or Public remote; empty for people, Spaces and plugins.
    pub tier: String,
    /// "Sees 2 Spaces · 148 objects", or "Off".
    pub reach: String,
    pub on: bool,
    /// "Private properties: on", "off" or "never"; empty where it doesn't apply.
    pub private_line: String,
    pub private_on: bool,
    pub private_switchable: bool,
    /// First row of its kind (the card header).
    pub first_of_kind: bool,
}

/// One thing the open grantee can see (a Space, a type or one object).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrivacyDetailRow {
    pub grant_id: String,
    /// "Space", "Type" or "Object".
    pub scope: String,
    pub title: String,
    pub access: String,
    pub on: bool,
    pub can_restore: bool,
}

/// One Table row: an object and a grantee.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrivacyTableRow {
    pub grant_id: String,
    pub object_id: String,
    pub object: String,
    pub type_name: String,
    pub space: String,
    pub grantee: String,
    pub kind_tier: String,
    pub access: String,
    pub private: String,
    pub since: String,
    pub last_used: String,
    pub on: bool,
    /// Person rows can't be switched per object (decision 7).
    pub switchable: bool,
    /// First row of its Space when grouped by Space.
    pub space_header: bool,
}

/// One object another Space shared into this vault.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrivacyInboundRow {
    pub grant_id: String,
    pub object: String,
    pub from_space: String,
    pub to_space: String,
    pub since: String,
}

/// One Activity row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrivacyActivityRow {
    pub at: String,
    pub who: String,
    pub action: String,
    pub what: String,
}

/// Everything the page shows.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PrivacyProjection {
    pub chips: Vec<PrivacyChip>,
    pub grantees: Vec<PrivacyGranteeRow>,
    /// No grantee at all: "Only you can see your objects."
    pub empty: bool,
    pub detail: Option<PrivacyGranteeRow>,
    pub detail_rows: Vec<PrivacyDetailRow>,
    pub table: Vec<PrivacyTableRow>,
    pub table_total: usize,
    pub inbound: Vec<PrivacyInboundRow>,
    pub activity: Vec<PrivacyActivityRow>,
}

fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

fn tier_label(tier: Option<Tier>) -> String {
    tier.map(|t| t.label().to_string()).unwrap_or_default()
}

fn tier_rank(tier: Option<Tier>) -> u8 {
    match tier {
        Some(Tier::Local) => 0,
        Some(Tier::PrivateRemote) => 1,
        Some(Tier::PublicRemote) => 2,
        None => 3,
    }
}

fn private_line(kind: GranteeKind, tier: Option<Tier>, private: &str) -> String {
    match kind {
        GranteeKind::Ai | GranteeKind::Connector | GranteeKind::Plugin => {
            let word = match (private, PrivateRule::for_grantee(kind, tier)) {
                (_, PrivateRule::Never) => "never",
                ("yes", _) => "on",
                _ => "off",
            };
            format!("Private properties: {word}")
        }
        _ => String::new(),
    }
}

fn access_label(access: GrantAccess) -> &'static str {
    match access {
        GrantAccess::Read => "Read",
        GrantAccess::ReadWrite => "Read and write",
    }
}

/// Day and time in UTC, short ("Dec 11, 03:30"). Empty for none.
pub fn short_time(ms: Option<i64>) -> String {
    ms.and_then(chrono::DateTime::from_timestamp_millis)
        .map(|t| t.format("%b %-d, %H:%M").to_string())
        .unwrap_or_default()
}

fn owner_query(vault: &VaultManager, q: &AccessQuery) -> Result<db_core::AccessPage, String> {
    vault
        .access_query(&QueryCapability::Owner, q)
        .map_err(|e| e.to_string())
}

/// Build the page from the ledger.
pub fn project_privacy(
    vault: &VaultManager,
    filter: &PrivacyFilter,
) -> Result<PrivacyProjection, String> {
    let space_ids: Vec<String> = filter.space_id.iter().cloned().collect();
    // Simple view: grantees that can see something, then grantees switched off.
    let on = owner_query(
        vault,
        &AccessQuery {
            group_by: AccessGroupBy::Grantee,
            state: AccessState::On,
            space_ids: space_ids.clone(),
            ..AccessQuery::default()
        },
    )?;
    let mut rows: BTreeMap<String, AccessRow> = on
        .rows
        .into_iter()
        .map(|r| (r.grantee_key.clone(), r))
        .collect();
    let grants = vault.list_access_grants(None).map_err(|e| e.to_string())?;
    for g in &grants {
        if rows.contains_key(&g.grantee.key) {
            continue;
        }
        if let Some(space) = &filter.space_id {
            let in_space = match &g.scope {
                GrantScope::Space { space_id } | GrantScope::Object { space_id, .. } => {
                    space_id == space
                }
                GrantScope::Type { space_id, .. } => space_id.as_deref().is_none_or(|s| s == space),
            };
            if !in_space {
                continue;
            }
        }
        rows.insert(
            g.grantee.key.clone(),
            AccessRow {
                grant_id: g.grant_id.clone(),
                grantee_key: g.grantee.key.clone(),
                grantee_label: g.grantee.label.clone(),
                kind: g.grantee.kind,
                tier: g.grantee.tier,
                access: g.access,
                private: if g.include_private { "yes" } else { "no" }.into(),
                via: String::new(),
                object_id: None,
                object_title: None,
                type_key: None,
                space_id: String::new(),
                space_name: String::new(),
                on: false,
                since: g.created_at,
                last_used_at: g.last_used_at,
                space_count: 0,
                object_count: 0,
            },
        );
    }
    let mut all: Vec<AccessRow> = rows.into_values().collect();
    all.sort_by(|a, b| {
        a.kind
            .cmp(&b.kind)
            .then(tier_rank(a.tier).cmp(&tier_rank(b.tier)))
            .then(
                a.grantee_label
                    .to_lowercase()
                    .cmp(&b.grantee_label.to_lowercase()),
            )
    });

    let mut projection = PrivacyProjection {
        empty: all.is_empty(),
        ..PrivacyProjection::default()
    };
    for kind in GranteeKind::ALL {
        let count = all.iter().filter(|r| r.kind == kind && r.on).count();
        if count > 0 || filter.kind == Some(kind) {
            projection.chips.push(PrivacyChip {
                kind: kind.as_str().into(),
                label: kind.label().into(),
                count,
                selected: filter.kind == Some(kind),
            });
        }
    }
    let mut last_kind = None;
    for r in &all {
        let row = grantee_row(r, last_kind != Some(r.kind));
        if filter.detail.as_deref() == Some(r.grantee_key.as_str()) {
            projection.detail = Some(row.clone());
        }
        if filter.kind.is_some_and(|k| k != r.kind) {
            continue;
        }
        last_kind = Some(r.kind);
        projection.grantees.push(row);
    }
    if let Some(key) = &filter.detail {
        for g in grants.iter().filter(|g| &g.grantee.key == key) {
            projection.detail_rows.push(detail_row(vault, g));
        }
    }

    match filter.view {
        PrivacyView::Table => {
            let page = owner_query(
                vault,
                &AccessQuery {
                    kinds: filter.kind.into_iter().collect(),
                    space_ids,
                    object_ids: filter.object_id.clone().into_iter().collect(),
                    text: filter.text.clone(),
                    state: filter.state,
                    sort: if filter.group_by_space && filter.sort.is_empty() {
                        "space".into()
                    } else {
                        filter.sort.clone()
                    },
                    group_by: if filter.group_by_space {
                        AccessGroupBy::Space
                    } else {
                        AccessGroupBy::None
                    },
                    offset: filter.page * PRIVACY_PAGE_SIZE,
                    limit: PRIVACY_PAGE_SIZE,
                    ..AccessQuery::default()
                },
            )?;
            projection.table_total = page.total;
            let mut last_space = String::new();
            for r in page.rows {
                let header = filter.group_by_space && r.space_id != last_space;
                last_space = r.space_id.clone();
                projection.table.push(table_row(r, header));
            }
        }
        PrivacyView::SharedWithYou => projection.inbound = inbound_rows(vault, filter)?,
        PrivacyView::Activity => projection.activity = activity_rows(vault, &grants)?,
        PrivacyView::Simple => {}
    }
    Ok(projection)
}

fn grantee_row(r: &AccessRow, first_of_kind: bool) -> PrivacyGranteeRow {
    let rule = PrivateRule::for_grantee(r.kind, r.tier);
    let reach = if r.on {
        format!(
            "Sees {} · {}",
            plural(r.space_count, "Space", "Spaces"),
            plural(r.object_count, "object", "objects")
        )
    } else {
        "Off".to_string()
    };
    PrivacyGranteeRow {
        key: r.grantee_key.clone(),
        kind: r.kind.as_str().into(),
        kind_label: r.kind.label().into(),
        label: r.grantee_label.clone(),
        tier: match r.kind {
            GranteeKind::Ai | GranteeKind::Connector => tier_label(r.tier),
            _ => String::new(),
        },
        reach,
        on: r.on,
        private_line: private_line(r.kind, r.tier, &r.private),
        private_on: r.private == "yes",
        private_switchable: rule == PrivateRule::Switchable,
        first_of_kind,
    }
}

fn detail_row(vault: &VaultManager, g: &db_core::AccessGrant) -> PrivacyDetailRow {
    let space_name = |id: &str| {
        vault
            .list_spaces()
            .ok()
            .and_then(|s| s.into_iter().find(|s| s.space_id == id).map(|s| s.name))
            .unwrap_or_else(|| id.to_string())
    };
    let (scope, title) = match &g.scope {
        GrantScope::Space { space_id } => ("Space", space_name(space_id)),
        GrantScope::Type { space_id, type_key } => (
            "Type",
            match space_id {
                Some(s) => format!("{type_key} in {}", space_name(s)),
                None => format!("{type_key} in every Space"),
            },
        ),
        GrantScope::Object { object_id, .. } => (
            "Object",
            vault
                .get_object(object_id)
                .ok()
                .flatten()
                .map(|o| o.title().to_string())
                .unwrap_or_else(|| object_id.clone()),
        ),
    };
    PrivacyDetailRow {
        grant_id: g.grant_id.clone(),
        scope: scope.into(),
        title,
        access: access_label(g.access).into(),
        on: g.is_active(),
        can_restore: can_restore(g.grantee.kind, g.source.as_deref()),
    }
}

fn table_row(r: AccessRow, space_header: bool) -> PrivacyTableRow {
    let kind_tier = match tier_label(r.tier) {
        t if t.is_empty() => r.kind.label().to_string(),
        t => format!("{} · {t}", r.kind.label()),
    };
    PrivacyTableRow {
        grant_id: r.grant_id,
        object_id: r.object_id.unwrap_or_default(),
        object: r.object_title.unwrap_or_default(),
        type_name: r.type_key.unwrap_or_default(),
        space: r.space_name,
        grantee: r.grantee_label,
        kind_tier,
        access: access_label(r.access).into(),
        private: match r.private.as_str() {
            "yes" => "Yes",
            "never" => "Never",
            _ => "No",
        }
        .into(),
        since: short_time(Some(r.since)),
        last_used: short_time(r.last_used_at),
        on: r.on,
        switchable: r.kind != GranteeKind::Person,
        space_header,
    }
}

fn inbound_rows(
    vault: &VaultManager,
    filter: &PrivacyFilter,
) -> Result<Vec<PrivacyInboundRow>, String> {
    let spaces = vault.list_spaces().map_err(|e| e.to_string())?;
    let name = |id: &str| {
        spaces
            .iter()
            .find(|s| s.space_id == id)
            .map(|s| s.name.clone())
            .unwrap_or_else(|| "Another Space".into())
    };
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for space in &spaces {
        if filter
            .space_id
            .as_deref()
            .is_some_and(|s| s != space.space_id)
        {
            continue;
        }
        for g in vault
            .list_share_grants(&space.space_id)
            .map_err(|e| e.to_string())?
        {
            // Inbound: shared into this Space from a different one, still on.
            if g.revoked || g.target_space != space.space_id || g.source_space == g.target_space {
                continue;
            }
            if !seen.insert(g.grant_id.clone()) {
                continue;
            }
            let object = vault
                .get_object(&g.object_id)
                .ok()
                .flatten()
                .map(|o| o.title().to_string())
                .unwrap_or_else(|| g.object_id.clone());
            out.push(PrivacyInboundRow {
                grant_id: g.grant_id.clone(),
                object,
                from_space: name(&g.source_space),
                to_space: name(&g.target_space),
                since: short_time(Some(g.created_at)),
            });
        }
    }
    Ok(out)
}

fn activity_rows(
    vault: &VaultManager,
    grants: &[db_core::AccessGrant],
) -> Result<Vec<PrivacyActivityRow>, String> {
    let labels: BTreeMap<&str, &str> = grants
        .iter()
        .map(|g| (g.grantee.key.as_str(), g.grantee.label.as_str()))
        .collect();
    let events = vault
        .access_log(&AccessLogFilter {
            limit: 200,
            ..AccessLogFilter::default()
        })
        .map_err(|e| e.to_string())?;
    Ok(events
        .into_iter()
        .map(|e: AccessEvent| PrivacyActivityRow {
            at: short_time(Some(e.at)),
            who: e
                .grantee_key
                .as_deref()
                .map(|k| labels.get(k).copied().unwrap_or(k).to_string())
                .unwrap_or_default(),
            action: match e.action.as_str() {
                "grant" => "Shared",
                "revoke" => "Turned off",
                "exclude" => "Left out one object",
                "restore" => "Turned back on",
                "restore_object" => "Put one object back",
                "private_rule" => "Changed private properties",
                "tier" => "Changed tier",
                "denied" => "Was refused",
                other => other,
            }
            .to_string(),
            what: e
                .object_id
                .as_deref()
                .and_then(|id| vault.get_object(id).ok().flatten())
                .map(|o| o.title().to_string())
                .unwrap_or_default(),
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use db_core::{LocalApiKeyAccess, LocalApiKeyGrant, ObjectType};

    fn vault_with_key() -> (tempfile::TempDir, VaultManager, String, String) {
        let dir = tempfile::tempdir().unwrap();
        let vault = VaultManager::init_or_load(dir.path()).unwrap();
        let space = vault.list_spaces().unwrap()[0].space_id.clone();
        let note = vault
            .create_object(&space, ObjectType::Note, "Plans", None)
            .unwrap();
        vault
            .create_local_api_key_with_grant(
                std::slice::from_ref(&space),
                LocalApiKeyAccess::ReadWrite,
                &LocalApiKeyGrant {
                    label: Some("Claude".into()),
                    ..LocalApiKeyGrant::default()
                },
            )
            .unwrap();
        (dir, vault, space, note.id.clone())
    }

    #[test]
    fn simple_view_lists_the_key_and_the_switch_takes_effect() {
        let (_dir, vault, _space, note) = vault_with_key();
        let p = project_privacy(&vault, &PrivacyFilter::default()).unwrap();
        assert!(!p.empty);
        let claude = p.grantees.iter().find(|g| g.label == "Claude").unwrap();
        assert_eq!(claude.tier, "Public remote");
        assert_eq!(claude.private_line, "Private properties: never");
        assert!(
            claude.reach.starts_with("Sees 1 Space · "),
            "{}",
            claude.reach
        );

        let table = project_privacy(
            &vault,
            &PrivacyFilter {
                view: PrivacyView::Table,
                state: AccessState::All,
                ..PrivacyFilter::default()
            },
        )
        .unwrap();
        let row = table
            .table
            .iter()
            .find(|r| r.object_id == note && r.grantee == "Claude")
            .unwrap()
            .clone();
        assert!(row.on);
        let intent = PrivacyIntent::ExcludeObject {
            grant_id: row.grant_id.clone(),
            object_id: note.clone(),
        };
        assert!(!needs_confirm(&vault, &intent));
        let done = apply_privacy_intent(&vault, &intent).unwrap();
        let undo = done.undo.expect("undo");
        let again = project_privacy(
            &vault,
            &PrivacyFilter {
                view: PrivacyView::Table,
                state: AccessState::All,
                ..PrivacyFilter::default()
            },
        )
        .unwrap();
        assert!(!again
            .table
            .iter()
            .any(|r| r.object_id == note && r.on && r.grantee == "Claude"));
        apply_privacy_intent(&vault, &undo).unwrap();

        // Turning off the whole grantee asks first.
        let all = PrivacyIntent::RevokeGrantee {
            grantee_key: claude.key.clone(),
        };
        assert!(needs_confirm(&vault, &all));
        apply_privacy_intent(&vault, &all).unwrap();
        let off = project_privacy(&vault, &PrivacyFilter::default()).unwrap();
        let claude = off.grantees.iter().find(|g| g.label == "Claude").unwrap();
        assert!(!claude.on);
        assert_eq!(claude.reach, "Off");
    }

    #[test]
    fn empty_vault_says_only_you() {
        let dir = tempfile::tempdir().unwrap();
        let vault = VaultManager::init_or_load(dir.path()).unwrap();
        let p = project_privacy(&vault, &PrivacyFilter::default()).unwrap();
        assert!(p.empty, "{:?}", p.grantees);
    }
}
