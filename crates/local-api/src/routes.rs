//! HTTP routes — every handler builds a capability and calls vault query APIs.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::IntoResponse;
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use db_core::{
    LocalApiKey, ObjectDoc, ObjectType, PropertyFormat, PropertyValue, VaultError, VaultManager,
};
use serde::Deserialize;
use serde_json::{json, Value};
use tower_http::trace::TraceLayer;

use crate::auth::{self, AuthState, PairRequest};

#[derive(Clone)]
pub struct AppState {
    pub vault: Arc<Mutex<VaultManager>>,
    pub auth: AuthState,
}

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/v1/auth/pair", post(pair))
        .route("/v1/spaces", get(list_spaces))
        .route(
            "/v1/spaces/:space_id/objects",
            get(list_objects).post(create_object),
        )
        .route(
            "/v1/objects/:object_id",
            get(get_object).patch(update_properties),
        )
        .route("/v1/objects/:object_id/reading-order", get(reading_order))
        .route("/v1/spaces/:space_id/types", get(list_types))
        .route("/v1/spaces/:space_id/properties", get(list_properties))
        .route("/v1/spaces/:space_id/options", get(list_options))
        .route("/v1/spaces/:space_id/templates", get(list_templates))
        .route("/v1/spaces/:space_id/collections", get(list_collections))
        .route("/v1/spaces/:space_id/queries", get(list_queries))
        .route("/v1/spaces/:space_id/views", get(list_views))
        .route("/v1/views/:view_id/objects", get(query_view))
        .route("/v1/files/:object_id", get(file_meta))
        .route("/v1/search", get(search))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

async fn pair(State(state): State<AppState>, Json(body): Json<PairRequest>) -> impl IntoResponse {
    let vault = state.vault.lock().unwrap_or_else(|p| p.into_inner());
    match auth::pair(&vault, &state.auth, &body) {
        Ok(resp) => (StatusCode::OK, Json(resp)).into_response(),
        Err((code, msg)) => (code, Json(json!({ "error": msg }))).into_response(),
    }
}

async fn list_spaces(State(state): State<AppState>, headers: HeaderMap) -> impl IntoResponse {
    with_key(&state, &headers, |vault, key| {
        let rows = list_spaces_for_key(vault, key)?;
        Ok(Json(json!({ "spaces": rows })))
    })
    .await
}

#[derive(Debug, Deserialize)]
struct TypeFilter {
    #[serde(default)]
    object_type: Option<String>,
}

async fn list_objects(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(space_id): Path<String>,
    Query(q): Query<TypeFilter>,
) -> impl IntoResponse {
    with_key(&state, &headers, |vault, key| {
        refuse_space(vault, key, &space_id, false)?;
        let cap = key_capability(vault, key)?;
        let ty = q
            .object_type
            .as_deref()
            .and_then(ObjectType::from_canonical_name);
        let docs = vault
            .query_objects(&space_id, ty.as_ref(), &[], Some(&cap))
            .map_err(internal)?;
        Ok(Json(json!({ "objects": docs_json(&docs) })))
    })
    .await
}

#[derive(Debug, Deserialize)]
struct CreateObjectBody {
    #[serde(default = "default_type")]
    object_type: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    status: Option<String>,
}

fn default_type() -> String {
    "page".into()
}

async fn create_object(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(space_id): Path<String>,
    Json(body): Json<CreateObjectBody>,
) -> impl IntoResponse {
    with_key(&state, &headers, |vault, key| {
        let doc = create_object_for_key(
            vault,
            key,
            &space_id,
            &body.object_type,
            &body.title,
            body.status.as_deref(),
        )?;
        Ok((StatusCode::CREATED, Json(doc)))
    })
    .await
}

async fn get_object(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(object_id): Path<String>,
) -> impl IntoResponse {
    with_key(&state, &headers, |vault, key| {
        Ok(Json(get_object_for_key(vault, key, &object_id)?))
    })
    .await
}

#[derive(Debug, Deserialize)]
struct UpdatePropsBody {
    #[serde(default)]
    properties: BTreeMap<String, Value>,
}

async fn update_properties(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(object_id): Path<String>,
    Json(body): Json<UpdatePropsBody>,
) -> impl IntoResponse {
    with_key(&state, &headers, |vault, key| {
        Ok(Json(update_properties_for_key(
            vault,
            key,
            &object_id,
            &body.properties,
        )?))
    })
    .await
}

async fn reading_order(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(object_id): Path<String>,
) -> impl IntoResponse {
    with_key(&state, &headers, |vault, key| {
        load_for_key(vault, key, &object_id, false, "object")?;
        let order = vault
            .reading_order_via_local_api(&object_id)
            .map_err(internal)?;
        Ok(Json(order))
    })
    .await
}

async fn list_types(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(space_id): Path<String>,
) -> impl IntoResponse {
    list_typed(&state, &headers, &space_id, ObjectType::TypeObject, "types").await
}

async fn list_properties(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(space_id): Path<String>,
) -> impl IntoResponse {
    list_typed(
        &state,
        &headers,
        &space_id,
        ObjectType::PropertyObject,
        "properties",
    )
    .await
}

async fn list_options(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(space_id): Path<String>,
) -> impl IntoResponse {
    list_typed(
        &state,
        &headers,
        &space_id,
        ObjectType::OptionObject,
        "options",
    )
    .await
}

async fn list_templates(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(space_id): Path<String>,
) -> impl IntoResponse {
    list_typed(
        &state,
        &headers,
        &space_id,
        ObjectType::Template,
        "templates",
    )
    .await
}

async fn list_collections(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(space_id): Path<String>,
) -> impl IntoResponse {
    list_typed(
        &state,
        &headers,
        &space_id,
        ObjectType::Collection,
        "collections",
    )
    .await
}

async fn list_queries(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(space_id): Path<String>,
) -> impl IntoResponse {
    list_typed(&state, &headers, &space_id, ObjectType::Query, "queries").await
}

async fn list_views(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(space_id): Path<String>,
) -> impl IntoResponse {
    list_typed(&state, &headers, &space_id, ObjectType::View, "views").await
}

async fn query_view(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(view_id): Path<String>,
) -> impl IntoResponse {
    with_key(&state, &headers, |vault, key| {
        Ok(Json(query_view_for_key(vault, key, &view_id)?))
    })
    .await
}

async fn file_meta(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(object_id): Path<String>,
) -> impl IntoResponse {
    with_key(&state, &headers, |vault, key| {
        let doc = load_for_key(vault, key, &object_id, false, "file")?;
        let cid = prop_text(&doc, "cid").or_else(|| prop_text(&doc, "blob_cid"));
        let bytes = prop_number(&doc, "byte_len").or_else(|| prop_number(&doc, "size"));
        Ok(Json(json!({
            "id": doc.id,
            "space_id": doc.space_id,
            "title": doc.title(),
            "object_type": doc.object_type.canonical_name(),
            "cid": cid,
            "byte_len": bytes,
        })))
    })
    .await
}

#[derive(Debug, Deserialize)]
struct SearchQuery {
    q: String,
}

async fn search(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<SearchQuery>,
) -> impl IntoResponse {
    with_key(&state, &headers, |vault, key| {
        Ok(Json(json!({ "hits": search_for_key(vault, key, &q.q)? })))
    })
    .await
}

async fn list_typed(
    state: &AppState,
    headers: &HeaderMap,
    space_id: &str,
    object_type: ObjectType,
    key_name: &str,
) -> axum::response::Response {
    let key_name = key_name.to_string();
    let space_id = space_id.to_string();
    with_key(state, headers, move |vault, key| {
        let rows = list_typed_for_key(vault, key, &space_id, &object_type)?;
        Ok(Json(json!({ key_name: rows })))
    })
    .await
}

async fn with_key<F, T>(state: &AppState, headers: &HeaderMap, f: F) -> axum::response::Response
where
    F: FnOnce(&VaultManager, &LocalApiKey) -> Result<T, (StatusCode, String)>,
    T: IntoResponse,
{
    let auth_header = headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok());
    let vault = state.vault.lock().unwrap_or_else(|p| p.into_inner());
    match auth::require_key(&vault, auth_header) {
        Ok(key) => match f(&vault, &key) {
            Ok(ok) => ok.into_response(),
            Err((code, msg)) => (code, Json(json!({ "error": msg }))).into_response(),
        },
        Err((code, msg)) => (code, Json(json!({ "error": msg }))).into_response(),
    }
}

fn refuse_space(
    vault: &VaultManager,
    key: &LocalApiKey,
    space_id: &str,
    write: bool,
) -> Result<(), (StatusCode, String)> {
    let in_ledger = vault
        .check_space_access(&key.grantee_key(), space_id, write)
        .map_err(internal)?;
    if key.allows(space_id, write) && in_ledger {
        Ok(())
    } else {
        Err((
            StatusCode::FORBIDDEN,
            format!("key cannot access space {space_id}"),
        ))
    }
}

fn internal(err: impl ToString) -> (StatusCode, String) {
    (StatusCode::INTERNAL_SERVER_ERROR, err.to_string())
}

fn docs_json(docs: &[ObjectDoc]) -> Vec<Value> {
    docs.iter().map(doc_json).collect()
}

fn doc_json(doc: &ObjectDoc) -> Value {
    json!({
        "id": doc.id,
        "space_id": doc.space_id,
        "object_type": doc.object_type.canonical_name(),
        "title": doc.title(),
        "public_properties": props_json(&doc.public_properties),
        "private_properties": props_json(&doc.private_properties),
        "updated_at": doc.updated_at,
    })
}

fn props_json(map: &BTreeMap<String, PropertyValue>) -> BTreeMap<String, Value> {
    map.iter()
        .map(|(k, v)| (k.clone(), property_to_json(v)))
        .collect()
}

fn property_to_json(value: &PropertyValue) -> Value {
    match value {
        PropertyValue::Text(t)
        | PropertyValue::Select(t)
        | PropertyValue::Url(t)
        | PropertyValue::Email(t)
        | PropertyValue::Phone(t)
        | PropertyValue::Object(t) => json!(t),
        PropertyValue::Number(n) => json!(n),
        PropertyValue::Boolean(b) => json!(b),
        PropertyValue::DateTime(d) => json!(d),
        PropertyValue::MultiSelect(items)
        | PropertyValue::Objects(items)
        | PropertyValue::Files(items) => json!(items),
        PropertyValue::CidAttachment(cid) => json!(cid.to_string()),
        PropertyValue::MultiValueConflict(items) => {
            json!(items.iter().map(property_to_json).collect::<Vec<_>>())
        }
    }
}

fn value_to_property(value: &Value) -> PropertyValue {
    match value {
        Value::Bool(b) => PropertyValue::Boolean(*b),
        Value::Number(n) => PropertyValue::Number(n.as_f64().unwrap_or(0.0)),
        Value::String(s) => PropertyValue::Text(s.clone()),
        Value::Array(items) => PropertyValue::MultiSelect(
            items
                .iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect(),
        ),
        other => PropertyValue::Text(other.to_string()),
    }
}

fn prop_text(doc: &ObjectDoc, key: &str) -> Option<String> {
    doc.public_properties
        .get(key)
        .or_else(|| doc.private_properties.get(key))
        .and_then(PropertyValue::as_text)
        .map(str::to_string)
}

fn prop_number(doc: &ObjectDoc, key: &str) -> Option<f64> {
    match doc
        .public_properties
        .get(key)
        .or_else(|| doc.private_properties.get(key))
    {
        Some(PropertyValue::Number(n)) => Some(*n),
        _ => None,
    }
}

/// Error from a shared helper: HTTP status plus a message. MCP uses the message.
pub type KeyFailure = (StatusCode, String);

/// Refuse unless the key holds this named scope.
pub fn require_scope(key: &LocalApiKey, scope: &str) -> Result<(), KeyFailure> {
    if key.has_scope(scope) {
        Ok(())
    } else {
        Err((
            StatusCode::FORBIDDEN,
            format!("key lacks the {scope} scope"),
        ))
    }
}

fn require_type(key: &LocalApiKey, object_type: &ObjectType) -> Result<(), KeyFailure> {
    let name = object_type.canonical_name();
    if key.allows_type(name) {
        Ok(())
    } else {
        Err((
            StatusCode::FORBIDDEN,
            format!("key may not write {name} objects"),
        ))
    }
}

fn not_found(what: &str) -> KeyFailure {
    (StatusCode::NOT_FOUND, format!("{what} not found"))
}

fn bad_request(msg: impl Into<String>) -> KeyFailure {
    (StatusCode::BAD_REQUEST, msg.into())
}

/// Object JSON with private properties removed when the key may not read them.
fn scoped_doc_json(vault: &VaultManager, key: &LocalApiKey, doc: &ObjectDoc) -> Value {
    let private = key.has_scope(db_core::SCOPE_PRIVATE_READ)
        && matches!(
            vault.check_access(&key.grantee_key(), &doc.id, false),
            Ok(db_core::AccessDecision::Allow {
                include_private: true
            })
        );
    if private {
        doc_json(doc)
    } else {
        let mut doc = doc.clone();
        doc.private_properties.clear();
        doc_json(&doc)
    }
}

/// Load one object for a key: the object's own access is checked (not only its
/// Space), and private properties are stripped unless the key may read them.
fn load_for_key(
    vault: &VaultManager,
    key: &LocalApiKey,
    object_id: &str,
    write: bool,
    what: &str,
) -> Result<ObjectDoc, KeyFailure> {
    let cap = key_capability(vault, key)?;
    let doc = match vault.get_object_with_capability(object_id, &cap) {
        Ok(Some(doc)) => doc,
        Ok(None) => return Err(not_found(what)),
        Err(VaultError::AccessDenied(_)) => {
            return Err((StatusCode::FORBIDDEN, format!("{what} not in key scope")))
        }
        Err(e) => return Err(internal(e)),
    };
    refuse_space(vault, key, &doc.space_id, write)?;
    if write
        && vault
            .check_access(&key.grantee_key(), object_id, true)
            .map_err(internal)?
            == db_core::AccessDecision::Deny
    {
        return Err((StatusCode::FORBIDDEN, format!("{what} not in key scope")));
    }
    Ok(doc)
}

/// The key's capability, read from the access ledger on every call (no cache).
fn key_capability(
    vault: &VaultManager,
    key: &LocalApiKey,
) -> Result<db_core::QueryCapability, (StatusCode, String)> {
    vault
        .grantee_capability(&key.grantee_key())
        .map_err(internal)
}

// ---- Shared handler surface (HTTP routes and the AI plugin's MCP tools) ----
// Every function checks the key's Space and access scope before touching the vault.

pub fn list_spaces_for_key(
    vault: &VaultManager,
    key: &LocalApiKey,
) -> Result<Vec<Value>, KeyFailure> {
    let cap = key_capability(vault, key)?;
    let spaces = vault.list_spaces().map_err(internal)?;
    Ok(spaces
        .into_iter()
        .filter(|s| cap.allows_space(&s.space_id))
        .map(|s| {
            json!({
                "id": s.space_id,
                "name": s.name,
                "visibility": format!("{:?}", s.visibility).to_lowercase(),
            })
        })
        .collect())
}

pub fn search_for_key(
    vault: &VaultManager,
    key: &LocalApiKey,
    query: &str,
) -> Result<Vec<Value>, KeyFailure> {
    let cap = key_capability(vault, key)?;
    let hits = vault.search_readable(query, None, &cap).map_err(internal)?;
    Ok(hits
        .into_iter()
        .map(|h| {
            json!({
                "kind": format!("{:?}", h.kind).to_lowercase(),
                "space_id": h.space_id,
                "object_id": h.object_id,
                "title": h.title,
                "snippet": h.snippet,
            })
        })
        .collect())
}

pub fn get_object_for_key(
    vault: &VaultManager,
    key: &LocalApiKey,
    object_id: &str,
) -> Result<Value, KeyFailure> {
    let doc = load_for_key(vault, key, object_id, false, "object")?;
    Ok(scoped_doc_json(vault, key, &doc))
}

pub fn create_object_for_key(
    vault: &VaultManager,
    key: &LocalApiKey,
    space_id: &str,
    object_type: &str,
    title: &str,
    status: Option<&str>,
) -> Result<Value, KeyFailure> {
    refuse_space(vault, key, space_id, true)?;
    let ty = ObjectType::from_canonical_name(object_type)
        .unwrap_or_else(|| ObjectType::Custom(object_type.to_string()));
    require_scope(
        key,
        if ty == ObjectType::Task {
            db_core::SCOPE_TASKS_WRITE
        } else {
            db_core::SCOPE_OBJECTS_WRITE
        },
    )?;
    require_type(key, &ty)?;
    let doc = vault
        .create_object(space_id, ty, title, status)
        .map_err(internal)?;
    Ok(doc_json(&doc))
}

pub fn update_properties_for_key(
    vault: &VaultManager,
    key: &LocalApiKey,
    object_id: &str,
    properties: &BTreeMap<String, Value>,
) -> Result<Value, KeyFailure> {
    let existing = load_for_key(vault, key, object_id, true, "object")?;
    require_scope(key, db_core::SCOPE_OBJECTS_WRITE)?;
    require_type(key, &existing.object_type)?;
    let mut last = existing;
    for (prop_key, value) in properties {
        last = vault
            .set_property_value(object_id, prop_key, value_to_property(value), true)
            .map_err(internal)?;
    }
    Ok(scoped_doc_json(vault, key, &last))
}

/// Objects of one type in a Space (types, properties, views, …).
pub fn list_typed_for_key(
    vault: &VaultManager,
    key: &LocalApiKey,
    space_id: &str,
    object_type: &ObjectType,
) -> Result<Vec<Value>, KeyFailure> {
    refuse_space(vault, key, space_id, false)?;
    let cap = key_capability(vault, key)?;
    let docs = vault
        .query_objects(space_id, Some(object_type), &[], Some(&cap))
        .map_err(internal)?;
    Ok(docs_json(&docs))
}

pub fn list_views_for_key(
    vault: &VaultManager,
    key: &LocalApiKey,
    space_id: &str,
) -> Result<Vec<Value>, KeyFailure> {
    list_typed_for_key(vault, key, space_id, &ObjectType::View)
}

pub fn list_types_for_key(
    vault: &VaultManager,
    key: &LocalApiKey,
    space_id: &str,
) -> Result<Vec<Value>, KeyFailure> {
    list_typed_for_key(vault, key, space_id, &ObjectType::TypeObject)
}

pub fn list_properties_for_key(
    vault: &VaultManager,
    key: &LocalApiKey,
    space_id: &str,
) -> Result<Vec<Value>, KeyFailure> {
    list_typed_for_key(vault, key, space_id, &ObjectType::PropertyObject)
}

pub fn query_view_for_key(
    vault: &VaultManager,
    key: &LocalApiKey,
    view_id: &str,
) -> Result<Value, KeyFailure> {
    let view = load_for_key(vault, key, view_id, false, "view")?;
    let cap = key_capability(vault, key)?;
    let docs = vault
        .query_objects(&view.space_id, None, &[], Some(&cap))
        .map_err(internal)?;
    Ok(json!({
        "view": scoped_doc_json(vault, key, &view),
        "objects": docs_json(&docs),
    }))
}

/// Parse a due date: unix milliseconds, `YYYY-MM-DD`, or RFC 3339.
pub fn parse_due(value: &Value) -> Result<i64, KeyFailure> {
    if let Some(ms) = value.as_i64() {
        return Ok(ms);
    }
    let text = value
        .as_str()
        .ok_or_else(|| bad_request("due must be a date string or unix milliseconds"))?
        .trim();
    if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(text) {
        return Ok(dt.timestamp_millis());
    }
    if let Ok(day) = chrono::NaiveDate::parse_from_str(text, "%Y-%m-%d") {
        if let Some(dt) = day.and_hms_opt(0, 0, 0) {
            return Ok(dt.and_utc().timestamp_millis());
        }
    }
    Err(bad_request(format!(
        "due {text:?} is not YYYY-MM-DD or RFC 3339"
    )))
}

/// Create a Task. `done` true starts it in Done (Status and Done agree).
pub fn create_task_for_key(
    vault: &VaultManager,
    key: &LocalApiKey,
    space_id: &str,
    title: &str,
    due: Option<&Value>,
    done: Option<bool>,
) -> Result<Value, KeyFailure> {
    refuse_space(vault, key, space_id, true)?;
    require_scope(key, db_core::SCOPE_TASKS_WRITE)?;
    require_type(key, &ObjectType::Task)?;
    if title.trim().is_empty() {
        return Err(bad_request("title is empty"));
    }
    let due_ms = due.map(parse_due).transpose()?;
    let mut doc = vault
        .create_object(space_id, ObjectType::Task, title, None)
        .map_err(internal)?;
    if let Some(ms) = due_ms {
        doc = vault
            .set_property_value(
                &doc.id,
                db_core::DUE_DATE_KEY,
                PropertyValue::DateTime(ms),
                true,
            )
            .map_err(internal)?;
    }
    if done == Some(true) {
        doc = vault
            .set_property_value(&doc.id, "done", PropertyValue::Boolean(true), true)
            .map_err(internal)?;
    }
    Ok(doc_json(&doc))
}

/// Mark a Task done or not done. Writes `done`, so Status follows.
pub fn complete_task_for_key(
    vault: &VaultManager,
    key: &LocalApiKey,
    task_id: &str,
    done: bool,
) -> Result<Value, KeyFailure> {
    let task = load_for_key(vault, key, task_id, true, "object")?;
    require_scope(key, db_core::SCOPE_TASKS_WRITE)?;
    require_type(key, &ObjectType::Task)?;
    if task.object_type != ObjectType::Task {
        return Err(bad_request(format!(
            "{task_id} is a {}, not a task",
            task.object_type.canonical_name()
        )));
    }
    let doc = vault
        .set_property_value(task_id, "done", PropertyValue::Boolean(done), true)
        .map_err(internal)?;
    Ok(scoped_doc_json(vault, key, &doc))
}

/// Set an object property (format Objects) to the given targets.
/// Refuses other formats and targets outside the key's Spaces.
pub fn link_objects_for_key(
    vault: &VaultManager,
    key: &LocalApiKey,
    object_id: &str,
    property_key: &str,
    target_ids: &[String],
) -> Result<Value, KeyFailure> {
    let source = load_for_key(vault, key, object_id, true, "object")?;
    require_scope(key, db_core::SCOPE_OBJECTS_WRITE)?;
    require_type(key, &source.object_type)?;
    let property_key = property_key.trim();
    let prop = vault
        .property_object_by_key(&source.space_id, property_key)
        .map_err(internal)?
        .ok_or_else(|| bad_request(format!("no property {property_key:?} in this Space")))?;
    let format = db_core::property_format_of(&prop);
    if format != PropertyFormat::Objects {
        return Err(bad_request(format!(
            "property {property_key:?} is {}, not an object property",
            db_core::property_format_slug(&format)
        )));
    }
    if target_ids.is_empty() {
        return Err(bad_request("target_ids is empty"));
    }
    let mut targets = Vec::with_capacity(target_ids.len());
    for target_id in target_ids {
        let target = match load_for_key(vault, key, target_id, false, "target") {
            Ok(target) => target,
            Err((StatusCode::NOT_FOUND, _)) => {
                return Err(bad_request(format!("target {target_id} not found")))
            }
            Err(_) => {
                return Err((
                    StatusCode::FORBIDDEN,
                    format!("target {target_id} is outside this key's Spaces"),
                ))
            }
        };
        targets.push(target.id);
    }
    let doc = vault
        .set_property_value(
            object_id,
            property_key,
            PropertyValue::Objects(targets),
            true,
        )
        .map_err(internal)?;
    Ok(scoped_doc_json(vault, key, &doc))
}

/// Append a text block to an object's body.
pub fn append_note_for_key(
    vault: &VaultManager,
    key: &LocalApiKey,
    object_id: &str,
    text: &str,
) -> Result<Value, KeyFailure> {
    let doc = load_for_key(vault, key, object_id, true, "object")?;
    require_scope(key, db_core::SCOPE_OBJECTS_WRITE)?;
    require_type(key, &doc.object_type)?;
    if text.trim().is_empty() {
        return Err(bad_request("text is empty"));
    }
    let block_id = vault.append_block(object_id, text).map_err(internal)?;
    Ok(json!({ "object_id": object_id, "block_id": block_id }))
}
