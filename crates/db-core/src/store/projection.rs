//! SQLite projection rebuild and paged SQL queries.

use rusqlite::Connection;
use std::collections::BTreeMap;

use crate::crdt::ManagedDoc;
use crate::indexer::IndexerError;
use crate::store::changes::{self, load_change_records_for_object, load_snapshot};
use crate::types::{
    FilterOperator, FilterPredicate, ObjectDoc, ObjectType, PropertyValue, QueryCapability,
};
use crate::vault::VaultError;

#[derive(Debug, Clone)]
pub struct ObjectQuery {
    pub space_id: String,
    /// Types to include. Empty means every type in the space (the legacy
    /// `query_objects(..., None, ...)` wrapper).
    pub object_types: Vec<ObjectType>,
    pub filters: Vec<FilterPredicate>,
    /// `(property_key, ascending)`. Applied in SQL by [`query_page_sql`].
    pub sort: Vec<(String, bool)>,
    pub offset: usize,
    pub limit: usize,
}

impl ObjectQuery {
    pub fn in_space(space_id: impl Into<String>) -> Self {
        Self {
            space_id: space_id.into(),
            object_types: Vec::new(),
            filters: Vec::new(),
            sort: Vec::new(),
            offset: 0,
            limit: usize::MAX / 4,
        }
    }

    pub fn with_type(mut self, object_type: ObjectType) -> Self {
        self.object_types = vec![object_type];
        self
    }

    pub fn with_types(mut self, object_types: impl Into<Vec<ObjectType>>) -> Self {
        self.object_types = object_types.into();
        self
    }

    pub fn with_filters(mut self, filters: Vec<FilterPredicate>) -> Self {
        self.filters = filters;
        self
    }

    pub fn with_sort(mut self, sort: Vec<(String, bool)>) -> Self {
        self.sort = sort;
        self
    }

    pub fn with_page(mut self, offset: usize, limit: usize) -> Self {
        self.offset = offset;
        self.limit = limit;
        self
    }

    pub fn type_filter_active(&self) -> bool {
        !self.object_types.is_empty()
    }
}

#[derive(Debug, Clone)]
pub struct QueryPage {
    pub rows: Vec<ObjectDoc>,
    pub total: usize,
}

/// Clear `objects` and refill from snapshots (replaying changes when needed).
pub fn rebuild_projection(
    conn: &Connection,
    upsert: &dyn Fn(&ObjectDoc) -> Result<(), IndexerError>,
) -> Result<usize, VaultError> {
    conn.execute("DELETE FROM objects", [])
        .map_err(|e| VaultError::InvalidInput(e.to_string()))?;

    let mut stmt = conn
        .prepare("SELECT object_id FROM snapshots")
        .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
    let ids: Vec<String> = stmt
        .query_map([], |row| row.get(0))
        .map_err(|e| VaultError::InvalidInput(e.to_string()))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| VaultError::InvalidInput(e.to_string()))?;

    // Also cover objects that only have changes (no snapshot yet).
    let mut change_ids_stmt = conn
        .prepare("SELECT DISTINCT object_id FROM changes")
        .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
    let change_ids: Vec<String> = change_ids_stmt
        .query_map([], |row| row.get(0))
        .map_err(|e| VaultError::InvalidInput(e.to_string()))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| VaultError::InvalidInput(e.to_string()))?;

    let mut all_ids: BTreeMap<String, ()> = BTreeMap::new();
    for id in ids.into_iter().chain(change_ids) {
        all_ids.insert(id, ());
    }

    let mut count = 0usize;
    for object_id in all_ids.keys() {
        let managed = load_managed_from_store(conn, object_id)?;
        let Some(managed) = managed else {
            continue;
        };
        upsert(&managed.doc).map_err(VaultError::Indexer)?;
        count += 1;
    }
    Ok(count)
}

pub fn load_managed_from_store(
    conn: &Connection,
    object_id: &str,
) -> Result<Option<ManagedDoc>, VaultError> {
    if let Some((_heads, doc_bytes)) = load_snapshot(conn, object_id)? {
        let managed = ManagedDoc::load_from_automerge_bytes(object_id, &doc_bytes)?;
        return Ok(Some(managed));
    }

    let records = load_change_records_for_object(conn, object_id)?;
    if records.is_empty() {
        return Ok(None);
    }

    let mut am = automerge::AutoCommit::new();
    // Apply in dependency order (created_at already ordered; also topo by deps).
    let mut applied = std::collections::HashSet::new();
    let mut remaining = records;
    while !remaining.is_empty() {
        let before = remaining.len();
        remaining.retain(|rec| {
            let deps_ok = rec.deps.iter().all(|d| applied.contains(d));
            if !deps_ok {
                return true; // keep
            }
            if changes::apply_change_payload_to_doc(&mut am, &rec.payload).is_ok() {
                applied.insert(rec.hash);
            }
            false // remove
        });
        if remaining.len() == before {
            return Err(VaultError::InvalidInput(format!(
                "unresolvable change deps for {object_id}"
            )));
        }
    }
    let bytes = am.save();
    let managed = ManagedDoc::load_from_automerge_bytes(object_id, &bytes)?;
    Ok(Some(managed))
}

/// Build a SQL-backed page over the projection with JSON filters/sorts.
pub fn query_page_sql(
    conn: &Connection,
    query: &ObjectQuery,
    capability: Option<&QueryCapability>,
    row_to_doc: &dyn Fn(&rusqlite::Row<'_>) -> rusqlite::Result<ObjectDoc>,
) -> Result<QueryPage, VaultError> {
    let Some(capability) = capability else {
        return Ok(QueryPage {
            rows: Vec::new(),
            total: 0,
        });
    };
    if !capability.allows_space(&query.space_id) {
        return Ok(QueryPage {
            rows: Vec::new(),
            total: 0,
        });
    }

    let mut where_clauses = vec![
        "o.space_id = ?1".to_string(),
        "COALESCE(json_extract(o.public_props_json, '$.archived.value'), 0) != 1".to_string(),
    ];
    let mut params_vec: Vec<Box<dyn rusqlite::types::ToSql>> =
        vec![Box::new(query.space_id.clone())];

    // Grantee: the ledger check is part of the same statement (no cache), so a
    // switch takes effect on the next call (`ENG.VLT.420.401.COR`).
    if let QueryCapability::Grantee { grantee_key, .. } = capability {
        where_clauses.push(format!(
            "EXISTS (SELECT 1 FROM access_grants g WHERE g.grantee_key = ?{} AND {})",
            params_vec.len() + 1,
            crate::access::covers_sql()
        ));
        params_vec.push(Box::new(grantee_key.clone()));
    }

    if !query.object_types.is_empty() {
        let mut placeholders = Vec::with_capacity(query.object_types.len());
        for object_type in &query.object_types {
            let type_json =
                serde_json::to_string(&object_type.clone().folded()).map_err(VaultError::Json)?;
            placeholders.push(format!("?{}", params_vec.len() + 1));
            params_vec.push(Box::new(type_json));
        }
        where_clauses.push(format!("o.object_type IN ({})", placeholders.join(", ")));
    }

    for pred in &query.filters {
        push_sql_filter(&mut where_clauses, &mut params_vec, pred);
    }

    let mut order_clauses = Vec::new();
    for (key, asc) in &query.sort {
        order_clauses.push(sql_sort_clause(key, *asc));
    }
    if order_clauses.is_empty() {
        order_clauses.push("o.updated_at DESC".into());
        order_clauses.push("o.created_at DESC".into());
    }
    order_clauses.push("o.id ASC".into());

    let where_sql = where_clauses.join(" AND ");
    let order_sql = order_clauses.join(", ");

    let count_sql = format!("SELECT COUNT(*) FROM objects o WHERE {where_sql}");

    let param_refs: Vec<&dyn rusqlite::types::ToSql> =
        params_vec.iter().map(|p| p.as_ref()).collect();
    let total: i64 = conn
        .query_row(&count_sql, param_refs.as_slice(), |row| row.get(0))
        .map_err(|e| VaultError::InvalidInput(e.to_string()))?;

    let select_sql = format!(
        "SELECT o.id, o.space_id, o.object_type, o.visibility, o.public_props_json, o.private_props_json,
                o.author_pubkey, o.signature, o.created_at, o.updated_at, o.automerge_bytes
         FROM objects o
         WHERE {where_sql}
         ORDER BY {order_sql}
         LIMIT ?{} OFFSET ?{}",
        params_vec.len() + 1,
        params_vec.len() + 2
    );

    params_vec.push(Box::new(query.limit as i64));
    params_vec.push(Box::new(query.offset as i64));
    let param_refs: Vec<&dyn rusqlite::types::ToSql> =
        params_vec.iter().map(|p| p.as_ref()).collect();

    let mut stmt = conn
        .prepare(&select_sql)
        .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
    let rows_iter = stmt
        .query_map(param_refs.as_slice(), |row| row_to_doc(row))
        .map_err(|e| VaultError::InvalidInput(e.to_string()))?;

    let mut rows = Vec::new();
    for r in rows_iter {
        let mut doc = r.map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        if !capability.allows_object(&doc.id) {
            continue;
        }
        if !capability.allow_private_fields() {
            doc.private_properties.clear();
        }
        rows.push(doc);
    }

    Ok(QueryPage {
        rows,
        total: total as usize,
    })
}

/// Alias keys used in views (`due`) onto the stored property (`due_date`).
pub fn canonical_property_key(key: &str) -> &str {
    match key {
        "due" | "due_at" => "due_date",
        "title" => "name",
        "created" | "created_date" => "created_at",
        "modified" | "last_modified_date" => "updated_at",
        other => other,
    }
}

fn sql_value_expr(key: &str) -> String {
    match canonical_property_key(key) {
        "created_at" => "o.created_at".into(),
        "updated_at" => "o.updated_at".into(),
        "due_date" => coalesce_json_keys(&[crate::DUE_DATE_KEY, crate::DUE_DATE_LEGACY_KEY]),
        "name" => coalesce_json_keys(&["title", "name"]),
        other => coalesce_json_keys(&[other]),
    }
}

fn coalesce_json_keys(keys: &[&str]) -> String {
    let mut parts = Vec::new();
    for key in keys {
        let path = json_prop_path_raw(key);
        parts.push(format!("json_extract(o.public_props_json, '{path}')"));
        parts.push(format!("json_extract(o.private_props_json, '{path}')"));
    }
    format!("COALESCE({})", parts.join(", "))
}

fn push_sql_filter(
    where_clauses: &mut Vec<String>,
    params_vec: &mut Vec<Box<dyn rusqlite::types::ToSql>>,
    pred: &FilterPredicate,
) {
    let expr = sql_value_expr(&pred.property_key);
    let idx = params_vec.len() + 1;
    match pred.operator {
        FilterOperator::Eq => match &pred.value {
            PropertyValue::Number(n) => {
                where_clauses.push(format!("CAST({expr} AS REAL) = ?{idx}"));
                params_vec.push(Box::new(*n));
            }
            PropertyValue::Boolean(b) => {
                where_clauses.push(format!("COALESCE(CAST({expr} AS INTEGER), 0) = ?{idx}"));
                params_vec.push(Box::new(if *b { 1i64 } else { 0i64 }));
            }
            PropertyValue::DateTime(ts) => {
                where_clauses.push(format!("CAST({expr} AS INTEGER) = ?{idx}"));
                params_vec.push(Box::new(*ts));
            }
            other => {
                if pred.property_key == "status" {
                    let aliases = crate::status_storage_aliases(&property_sql_literal(other));
                    if !aliases.is_empty() {
                        let mut parts = Vec::new();
                        for alias in aliases {
                            let i = params_vec.len() + 1;
                            parts.push(format!("{expr} = ?{i}"));
                            params_vec.push(Box::new((*alias).to_string()));
                        }
                        where_clauses.push(format!("({})", parts.join(" OR ")));
                        return;
                    }
                }
                if let Some(ids) = membership_ids(other) {
                    push_membership_filter(where_clauses, params_vec, &expr, &ids, false);
                    return;
                }
                let needle = property_sql_literal(other);
                where_clauses.push(format!(
                    "({expr} = ?{idx} OR {membership})",
                    membership = sql_membership(&expr, idx)
                ));
                params_vec.push(Box::new(needle));
            }
        },
        FilterOperator::NotEq => match &pred.value {
            PropertyValue::Number(n) => {
                where_clauses.push(format!("CAST({expr} AS REAL) != ?{idx}"));
                params_vec.push(Box::new(*n));
            }
            PropertyValue::Boolean(b) => {
                where_clauses.push(format!("COALESCE(CAST({expr} AS INTEGER), 0) != ?{idx}"));
                params_vec.push(Box::new(if *b { 1i64 } else { 0i64 }));
            }
            PropertyValue::DateTime(ts) => {
                where_clauses.push(format!("CAST({expr} AS INTEGER) != ?{idx}"));
                params_vec.push(Box::new(*ts));
            }
            other => {
                let needle = property_sql_literal(other);
                where_clauses.push(format!("COALESCE({expr}, '') != ?{idx}"));
                params_vec.push(Box::new(needle));
            }
        },
        FilterOperator::Contains => {
            if let Some(ids) = membership_ids(&pred.value) {
                push_membership_filter(where_clauses, params_vec, &expr, &ids, false);
                return;
            }
            let needle = property_sql_literal(&pred.value);
            where_clauses.push(format!(
                "(instr(CAST({expr} AS TEXT), ?{idx}) > 0 OR {membership})",
                membership = sql_membership(&expr, idx)
            ));
            params_vec.push(Box::new(needle));
        }
        FilterOperator::In => {
            let ids = membership_ids(&pred.value)
                .unwrap_or_else(|| vec![property_sql_literal(&pred.value)]);
            push_membership_filter(where_clauses, params_vec, &expr, &ids, false);
        }
        FilterOperator::Gt | FilterOperator::Gte | FilterOperator::Lt | FilterOperator::Lte => {
            let op = match pred.operator {
                FilterOperator::Gt => ">",
                FilterOperator::Gte => ">=",
                FilterOperator::Lt => "<",
                FilterOperator::Lte => "<=",
                FilterOperator::Eq
                | FilterOperator::NotEq
                | FilterOperator::Contains
                | FilterOperator::In => {
                    unreachable!("comparison arm")
                }
            };
            match &pred.value {
                PropertyValue::Number(n) => {
                    where_clauses.push(format!("CAST({expr} AS REAL) {op} ?{idx}"));
                    params_vec.push(Box::new(*n));
                }
                PropertyValue::DateTime(ts) => {
                    where_clauses.push(format!("CAST({expr} AS INTEGER) {op} ?{idx}"));
                    params_vec.push(Box::new(*ts));
                }
                other => {
                    let needle = property_sql_literal(other);
                    where_clauses.push(format!("{expr} {op} ?{idx}"));
                    params_vec.push(Box::new(needle));
                }
            }
        }
    }
}

fn sql_sort_clause(key: &str, asc: bool) -> String {
    let dir = if asc { "ASC" } else { "DESC" };
    let expr = sql_value_expr(key);
    match canonical_property_key(key) {
        "created_at" | "updated_at" => format!("{expr} {dir}"),
        _ => format!(
            "CASE WHEN {expr} IS NULL OR CAST({expr} AS TEXT) = '' THEN 1 ELSE 0 END, {expr} {dir}"
        ),
    }
}

fn json_prop_path_raw(key: &str) -> String {
    let safe: String = key
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    format!("$.{safe}.value")
}

fn membership_ids(value: &PropertyValue) -> Option<Vec<String>> {
    match value {
        PropertyValue::Objects(ids)
        | PropertyValue::Files(ids)
        | PropertyValue::MultiSelect(ids)
            if !ids.is_empty() =>
        {
            Some(ids.clone())
        }
        _ => None,
    }
}

fn sql_membership(expr: &str, idx: usize) -> String {
    format!(
        "EXISTS (SELECT 1 FROM json_each(CASE \
            WHEN {expr} IS NULL THEN json('[]') \
            WHEN json_valid({expr}) AND json_type({expr}) = 'array' THEN {expr} \
            ELSE json_array({expr}) END) WHERE json_each.value = ?{idx})"
    )
}

fn push_membership_filter(
    where_clauses: &mut Vec<String>,
    params_vec: &mut Vec<Box<dyn rusqlite::types::ToSql>>,
    expr: &str,
    ids: &[String],
    negate: bool,
) {
    if ids.is_empty() {
        where_clauses.push(if negate { "1=1".into() } else { "1=0".into() });
        return;
    }
    let mut parts = Vec::new();
    for id in ids {
        let i = params_vec.len() + 1;
        parts.push(sql_membership(expr, i));
        params_vec.push(Box::new(id.clone()));
    }
    let clause = parts.join(" OR ");
    if negate {
        where_clauses.push(format!("NOT ({clause})"));
    } else {
        where_clauses.push(format!("({clause})"));
    }
}

fn property_sql_literal(value: &PropertyValue) -> String {
    match value {
        PropertyValue::Text(s) | PropertyValue::Select(s) | PropertyValue::Object(s) => s.clone(),
        PropertyValue::CidAttachment(h) => h.as_str().to_string(),
        PropertyValue::Number(n) => n.to_string(),
        PropertyValue::Boolean(b) => if *b { "1" } else { "0" }.to_string(),
        PropertyValue::DateTime(ts) => ts.to_string(),
        other => serde_json::to_string(other).unwrap_or_default(),
    }
}

/// Import a legacy `automerge/<id>.am` file as a snapshot when none exists.
pub fn import_legacy_am_file(
    conn: &Connection,
    object_id: &str,
    am_bytes: &[u8],
) -> Result<(), VaultError> {
    if load_snapshot(conn, object_id)?.is_some() {
        return Ok(());
    }
    let mut am = automerge::AutoCommit::load(am_bytes)
        .map_err(|e| VaultError::InvalidInput(format!("legacy .am load: {e}")))?;
    let heads: Vec<[u8; 32]> = am
        .get_heads()
        .into_iter()
        .map(changes::hash_to_bytes)
        .collect();
    let doc = am.save();
    changes::upsert_snapshot(conn, object_id, &heads, &doc)?;
    changes::replace_object_heads(conn, object_id, &heads)?;
    Ok(())
}
