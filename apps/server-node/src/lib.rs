//! Central sync node (sprint 46): persistent sealed store + Iroh peer + HTTP.

mod agent_ask;
mod auth;
mod blobs;
mod config;
mod node;
mod store;
mod sync;

pub use agent_ask::{AgentAskHttpRequest, AgentAskHttpResponse, AgentAskRelay, AGENT_ASK_ALPN};
pub use db_sync::{run_desktop_session, AgentAskWire};

pub use auth::{HttpAuth, NodeAuth};
pub use blobs::{BlobMessage, NodeBlobStore, BLOB_ALPN};
pub use node::{Node, NodeConfig};
pub use store::{is_well_formed_envelope, is_well_formed_envelope_bytes, NodeStore, Usage};

use axum::{
    body::Bytes,
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        Path, State,
    },
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    routing::{get, post, put},
    Json, Router,
};
use base64::Engine;
use db_core::types::{Blake3Hash, ObjectDoc, ObjectType, PropertyValue, SpaceId, Visibility};
use hw_solana_nfc::Ntag424TapAttestation;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;
use storage_cas::BlobStore;
use thiserror::Error;
use tokio::sync::RwLock;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum NodeError {
    #[error("config: {0}")]
    Config(String),
    #[error("store: {0}")]
    Store(String),
    #[error("auth: {0}")]
    Auth(String),
    #[error("sync: {0}")]
    Sync(String),
    #[error("quota exceeded: used {used} of {quota} bytes")]
    QuotaExceeded { used: u64, quota: u64 },
    #[error("not found: {0}")]
    NotFound(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Sqlite(#[from] rusqlite::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthResponse {
    pub status: String,
    pub service: String,
    pub version: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uptime_secs: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub store_size_bytes: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlindRelayEnvelope {
    pub envelope_id: String,
    pub space_id: SpaceId,
    pub sender_node_pubkey: String,
    pub ciphertext_base64: String,
    pub ucan_token_cid: String,
    pub timestamp_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CasUploadResponse {
    pub cid: String,
    pub deduplicated: bool,
    pub byte_len: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublicIntakeSubmission {
    pub title: String,
    pub submitter_email: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublicIntakeResponse {
    pub accepted: bool,
    pub created_object: ObjectDoc,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NtagGateRequest {
    pub attestation: Ntag424TapAttestation,
    pub required_role: Option<String>,
    pub venue: String,
    pub easter_egg_code: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NtagGateResponse {
    pub admitted: bool,
    pub role: String,
    pub show_log: Option<ObjectDoc>,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PushNoticeEnvelope {
    pub notice_id: String,
    pub space_id: SpaceId,
    pub ciphertext_base64: String,
}

/// Dewey: `ENG.SRV.020.202.SVR` — empty wake signal; no reminder body.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReminderWakePing {
    pub ping_id: String,
    pub space_id: SpaceId,
    pub object_id: String,
}

#[derive(Clone)]
pub struct ServerNodeState {
    pub cas_store: BlobStore,
    pub blind_relay_queues: Arc<RwLock<HashMap<SpaceId, Vec<BlindRelayEnvelope>>>>,
    pub intake_objects: Arc<RwLock<Vec<ObjectDoc>>>,
    pub show_logs: Arc<RwLock<Vec<ObjectDoc>>>,
    pub push_enabled: Arc<RwLock<HashMap<SpaceId, bool>>>,
    pub push_notices: Arc<RwLock<HashMap<SpaceId, Vec<PushNoticeEnvelope>>>>,
    pub reminder_wake_pings: Arc<RwLock<HashMap<SpaceId, Vec<ReminderWakePing>>>>,
    /// Present when started via [`Node::start`]; legacy unit tests leave these `None`.
    pub node_store: Option<Arc<NodeStore>>,
    pub node_auth: Option<Arc<NodeAuth>>,
    pub started_at: Option<Instant>,
    pub agent_ask: Arc<AgentAskRelay>,
}

impl ServerNodeState {
    pub fn new(cas_store: BlobStore) -> Self {
        Self {
            cas_store,
            blind_relay_queues: Arc::new(RwLock::new(HashMap::new())),
            intake_objects: Arc::new(RwLock::new(Vec::new())),
            show_logs: Arc::new(RwLock::new(Vec::new())),
            push_enabled: Arc::new(RwLock::new(HashMap::new())),
            push_notices: Arc::new(RwLock::new(HashMap::new())),
            reminder_wake_pings: Arc::new(RwLock::new(HashMap::new())),
            node_store: None,
            node_auth: None,
            started_at: None,
            agent_ask: Arc::new(AgentAskRelay::new()),
        }
    }

    fn require_http_auth(
        &self,
        headers: &HeaderMap,
    ) -> Result<(), (StatusCode, Json<serde_json::Value>)> {
        let (Some(store), Some(auth)) = (&self.node_store, &self.node_auth) else {
            return Ok(());
        };
        let account = header_str(headers, "x-central-account");
        let cert = header_str(headers, "x-central-device-cert");
        let nonce = header_str(headers, "x-central-challenge");
        let sig = header_str(headers, "x-central-signature");
        let material = HttpAuth::from_headers(account, cert, nonce, sig).map_err(|e| {
            (
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({"error": e.to_string()})),
            )
        })?;
        auth.verify_device_auth(
            store,
            &material.account_public,
            &material.device_cert,
            &material.nonce,
            &material.signature,
            true,
        )
        .map_err(|e| {
            (
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({"error": e.to_string()})),
            )
        })?;
        Ok(())
    }
}

fn header_str<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers.get(name).and_then(|v| v.to_str().ok())
}

pub fn build_router(state: ServerNodeState) -> Router {
    Router::new()
        .route("/health", get(health_handler))
        .route("/api/v1/auth/challenge", get(auth_challenge_handler))
        .route("/ws/sync", get(ws_sync_handler))
        .route(
            "/api/v1/relay/:space_id/envelopes",
            post(post_relay_envelope).get(list_relay_envelopes),
        )
        .route("/api/v1/push/:space_id", post(set_push_relay))
        .route(
            "/api/v1/push/:space_id/notices",
            post(post_push_notice).get(list_push_notices),
        )
        .route(
            "/api/v1/reminders/:space_id/wake",
            post(post_reminder_wake_ping).get(list_reminder_wake_pings),
        )
        .route("/api/v1/cas/blobs", put(put_cas_blob))
        .route("/api/v1/cas/blobs/:cid", get(get_cas_blob))
        .route("/api/v1/intake/:space_id", post(post_public_intake))
        .route(
            "/api/v1/community/verify-ntag424",
            post(verify_ntag424_handler),
        )
        .route("/v1/agent/ask", post(post_agent_ask))
        .with_state(state)
}

async fn post_agent_ask(
    State(state): State<ServerNodeState>,
    headers: HeaderMap,
    Json(body): Json<AgentAskHttpRequest>,
) -> Result<Json<AgentAskHttpResponse>, (StatusCode, Json<serde_json::Value>)> {
    state.require_http_auth(&headers)?;
    let account = header_str(&headers, "x-central-account").ok_or_else(|| {
        (
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({"error": "missing account"})),
        )
    })?;
    if body.agent.trim().is_empty() || body.question.trim().is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "agent and question are required"})),
        ));
    }
    let answer = state
        .agent_ask
        .ask(account, &body.agent, &body.question)
        .await
        .map_err(|message| {
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(serde_json::json!({"error": message})),
            )
        })?;
    Ok(Json(AgentAskHttpResponse { answer }))
}

async fn health_handler(State(state): State<ServerNodeState>) -> Json<HealthResponse> {
    let uptime_secs = state.started_at.map(|t| t.elapsed().as_secs());
    let store_size_bytes = state
        .node_store
        .as_ref()
        .and_then(|s| s.store_size_bytes().ok());
    Json(HealthResponse {
        status: "ok".to_string(),
        service: "central".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        uptime_secs,
        store_size_bytes,
    })
}

async fn auth_challenge_handler(
    State(state): State<ServerNodeState>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let auth = state.node_auth.as_ref().ok_or_else(|| {
        (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({"error": "auth not configured"})),
        )
    })?;
    let nonce = auth.issue_challenge();
    Ok(Json(serde_json::json!({
        "nonce": hex::encode(nonce),
        "node_public_key": auth.public_key_hex(),
    })))
}

async fn ws_sync_handler(
    ws: WebSocketUpgrade,
    State(state): State<ServerNodeState>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_ws_sync_socket(socket, state))
}

async fn handle_ws_sync_socket(mut socket: WebSocket, state: ServerNodeState) {
    while let Some(Ok(msg)) = socket.recv().await {
        match msg {
            Message::Text(text) => {
                if text == "ping" {
                    let _ = socket.send(Message::Text("pong".to_string())).await;
                } else if let Ok(env) = serde_json::from_str::<BlindRelayEnvelope>(&text) {
                    let mut guard = state.blind_relay_queues.write().await;
                    guard
                        .entry(env.space_id.clone())
                        .or_default()
                        .push(env.clone());
                    let ack = serde_json::json!({
                        "ack_envelope_id": env.envelope_id,
                        "space_id": env.space_id,
                    });
                    let _ = socket.send(Message::Text(ack.to_string())).await;
                }
            }
            Message::Close(_) => break,
            _ => {}
        }
    }
}

async fn post_relay_envelope(
    Path(space_id): Path<String>,
    State(state): State<ServerNodeState>,
    headers: HeaderMap,
    Json(mut envelope): Json<BlindRelayEnvelope>,
) -> Result<(StatusCode, Json<BlindRelayEnvelope>), (StatusCode, Json<serde_json::Value>)> {
    state.require_http_auth(&headers)?;
    envelope.space_id = space_id.clone();
    let mut guard = state.blind_relay_queues.write().await;
    guard.entry(space_id).or_default().push(envelope.clone());
    Ok((StatusCode::CREATED, Json(envelope)))
}

async fn set_push_relay(
    Path(space_id): Path<String>,
    State(state): State<ServerNodeState>,
    headers: HeaderMap,
    Json(body): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    state.require_http_auth(&headers)?;
    let enabled = body
        .get("enabled")
        .and_then(|value| value.as_bool())
        .ok_or_else(|| {
            (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({"error": "enabled must be a boolean"})),
            )
        })?;
    state
        .push_enabled
        .write()
        .await
        .insert(space_id.clone(), enabled);
    Ok(Json(serde_json::json!({
        "space_id": space_id,
        "enabled": enabled,
    })))
}

async fn post_push_notice(
    Path(space_id): Path<String>,
    State(state): State<ServerNodeState>,
    headers: HeaderMap,
    Json(body): Json<serde_json::Value>,
) -> Result<(StatusCode, Json<PushNoticeEnvelope>), (StatusCode, Json<serde_json::Value>)> {
    state.require_http_auth(&headers)?;
    let enabled = state
        .push_enabled
        .read()
        .await
        .get(&space_id)
        .copied()
        .unwrap_or(false);
    if !enabled {
        return Err((
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({"error": "push relay disabled"})),
        ));
    }
    let object = body.as_object().ok_or_else(|| {
        (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "ciphertext only"})),
        )
    })?;
    if object
        .keys()
        .any(|key| key != "ciphertext_base64" && key != "notice_id")
    {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "ciphertext only"})),
        ));
    }
    let ciphertext_base64 = object
        .get("ciphertext_base64")
        .and_then(|value| value.as_str())
        .ok_or_else(|| {
            (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({"error": "ciphertext only"})),
            )
        })?;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(ciphertext_base64)
        .map_err(|_| {
            (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({"error": "ciphertext only"})),
            )
        })?;
    if !is_well_formed_envelope_bytes(&bytes) {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "ciphertext only"})),
        ));
    }
    let notice = PushNoticeEnvelope {
        notice_id: object
            .get("notice_id")
            .and_then(|value| value.as_str())
            .map(str::to_string)
            .unwrap_or_else(|| format!("notice-{}", Uuid::new_v4())),
        space_id: space_id.clone(),
        ciphertext_base64: ciphertext_base64.to_string(),
    };
    state
        .push_notices
        .write()
        .await
        .entry(space_id)
        .or_default()
        .push(notice.clone());
    Ok((StatusCode::CREATED, Json(notice)))
}

async fn list_push_notices(
    Path(space_id): Path<String>,
    State(state): State<ServerNodeState>,
    headers: HeaderMap,
) -> Result<Json<Vec<PushNoticeEnvelope>>, (StatusCode, Json<serde_json::Value>)> {
    state.require_http_auth(&headers)?;
    let guard = state.push_notices.read().await;
    Ok(Json(guard.get(&space_id).cloned().unwrap_or_default()))
}

/// Dewey: `ENG.SRV.020.202.SVR` — wake ping is an empty signal (object id only).
async fn post_reminder_wake_ping(
    Path(space_id): Path<String>,
    State(state): State<ServerNodeState>,
    headers: HeaderMap,
    Json(body): Json<serde_json::Value>,
) -> Result<(StatusCode, Json<ReminderWakePing>), (StatusCode, Json<serde_json::Value>)> {
    state.require_http_auth(&headers)?;
    let object = body.as_object().ok_or_else(|| {
        (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "wake ping must be empty of reminder body"})),
        )
    })?;
    // Reject any reminder body / rule / ciphertext — the server never reads them.
    const FORBIDDEN: &[&str] = &[
        "body",
        "reminder",
        "reminder_body",
        "message",
        "ciphertext_base64",
        "recurrence_rule",
        "rule",
        "snooze",
    ];
    if object.keys().any(|key| FORBIDDEN.contains(&key.as_str())) {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "wake ping must be empty of reminder body"})),
        ));
    }
    let object_id = object
        .get("object_id")
        .and_then(|value| value.as_str())
        .ok_or_else(|| {
            (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({"error": "object_id required"})),
            )
        })?;
    let ping = ReminderWakePing {
        ping_id: object
            .get("ping_id")
            .and_then(|value| value.as_str())
            .map(str::to_string)
            .unwrap_or_else(|| format!("wake-{}", Uuid::new_v4())),
        space_id: space_id.clone(),
        object_id: object_id.to_string(),
    };
    state
        .reminder_wake_pings
        .write()
        .await
        .entry(space_id)
        .or_default()
        .push(ping.clone());
    Ok((StatusCode::CREATED, Json(ping)))
}

async fn list_reminder_wake_pings(
    Path(space_id): Path<String>,
    State(state): State<ServerNodeState>,
    headers: HeaderMap,
) -> Result<Json<Vec<ReminderWakePing>>, (StatusCode, Json<serde_json::Value>)> {
    state.require_http_auth(&headers)?;
    let guard = state.reminder_wake_pings.read().await;
    Ok(Json(guard.get(&space_id).cloned().unwrap_or_default()))
}

/// Device-side helper: decrypt locally and decide whether to notify.
pub fn device_decides_reminder_notify(reminder_body: &str, due: bool) -> bool {
    due && !reminder_body.is_empty()
}

async fn list_relay_envelopes(
    Path(space_id): Path<String>,
    State(state): State<ServerNodeState>,
    headers: HeaderMap,
) -> Result<Json<Vec<BlindRelayEnvelope>>, (StatusCode, Json<serde_json::Value>)> {
    state.require_http_auth(&headers)?;
    let guard = state.blind_relay_queues.read().await;
    let items = guard.get(&space_id).cloned().unwrap_or_default();
    Ok(Json(items))
}

async fn put_cas_blob(
    State(state): State<ServerNodeState>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<(StatusCode, Json<CasUploadResponse>), (StatusCode, String)> {
    state.require_http_auth(&headers).map_err(|(code, body)| {
        (
            code,
            body.0
                .get("error")
                .and_then(|v| v.as_str())
                .unwrap_or("unauthorized")
                .to_string(),
        )
    })?;
    let (cid, deduplicated) = state
        .cas_store
        .put_bytes(&body)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok((
        StatusCode::CREATED,
        Json(CasUploadResponse {
            cid: cid.to_string(),
            deduplicated,
            byte_len: body.len(),
        }),
    ))
}

async fn get_cas_blob(
    Path(cid_hex): Path<String>,
    State(state): State<ServerNodeState>,
    headers: HeaderMap,
) -> Result<Bytes, StatusCode> {
    state
        .require_http_auth(&headers)
        .map_err(|(code, _)| code)?;
    let cid = Blake3Hash::from_hex(cid_hex);
    match state.cas_store.get_bytes(&cid).await {
        Ok(Some(bytes)) => Ok(Bytes::from(bytes)),
        Ok(None) => Err(StatusCode::NOT_FOUND),
        Err(_) => Err(StatusCode::UNPROCESSABLE_ENTITY),
    }
}

async fn post_public_intake(
    Path(space_id): Path<String>,
    State(state): State<ServerNodeState>,
    headers: HeaderMap,
    Json(submission): Json<PublicIntakeSubmission>,
) -> Result<(StatusCode, Json<PublicIntakeResponse>), (StatusCode, Json<serde_json::Value>)> {
    state.require_http_auth(&headers)?;
    let mut doc = ObjectDoc::new(
        format!("intake-{}", Uuid::new_v4()),
        space_id,
        ObjectType::Task,
        Visibility::SharedSpace,
    );
    doc.public_properties
        .insert("title".to_string(), PropertyValue::Text(submission.title));
    doc.public_properties.insert(
        "status".to_string(),
        PropertyValue::Select("Backlog".to_string()),
    );
    doc.public_properties.insert(
        "submitter_email".to_string(),
        PropertyValue::Text(submission.submitter_email),
    );
    doc.public_properties.insert(
        "message".to_string(),
        PropertyValue::Text(submission.message),
    );

    state.intake_objects.write().await.push(doc.clone());

    Ok((
        StatusCode::CREATED,
        Json(PublicIntakeResponse {
            accepted: true,
            created_object: doc,
        }),
    ))
}

async fn verify_ntag424_handler(
    State(state): State<ServerNodeState>,
    headers: HeaderMap,
    Json(req): Json<NtagGateRequest>,
) -> Result<(StatusCode, Json<NtagGateResponse>), (StatusCode, Json<serde_json::Value>)> {
    state.require_http_auth(&headers)?;
    match req.attestation.verify(req.required_role.as_deref()) {
        Ok(()) => {
            let now = chrono::Utc::now().timestamp_millis();
            let mut show_log = ObjectDoc::new(
                format!("showlog-{}", Uuid::new_v4()),
                "space-community",
                ObjectType::ShowLog,
                Visibility::SharedSpace,
            );
            show_log
                .public_properties
                .insert("venue".to_string(), PropertyValue::Text(req.venue));
            show_log
                .public_properties
                .insert("attended_at".to_string(), PropertyValue::DateTime(now));
            show_log.public_properties.insert(
                "user_id".to_string(),
                PropertyValue::Object(req.attestation.user_id.clone()),
            );
            if let Some(code) = req.easter_egg_code {
                show_log
                    .public_properties
                    .insert("easter_egg_code".to_string(), PropertyValue::Text(code));
            }

            state.show_logs.write().await.push(show_log.clone());

            Ok((
                StatusCode::OK,
                Json(NtagGateResponse {
                    admitted: true,
                    role: req.attestation.role,
                    show_log: Some(show_log),
                    reason: None,
                }),
            ))
        }
        Err(err) => Ok((
            StatusCode::FORBIDDEN,
            Json(NtagGateResponse {
                admitted: false,
                role: req.attestation.role,
                show_log: None,
                reason: Some(err.to_string()),
            }),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::Request;
    use base64::Engine;
    use ed25519_dalek::SigningKey;
    use http_body_util::BodyExt;
    use rand::rngs::OsRng;
    use tempfile::tempdir;
    use tower::ServiceExt;

    /// Dewey: `ENG.SRV.010.201.SVR` — Axum relay, CAS, intake, NTAG424 verify.
    #[tokio::test]
    async fn eng_srv_010_201_health_relay_cas_intake_and_ntag424() {
        let dir = tempdir().unwrap();
        let cas_store = BlobStore::new(dir.path()).await.unwrap();
        let state = ServerNodeState::new(cas_store);
        let app = build_router(state);

        // 1. Health check
        let health_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/health")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(health_resp.status(), StatusCode::OK);

        // 2. Multi-tenant Blind Sync Relay POST + GET
        let env = BlindRelayEnvelope {
            envelope_id: "env-001".to_string(),
            space_id: "space-community".to_string(),
            sender_node_pubkey: "peer-pubkey-1".to_string(),
            ciphertext_base64: "YW55dHlwZS1jcmR0LWVuY3J5cHRlZA==".to_string(),
            ucan_token_cid: "bafy-ucan-1".to_string(),
            timestamp_ms: 1_760_000_000_000,
        };
        let post_env_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/relay/space-community/envelopes")
                    .header("content-type", "application/json")
                    .body(axum::body::Body::from(serde_json::to_vec(&env).unwrap()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(post_env_resp.status(), StatusCode::CREATED);

        let list_env_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/v1/relay/space-community/envelopes")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(list_env_resp.status(), StatusCode::OK);
        let list_bytes = list_env_resp
            .into_body()
            .collect()
            .await
            .unwrap()
            .to_bytes();
        let envelopes: Vec<BlindRelayEnvelope> = serde_json::from_slice(&list_bytes).unwrap();
        assert_eq!(envelopes.len(), 1);
        assert_eq!(envelopes[0].envelope_id, "env-001");

        // 3. CAS Media Cache PUT + GET
        let media_payload = b"Community Event Flyer Binary Blob";
        let put_cas_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("PUT")
                    .uri("/api/v1/cas/blobs")
                    .body(axum::body::Body::from(&media_payload[..]))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(put_cas_resp.status(), StatusCode::CREATED);
        let put_cas_bytes = put_cas_resp.into_body().collect().await.unwrap().to_bytes();
        let uploaded: CasUploadResponse = serde_json::from_slice(&put_cas_bytes).unwrap();

        let get_cas_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri(format!("/api/v1/cas/blobs/{}", uploaded.cid))
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(get_cas_resp.status(), StatusCode::OK);
        let fetched_blob = get_cas_resp.into_body().collect().await.unwrap().to_bytes();
        assert_eq!(&fetched_blob[..], media_payload);

        // 4. Public Intake Form Endpoint
        let intake = PublicIntakeSubmission {
            title: "Book Community Sound System".to_string(),
            submitter_email: "promoter@denver.org".to_string(),
            message: "Looking for 4-point rig for November warehouse show.".to_string(),
        };
        let intake_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/intake/space-community")
                    .header("content-type", "application/json")
                    .body(axum::body::Body::from(serde_json::to_vec(&intake).unwrap()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(intake_resp.status(), StatusCode::CREATED);

        // 5. NTAG424 Authority Node Verification (Valid Crew tap vs Insufficient Role tap)
        let mut csprng = OsRng;
        let authority_key = SigningKey::generate(&mut csprng);
        let valid_attestation = Ntag424TapAttestation::sign_tag(
            &authority_key,
            "user-community-01",
            "dj_central",
            "04a1b2c3d4e5f6",
            "Crew",
        )
        .unwrap();

        let gate_req = NtagGateRequest {
            attestation: valid_attestation.clone(),
            required_role: Some("Crew".to_string()),
            venue: "Central Vault Stage A".to_string(),
            easter_egg_code: Some("COMMUNITY-GENESIS-EGG".to_string()),
        };

        let gate_ok_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/community/verify-ntag424")
                    .header("content-type", "application/json")
                    .body(axum::body::Body::from(
                        serde_json::to_vec(&gate_req).unwrap(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(gate_ok_resp.status(), StatusCode::OK);

        // Require "Authority" role when tag only has "Crew" -> 403 FORBIDDEN
        let gate_denied_req = NtagGateRequest {
            attestation: valid_attestation,
            required_role: Some("Authority".to_string()),
            venue: "Central Root Vault".to_string(),
            easter_egg_code: None,
        };
        let gate_denied_resp = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/community/verify-ntag424")
                    .header("content-type", "application/json")
                    .body(axum::body::Body::from(
                        serde_json::to_vec(&gate_denied_req).unwrap(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(gate_denied_resp.status(), StatusCode::FORBIDDEN);
    }

    /// Dewey: `ENG.SRV.020.201.SVR` — optional push relay stores ciphertext only.
    #[tokio::test]
    async fn eng_srv_020_201_optional_push_relay_ciphertext_only() {
        let dir = tempdir().unwrap();
        let cas_store = BlobStore::new(dir.path()).await.unwrap();
        let state = ServerNodeState::new(cas_store);
        let app = build_router(state);
        let cipher_bytes = [0xC3_u8, 0x28, 0xFF, 0x01, 0xFE];
        let ciphertext_base64 = base64::engine::general_purpose::STANDARD.encode(cipher_bytes);

        let disabled = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/push/space-chat/notices")
                    .header("content-type", "application/json")
                    .body(axum::body::Body::from(
                        serde_json::json!({ "ciphertext_base64": ciphertext_base64 }).to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(disabled.status(), StatusCode::NOT_FOUND);

        let enable = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/push/space-chat")
                    .header("content-type", "application/json")
                    .body(axum::body::Body::from(
                        serde_json::json!({ "enabled": true }).to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(enable.status(), StatusCode::OK);

        let plaintext = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/push/space-chat/notices")
                    .header("content-type", "application/json")
                    .body(axum::body::Body::from(
                        serde_json::json!({
                            "ciphertext_base64": ciphertext_base64,
                            "message": "hello from the conversation"
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(plaintext.status(), StatusCode::BAD_REQUEST);

        let utf8_payload =
            base64::engine::general_purpose::STANDARD.encode(b"hello from the conversation");
        let utf8_notice = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/push/space-chat/notices")
                    .header("content-type", "application/json")
                    .body(axum::body::Body::from(
                        serde_json::json!({ "ciphertext_base64": utf8_payload }).to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(utf8_notice.status(), StatusCode::BAD_REQUEST);

        let stored = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/push/space-chat/notices")
                    .header("content-type", "application/json")
                    .body(axum::body::Body::from(
                        serde_json::json!({
                            "notice_id": "notice-1",
                            "ciphertext_base64": ciphertext_base64
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(stored.status(), StatusCode::CREATED);

        let listed = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/v1/push/space-chat/notices")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(listed.status(), StatusCode::OK);
        let listed_bytes = listed.into_body().collect().await.unwrap().to_bytes();
        let raw = String::from_utf8(listed_bytes.to_vec()).unwrap();
        assert!(!raw.contains("hello from the conversation"));
        let notices: Vec<PushNoticeEnvelope> = serde_json::from_str(&raw).unwrap();
        assert_eq!(notices.len(), 1);
        assert_eq!(notices[0].ciphertext_base64, ciphertext_base64);
        assert_eq!(notices[0].notice_id, "notice-1");

        let disable = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/push/space-chat")
                    .header("content-type", "application/json")
                    .body(axum::body::Body::from(
                        serde_json::json!({ "enabled": false }).to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(disable.status(), StatusCode::OK);
        let after_disable = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/push/space-chat/notices")
                    .header("content-type", "application/json")
                    .body(axum::body::Body::from(
                        serde_json::json!({ "ciphertext_base64": ciphertext_base64 }).to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(after_disable.status(), StatusCode::NOT_FOUND);
    }

    /// Dewey: `ENG.SRV.020.202.SVR` — reminder wake ping is an empty signal.
    #[tokio::test]
    async fn eng_srv_020_202_reminder_wake_ping_is_empty_signal() {
        let dir = tempdir().unwrap();
        let cas_store = BlobStore::new(dir.path()).await.unwrap();
        let state = ServerNodeState::new(cas_store);
        let app = build_router(state);

        let rejected = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/reminders/space-home/wake")
                    .header("content-type", "application/json")
                    .body(axum::body::Body::from(
                        serde_json::json!({
                            "object_id": "obj-1",
                            "body": "secret reminder text"
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(rejected.status(), StatusCode::BAD_REQUEST);

        let rejected_rule = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/reminders/space-home/wake")
                    .header("content-type", "application/json")
                    .body(axum::body::Body::from(
                        serde_json::json!({
                            "object_id": "obj-1",
                            "recurrence_rule": "FREQ=DAILY"
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(rejected_rule.status(), StatusCode::BAD_REQUEST);

        let ok = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/reminders/space-home/wake")
                    .header("content-type", "application/json")
                    .body(axum::body::Body::from(
                        serde_json::json!({
                            "ping_id": "wake-1",
                            "object_id": "obj-reminder-1"
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(ok.status(), StatusCode::CREATED);
        let ok_bytes = ok.into_body().collect().await.unwrap().to_bytes();
        let raw = String::from_utf8(ok_bytes.to_vec()).unwrap();
        assert!(!raw.contains("secret"));
        assert!(!raw.contains("FREQ"));
        let ping: ReminderWakePing = serde_json::from_str(&raw).unwrap();
        assert_eq!(ping.object_id, "obj-reminder-1");
        assert_eq!(ping.space_id, "space-home");
        // Wake ping carries no reminder body field — only ids.
        let ping_value = serde_json::to_value(&ping).unwrap();
        assert!(ping_value.get("body").is_none());
        assert!(ping_value.get("reminder").is_none());

        let listed = app
            .oneshot(
                Request::builder()
                    .uri("/api/v1/reminders/space-home/wake")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(listed.status(), StatusCode::OK);
        let listed_bytes = listed.into_body().collect().await.unwrap().to_bytes();
        let listed_raw = String::from_utf8(listed_bytes.to_vec()).unwrap();
        assert!(!listed_raw.contains("secret reminder"));
        assert!(device_decides_reminder_notify("Bring statements", true));
        assert!(!device_decides_reminder_notify("Bring statements", false));
        assert!(!device_decides_reminder_notify("", true));
    }

    /// Dewey: `ENG.SRV.040.206.SVR` — phone agent ask HTTP relay.
    #[tokio::test]
    async fn eng_srv_040_206_post_v1_agent_ask() {
        let dir = tempdir().unwrap();
        let cas_store = BlobStore::new(dir.path()).await.unwrap();
        let state = ServerNodeState::new(cas_store);
        state
            .agent_ask
            .set_test_handler(|agent, question| async move { Ok(format!("{agent}|{question}")) })
            .await;
        let app = build_router(state);
        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/v1/agent/ask")
                    .header("content-type", "application/json")
                    .header("x-central-account", "aa".repeat(32))
                    .body(axum::body::Body::from(
                        serde_json::to_vec(&AgentAskHttpRequest {
                            agent: "Central agent".into(),
                            question: "Hello".into(),
                        })
                        .unwrap(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let body: AgentAskHttpResponse = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body.answer, "Central agent|Hello");
    }
}
