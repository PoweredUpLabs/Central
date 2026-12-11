//! The owner-only permissions query (`ENG.VLT.420.101.COR`).

use rusqlite::params_from_iter;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use super::ledger::{type_scope_id, COVERS_SQL};
use super::{GrantAccess, GranteeKind, PrivateRule, Tier};
use crate::types::{ObjectType, QueryCapability};
use crate::vault::{VaultError, VaultManager};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AccessState {
    #[default]
    On,
    Off,
    All,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AccessGroupBy {
    /// One row per object and grantee (the Table view).
    #[default]
    None,
    /// One row per grantee with object counts (the Simple view).
    Grantee,
    /// One row per object and grantee, ordered by Space (Group by Space).
    Space,
}

/// Search over the ledger. Empty lists mean "any".
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AccessQuery {
    pub kinds: Vec<GranteeKind>,
    pub tiers: Vec<Tier>,
    pub grantee_keys: Vec<String>,
    pub space_ids: Vec<String>,
    pub type_keys: Vec<String>,
    pub object_ids: Vec<String>,
    pub access: Option<GrantAccess>,
    /// `Some(true)`: only rows that include private properties.
    pub private: Option<bool>,
    pub state: AccessState,
    pub text: String,
    pub group_by: AccessGroupBy,
    /// Column to sort by: `object`, `type`, `space`, `grantee`, `kind`, `access`,
    /// `since`, `last_used`. Prefix `-` for descending.
    pub sort: String,
    pub offset: usize,
    /// 0 means 100.
    pub limit: usize,
}

/// One row: an object and a grantee (or, grouped by grantee, a grantee and counts).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AccessRow {
    pub grant_id: String,
    pub grantee_key: String,
    pub grantee_label: String,
    pub kind: GranteeKind,
    pub tier: Option<Tier>,
    pub access: GrantAccess,
    /// `yes`, `no` or `never`.
    pub private: String,
    /// `space`, `type` or `object`: how the grant reaches the object.
    pub via: String,
    pub object_id: Option<String>,
    pub object_title: Option<String>,
    pub type_key: Option<String>,
    pub space_id: String,
    pub space_name: String,
    /// False when the object is left out of the grant or the grant is switched off.
    pub on: bool,
    pub since: i64,
    pub last_used_at: Option<i64>,
    /// Grouped by grantee: Spaces and objects the grantee reaches.
    pub space_count: usize,
    pub object_count: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AccessPage {
    pub rows: Vec<AccessRow>,
    pub total: usize,
    /// Grantees per kind among the matching rows (chip counts).
    pub counts_by_kind: BTreeMap<String, usize>,
}

fn private_label(kind: GranteeKind, tier: Option<Tier>, include: bool) -> &'static str {
    match PrivateRule::for_grantee(kind, tier) {
        PrivateRule::Never => "never",
        PrivateRule::Always => "yes",
        PrivateRule::Switchable if include => "yes",
        PrivateRule::Switchable => "no",
    }
}

fn in_list(column: &str, n: usize, params: &mut Vec<String>, values: Vec<String>) -> String {
    let start = params.len() + 1;
    params.extend(values);
    let holders: Vec<String> = (start..start + n).map(|i| format!("?{i}")).collect();
    format!("{column} IN ({})", holders.join(", "))
}

impl VaultManager {
    /// The permissions query. Owner only: any other capability gets an error, so no
    /// API key, plugin or agent can list or change other grantees' grants.
    pub fn access_query(
        &self,
        capability: &QueryCapability,
        query: &AccessQuery,
    ) -> Result<AccessPage, VaultError> {
        if !matches!(capability, QueryCapability::Owner) {
            return Err(VaultError::AccessDenied(
                "the permissions query is owner only".into(),
            ));
        }
        self.reconcile_access_ledger()?;
        let mut params: Vec<String> = Vec::new();
        let mut where_g: Vec<String> = Vec::new();
        if !query.kinds.is_empty() {
            let v: Vec<String> = query.kinds.iter().map(|k| k.as_str().to_string()).collect();
            where_g.push(in_list("g.kind", v.len(), &mut params, v));
        }
        if !query.tiers.is_empty() {
            let v: Vec<String> = query.tiers.iter().map(|t| t.as_str().to_string()).collect();
            where_g.push(in_list("g.tier", v.len(), &mut params, v));
        }
        if !query.grantee_keys.is_empty() {
            let v = query.grantee_keys.clone();
            where_g.push(in_list("g.grantee_key", v.len(), &mut params, v));
        }
        if let Some(access) = query.access {
            params.push(access.as_str().to_string());
            where_g.push(format!("g.access = ?{}", params.len()));
        }
        match query.private {
            Some(true) => where_g.push(
                "(g.kind IN ('plugin') OR g.tier = 'local' OR (g.tier = 'private_remote' AND g.include_private = 1))"
                    .into(),
            ),
            Some(false) => where_g.push(
                "NOT (g.kind IN ('plugin') OR g.tier = 'local' OR (g.tier = 'private_remote' AND g.include_private = 1))"
                    .into(),
            ),
            None => {}
        }
        let mut where_o: Vec<String> = Vec::new();
        if !query.space_ids.is_empty() {
            let v = query.space_ids.clone();
            where_o.push(in_list("o.space_id", v.len(), &mut params, v));
        }
        if !query.type_keys.is_empty() {
            let v: Vec<String> = query.type_keys.iter().map(|t| type_scope_id(t)).collect();
            where_o.push(in_list("o.object_type", v.len(), &mut params, v));
        }
        if !query.object_ids.is_empty() {
            let v = query.object_ids.clone();
            where_o.push(in_list("o.id", v.len(), &mut params, v));
        }
        if !query.text.trim().is_empty() {
            params.push(format!("%{}%", query.text.trim().to_lowercase()));
            let i = params.len();
            where_o.push(format!(
                "(lower(COALESCE(json_extract(o.public_props_json, '$.title.value'), '')) LIKE ?{i}
                  OR lower(g.label) LIKE ?{i})"
            ));
        }
        // Scope match without the "active / not excluded" part: state decides that.
        let scope_match = "((g.scope_kind = 'space' AND g.scope_id = o.space_id)
            OR (g.scope_kind = 'type' AND g.scope_id = o.object_type
                AND (g.space_id = '' OR g.space_id = o.space_id))
            OR (g.scope_kind = 'object' AND g.scope_id = o.id))";
        let on_expr = format!("(CASE WHEN {COVERS_SQL} THEN 1 ELSE 0 END)");
        let state_sql = match query.state {
            AccessState::On => format!("{on_expr} = 1"),
            AccessState::Off => format!("{on_expr} = 0"),
            AccessState::All => "1 = 1".to_string(),
        };
        // Schema objects (types, properties, options, members) are part of the Space,
        // not things the person shares; they stay off the page.
        let schema: Vec<String> = [
            ObjectType::TypeObject,
            ObjectType::PropertyObject,
            ObjectType::OptionObject,
            ObjectType::MemberObject,
            ObjectType::ShareGrant,
        ]
        .iter()
        .map(|t| format!("'{}'", serde_json::to_string(t).unwrap_or_default()))
        .collect();
        let not_schema = format!("o.object_type NOT IN ({})", schema.join(","));
        let mut wheres = vec![scope_match.to_string(), not_schema, state_sql];
        wheres.extend(where_g);
        wheres.extend(where_o);
        let where_sql = wheres.join(" AND ");
        let base = format!(
            "SELECT g.grant_id, g.grantee_key, g.label, g.kind, g.tier, g.access,
                    g.include_private, g.scope_kind, o.id,
                    COALESCE(json_extract(o.public_props_json, '$.title.value'), 'Untitled'),
                    o.object_type, o.space_id, COALESCE(s.name, o.space_id),
                    {on_expr}, g.created_at, g.last_used_at
             FROM access_grants g JOIN objects o ON {scope_match}
             LEFT JOIN spaces s ON s.space_id = o.space_id
             WHERE {where_sql}"
        );
        let conn = self.indexer().connection();
        let mut stmt = conn
            .prepare(&base)
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        let rows_iter = stmt
            .query_map(params_from_iter(params.iter()), |r| {
                let kind: String = r.get(3)?;
                let tier: Option<String> = r.get(4)?;
                let access: String = r.get(5)?;
                let kind = GranteeKind::parse(&kind).unwrap_or(GranteeKind::Ai);
                let tier = tier.as_deref().and_then(Tier::parse);
                let type_json: String = r.get(10)?;
                Ok(AccessRow {
                    grant_id: r.get(0)?,
                    grantee_key: r.get(1)?,
                    grantee_label: r.get(2)?,
                    kind,
                    tier,
                    access: GrantAccess::parse(&access).unwrap_or(GrantAccess::Read),
                    private: private_label(kind, tier, r.get::<_, i64>(6)? != 0).to_string(),
                    via: r.get(7)?,
                    object_id: Some(r.get(8)?),
                    object_title: Some(r.get(9)?),
                    type_key: serde_json::from_str::<ObjectType>(&type_json)
                        .ok()
                        .map(|t| t.canonical_name().to_string()),
                    space_id: r.get(11)?,
                    space_name: r.get(12)?,
                    on: r.get::<_, i64>(13)? != 0,
                    since: r.get(14)?,
                    last_used_at: r.get(15)?,
                    space_count: 1,
                    object_count: 1,
                })
            })
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        let mut rows: Vec<AccessRow> = rows_iter
            .collect::<Result<_, _>>()
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;

        if query.group_by == AccessGroupBy::Grantee {
            let mut grouped: BTreeMap<String, (AccessRow, std::collections::BTreeSet<String>)> =
                BTreeMap::new();
            for row in rows {
                let entry = grouped.entry(row.grantee_key.clone()).or_insert_with(|| {
                    let mut first = row.clone();
                    first.object_id = None;
                    first.object_title = None;
                    first.type_key = None;
                    first.object_count = 0;
                    (first, std::collections::BTreeSet::new())
                });
                entry.0.object_count += 1;
                entry.0.on |= row.on;
                entry.0.last_used_at = entry.0.last_used_at.max(row.last_used_at);
                entry.1.insert(row.space_id.clone());
            }
            // Grantees whose grants match no object yet (an empty Space) still show.
            if query.object_ids.is_empty() && query.type_keys.is_empty() && query.text.is_empty()
            {
                for g in self.list_access_grants(None)? {
                    let active = g.is_active();
                    let wanted_state = match query.state {
                        AccessState::On => active,
                        AccessState::Off => !active,
                        AccessState::All => true,
                    };
                    let space = match &g.scope {
                        super::GrantScope::Space { space_id }
                        | super::GrantScope::Object { space_id, .. } => space_id.clone(),
                        super::GrantScope::Type { space_id, .. } => {
                            space_id.clone().unwrap_or_default()
                        }
                    };
                    if !wanted_state
                        || grouped.contains_key(&g.grantee.key)
                        || (!query.kinds.is_empty() && !query.kinds.contains(&g.grantee.kind))
                        || (!query.tiers.is_empty()
                            && !g.grantee.tier.is_some_and(|t| query.tiers.contains(&t)))
                        || (!query.grantee_keys.is_empty()
                            && !query.grantee_keys.contains(&g.grantee.key))
                        || (!query.space_ids.is_empty() && !query.space_ids.contains(&space))
                        || query.access.is_some_and(|a| a != g.access)
                    {
                        continue;
                    }
                    let private =
                        private_label(g.grantee.kind, g.grantee.tier, g.include_private);
                    if query.private.is_some_and(|p| p != (private == "yes")) {
                        continue;
                    }
                    let mut spaces = std::collections::BTreeSet::new();
                    if !space.is_empty() {
                        spaces.insert(space.clone());
                    }
                    grouped.insert(
                        g.grantee.key.clone(),
                        (
                            AccessRow {
                                grant_id: g.grant_id.clone(),
                                grantee_key: g.grantee.key.clone(),
                                grantee_label: g.grantee.label.clone(),
                                kind: g.grantee.kind,
                                tier: g.grantee.tier,
                                access: g.access,
                                private: private.to_string(),
                                via: "space".into(),
                                object_id: None,
                                object_title: None,
                                type_key: None,
                                space_id: space,
                                space_name: String::new(),
                                on: active,
                                since: g.created_at,
                                last_used_at: g.last_used_at,
                                space_count: 0,
                                object_count: 0,
                            },
                            spaces,
                        ),
                    );
                }
            }
            rows = grouped
                .into_values()
                .map(|(mut r, spaces)| {
                    r.space_count = spaces.len();
                    r
                })
                .collect();
        }

        let mut counts_by_kind: BTreeMap<String, usize> = BTreeMap::new();
        let mut seen = std::collections::BTreeSet::new();
        for row in &rows {
            if seen.insert(row.grantee_key.clone()) {
                *counts_by_kind
                    .entry(row.kind.as_str().to_string())
                    .or_default() += 1;
            }
        }

        let (col, desc) = match query.sort.strip_prefix('-') {
            Some(c) => (c, true),
            None => (query.sort.as_str(), false),
        };
        let space_first = query.group_by == AccessGroupBy::Space;
        rows.sort_by(|a, b| {
            let primary = if space_first {
                a.space_name.cmp(&b.space_name)
            } else {
                std::cmp::Ordering::Equal
            };
            let ord = match col {
                "object" => a.object_title.cmp(&b.object_title),
                "type" => a.type_key.cmp(&b.type_key),
                "space" => a.space_name.cmp(&b.space_name),
                "kind" => a.kind.cmp(&b.kind).then(a.tier.cmp(&b.tier)),
                "access" => a.access.as_str().cmp(b.access.as_str()),
                "since" => a.since.cmp(&b.since),
                "last_used" => a.last_used_at.cmp(&b.last_used_at),
                _ => a
                    .kind
                    .cmp(&b.kind)
                    .then(a.tier.cmp(&b.tier))
                    .then(a.grantee_label.cmp(&b.grantee_label))
                    .then(a.object_title.cmp(&b.object_title)),
            };
            primary.then(if desc { ord.reverse() } else { ord })
        });
        let total = rows.len();
        let limit = if query.limit == 0 { 100 } else { query.limit };
        let rows = rows.into_iter().skip(query.offset).take(limit).collect();
        Ok(AccessPage {
            rows,
            total,
            counts_by_kind,
        })
    }
}
