//! HTTP routes — every handler builds a capability and calls vault query APIs.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::IntoResponse;
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use db_core::{LocalApiKey, ObjectDoc, ObjectType, PropertyValue, VaultManager};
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
        let cap = key_capability(vault, key)?;
        let spaces = vault.list_spaces().map_err(internal)?;
        let rows: Vec<Value> = spaces
            .into_iter()
            .filter(|s| cap.allows_space(&s.space_id))
            .map(|s| {
                json!({
                    "id": s.space_id,
                    "name": s.name,
                    "visibility": format!("{:?}", s.visibility).to_lowercase(),
                })
            })
            .collect();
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
        refuse_space(vault, key, &space_id, true)?;
        let ty = ObjectType::from_canonical_name(&body.object_type)
            .unwrap_or_else(|| ObjectType::Custom(body.object_type.clone()));
        let doc = vault
            .create_object(&space_id, ty, &body.title, body.status.as_deref())
            .map_err(internal)?;
        Ok((StatusCode::CREATED, Json(doc_json(&doc))))
    })
    .await
}

async fn get_object(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(object_id): Path<String>,
) -> impl IntoResponse {
    with_key(&state, &headers, |vault, key| {
        let doc = read_object(vault, key, &object_id, false, "object not found")?;
        Ok(Json(doc_json(&doc)))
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
        let existing = read_object(vault, key, &object_id, true, "object not found")?;
        let mut last = existing;
        for (prop_key, value) in &body.properties {
            let pv = value_to_property(value);
            last = vault
                .set_property_value(&object_id, prop_key, pv, true)
                .map_err(internal)?;
        }
        strip_for_key(vault, key, &mut last);
        Ok(Json(doc_json(&last)))
    })
    .await
}

async fn reading_order(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(object_id): Path<String>,
) -> impl IntoResponse {
    with_key(&state, &headers, |vault, key| {
        let doc = read_object(vault, key, &object_id, false, "object not found")?;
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
        let view = read_object(vault, key, &view_id, false, "view not found")?;
        let cap = key_capability(vault, key)?;
        let docs = vault
            .query_objects(&view.space_id, None, &[], Some(&cap))
            .map_err(internal)?;
        Ok(Json(json!({
            "view": doc_json(&view),
            "objects": docs_json(&docs),
        })))
    })
    .await
}

async fn file_meta(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(object_id): Path<String>,
) -> impl IntoResponse {
    with_key(&state, &headers, |vault, key| {
        let doc = read_object(vault, key, &object_id, false, "file not found")?;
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
        let cap = key_capability(vault, key)?;
        let hits = vault.search_readable(&q.q, None, &cap).map_err(internal)?;
        let rows: Vec<Value> = hits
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
            .collect();
        Ok(Json(json!({ "hits": rows })))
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
        refuse_space(vault, key, &space_id, false)?;
        let cap = key_capability(vault, key)?;
        let docs = vault
            .query_objects(&space_id, Some(&object_type), &[], Some(&cap))
            .map_err(internal)?;
        Ok(Json(json!({ key_name: docs_json(&docs) })))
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

/// The one object read for an API key: Space, object scope, write scope and the
/// private-property rule (`ENG.VLT.420.401.COR`). Never call `get_object` here.
fn read_object(
    vault: &VaultManager,
    key: &LocalApiKey,
    object_id: &str,
    write: bool,
    missing: &str,
) -> Result<ObjectDoc, (StatusCode, String)> {
    let cap = key_capability(vault, key)?;
    let doc = match vault.get_object_with_capability(object_id, &cap) {
        Ok(Some(doc)) => doc,
        Ok(None) => return Err((StatusCode::NOT_FOUND, missing.to_string())),
        Err(db_core::VaultError::AccessDenied(_)) => {
            return Err((StatusCode::FORBIDDEN, "object not in key scope".into()))
        }
        Err(err) => return Err(internal(err)),
    };
    if !key.allows(&doc.space_id, write) {
        return Err((
            StatusCode::FORBIDDEN,
            format!("key cannot access space {}", doc.space_id),
        ));
    }
    if write
        && vault
            .check_access(&key.grantee_key(), object_id, true)
            .map_err(internal)?
            == db_core::AccessDecision::Deny
    {
        return Err((StatusCode::FORBIDDEN, "object not in key scope".into()));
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

fn strip_for_key(vault: &VaultManager, key: &LocalApiKey, doc: &mut ObjectDoc) {
    let private = matches!(
        vault.check_access(&key.grantee_key(), &doc.id, false),
        Ok(db_core::AccessDecision::Allow {
            include_private: true
        })
    );
    if !private {
        doc.private_properties.clear();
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

fn mcp_err((code, msg): (StatusCode, String)) -> String {
    if code == StatusCode::FORBIDDEN {
        "forbidden".into()
    } else {
        msg
    }
}

/// Shared handler surface used by MCP tools (same capability path as HTTP).
pub fn list_spaces_for_key(vault: &VaultManager, key: &LocalApiKey) -> Result<Vec<Value>, String> {
    let cap = key_capability(vault, key).map_err(mcp_err)?;
    let spaces = vault.list_spaces().map_err(|e| e.to_string())?;
    Ok(spaces
        .into_iter()
        .filter(|s| cap.allows_space(&s.space_id))
        .map(|s| {
            json!({
                "id": s.space_id,
                "name": s.name,
            })
        })
        .collect())
}

pub fn search_for_key(
    vault: &VaultManager,
    key: &LocalApiKey,
    query: &str,
) -> Result<Vec<Value>, String> {
    let cap = key_capability(vault, key).map_err(mcp_err)?;
    let hits = vault
        .search_readable(query, None, &cap)
        .map_err(|e| e.to_string())?;
    Ok(hits
        .into_iter()
        .map(|h| {
            json!({
                "object_id": h.object_id,
                "title": h.title,
                "snippet": h.snippet,
                "space_id": h.space_id,
            })
        })
        .collect())
}

pub fn get_object_for_key(
    vault: &VaultManager,
    key: &LocalApiKey,
    object_id: &str,
) -> Result<Value, String> {
    let doc = read_object(vault, key, object_id, false, "object not found").map_err(mcp_err)?;
    Ok(doc_json(&doc))
}

pub fn create_object_for_key(
    vault: &VaultManager,
    key: &LocalApiKey,
    space_id: &str,
    object_type: &str,
    title: &str,
) -> Result<Value, String> {
    refuse_space(vault, key, space_id, true).map_err(mcp_err)?;
    let ty = ObjectType::from_canonical_name(object_type)
        .unwrap_or_else(|| ObjectType::Custom(object_type.to_string()));
    let doc = vault
        .create_object(space_id, ty, title, None)
        .map_err(|e| e.to_string())?;
    Ok(doc_json(&doc))
}

pub fn update_properties_for_key(
    vault: &VaultManager,
    key: &LocalApiKey,
    object_id: &str,
    properties: &BTreeMap<String, Value>,
) -> Result<Value, String> {
    let existing = read_object(vault, key, object_id, true, "object not found").map_err(mcp_err)?;
    let mut last = existing;
    for (prop_key, value) in properties {
        last = vault
            .set_property_value(object_id, prop_key, value_to_property(value), true)
            .map_err(|e| e.to_string())?;
    }
    strip_for_key(vault, key, &mut last);
    Ok(doc_json(&last))
}

pub fn list_views_for_key(
    vault: &VaultManager,
    key: &LocalApiKey,
    space_id: &str,
) -> Result<Vec<Value>, String> {
    refuse_space(vault, key, space_id, false).map_err(mcp_err)?;
    let cap = key_capability(vault, key).map_err(mcp_err)?;
    let docs = vault
        .query_objects(space_id, Some(&ObjectType::View), &[], Some(&cap))
        .map_err(|e| e.to_string())?;
    Ok(docs_json(&docs))
}

pub fn query_view_for_key(
    vault: &VaultManager,
    key: &LocalApiKey,
    view_id: &str,
) -> Result<Value, String> {
    let view = read_object(vault, key, view_id, false, "view not found").map_err(mcp_err)?;
    let cap = key_capability(vault, key).map_err(mcp_err)?;
    let docs = vault
        .query_objects(&view.space_id, None, &[], Some(&cap))
        .map_err(|e| e.to_string())?;
    Ok(json!({
        "view": doc_json(&view),
        "objects": docs_json(&docs),
    }))
}
