use axum::{
    body::Bytes,
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        Path, State,
    },
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post, put},
    Json, Router,
};
use db_core::types::{Blake3Hash, ObjectDoc, ObjectType, PropertyValue, SpaceId, Visibility};
use hw_solana_nfc::Ntag424TapAttestation;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use storage_cas::BlobStore;
use tokio::sync::RwLock;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthResponse {
    pub status: String,
    pub service: String,
    pub version: String,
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
pub struct SubTerraNtagGateRequest {
    pub attestation: Ntag424TapAttestation,
    pub required_role: Option<String>,
    pub venue: String,
    pub easter_egg_code: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubTerraNtagGateResponse {
    pub admitted: bool,
    pub role: String,
    pub show_log: Option<ObjectDoc>,
    pub reason: Option<String>,
}

#[derive(Clone)]
pub struct ServerNodeState {
    pub cas_store: BlobStore,
    pub blind_relay_queues: Arc<RwLock<HashMap<SpaceId, Vec<BlindRelayEnvelope>>>>,
    pub intake_objects: Arc<RwLock<Vec<ObjectDoc>>>,
    pub show_logs: Arc<RwLock<Vec<ObjectDoc>>>,
}

impl ServerNodeState {
    pub fn new(cas_store: BlobStore) -> Self {
        Self {
            cas_store,
            blind_relay_queues: Arc::new(RwLock::new(HashMap::new())),
            intake_objects: Arc::new(RwLock::new(Vec::new())),
            show_logs: Arc::new(RwLock::new(Vec::new())),
        }
    }
}

pub fn build_router(state: ServerNodeState) -> Router {
    Router::new()
        .route("/health", get(health_handler))
        .route("/ws/sync", get(ws_sync_handler))
        .route(
            "/api/v1/relay/:space_id/envelopes",
            post(post_relay_envelope).get(list_relay_envelopes),
        )
        .route("/api/v1/cas/blobs", put(put_cas_blob))
        .route("/api/v1/cas/blobs/:cid", get(get_cas_blob))
        .route("/api/v1/intake/:space_id", post(post_public_intake))
        .route(
            "/api/v1/subterra/verify-ntag424",
            post(verify_subterra_ntag424_handler),
        )
        .with_state(state)
}

async fn health_handler() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok".to_string(),
        service: "central-server-node".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    })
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
    Json(mut envelope): Json<BlindRelayEnvelope>,
) -> (StatusCode, Json<BlindRelayEnvelope>) {
    envelope.space_id = space_id.clone();
    let mut guard = state.blind_relay_queues.write().await;
    guard
        .entry(space_id)
        .or_default()
        .push(envelope.clone());
    (StatusCode::CREATED, Json(envelope))
}

async fn list_relay_envelopes(
    Path(space_id): Path<String>,
    State(state): State<ServerNodeState>,
) -> Json<Vec<BlindRelayEnvelope>> {
    let guard = state.blind_relay_queues.read().await;
    let items = guard.get(&space_id).cloned().unwrap_or_default();
    Json(items)
}

async fn put_cas_blob(
    State(state): State<ServerNodeState>,
    body: Bytes,
) -> Result<(StatusCode, Json<CasUploadResponse>), (StatusCode, String)> {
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
) -> Result<Bytes, StatusCode> {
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
    Json(submission): Json<PublicIntakeSubmission>,
) -> (StatusCode, Json<PublicIntakeResponse>) {
    let mut doc = ObjectDoc::new(
        format!("intake-{}", Uuid::new_v4()),
        space_id,
        ObjectType::Task,
        Visibility::SharedSpace,
    );
    doc.public_properties.insert(
        "title".to_string(),
        PropertyValue::Text(submission.title),
    );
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

    (
        StatusCode::CREATED,
        Json(PublicIntakeResponse {
            accepted: true,
            created_object: doc,
        }),
    )
}

async fn verify_subterra_ntag424_handler(
    State(state): State<ServerNodeState>,
    Json(req): Json<SubTerraNtagGateRequest>,
) -> (StatusCode, Json<SubTerraNtagGateResponse>) {
    match req.attestation.verify(req.required_role.as_deref()) {
        Ok(()) => {
            let now = chrono::Utc::now().timestamp_millis();
            let mut show_log = ObjectDoc::new(
                format!("showlog-{}", Uuid::new_v4()),
                "space-subterra-metro",
                ObjectType::ShowLog,
                Visibility::SharedSpace,
            );
            show_log.public_properties.insert(
                "venue".to_string(),
                PropertyValue::Text(req.venue),
            );
            show_log.public_properties.insert(
                "attended_at".to_string(),
                PropertyValue::DateTime(now),
            );
            show_log.public_properties.insert(
                "user_id".to_string(),
                PropertyValue::Relation(req.attestation.user_id.clone()),
            );
            if let Some(code) = req.easter_egg_code {
                show_log.public_properties.insert(
                    "easter_egg_code".to_string(),
                    PropertyValue::Text(code),
                );
            }

            state.show_logs.write().await.push(show_log.clone());

            (
                StatusCode::OK,
                Json(SubTerraNtagGateResponse {
                    admitted: true,
                    role: req.attestation.role,
                    show_log: Some(show_log),
                    reason: None,
                }),
            )
        }
        Err(err) => (
            StatusCode::FORBIDDEN,
            Json(SubTerraNtagGateResponse {
                admitted: false,
                role: req.attestation.role,
                show_log: None,
                reason: Some(err.to_string()),
            }),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::Request;
    use ed25519_dalek::SigningKey;
    use http_body_util::BodyExt;
    use rand::rngs::OsRng;
    use tempfile::tempdir;
    use tower::ServiceExt;

    #[tokio::test]
    async fn test_server_node_health_relay_cas_intake_and_subterra_ntag424_authority() {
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
            space_id: "space-subterra-metro".to_string(),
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
                    .uri("/api/v1/relay/space-subterra-metro/envelopes")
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
                    .uri("/api/v1/relay/space-subterra-metro/envelopes")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(list_env_resp.status(), StatusCode::OK);
        let list_bytes = list_env_resp.into_body().collect().await.unwrap().to_bytes();
        let envelopes: Vec<BlindRelayEnvelope> = serde_json::from_slice(&list_bytes).unwrap();
        assert_eq!(envelopes.len(), 1);
        assert_eq!(envelopes[0].envelope_id, "env-001");

        // 3. CAS Media Cache PUT + GET
        let media_payload = b"SubTerra Metro Flyer Binary Blob";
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
            title: "Book SubTerra Sound System".to_string(),
            submitter_email: "promoter@denver.org".to_string(),
            message: "Looking for 4-point rig for November warehouse show.".to_string(),
        };
        let intake_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/intake/space-subterra-metro")
                    .header("content-type", "application/json")
                    .body(axum::body::Body::from(serde_json::to_vec(&intake).unwrap()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(intake_resp.status(), StatusCode::CREATED);

        // 5. SubTerra Metro NTAG424 Authority Node Verification (Valid Crew tap vs Insufficient Role tap)
        let mut csprng = OsRng;
        let authority_key = SigningKey::generate(&mut csprng);
        let valid_attestation = Ntag424TapAttestation::sign_tag(
            &authority_key,
            "user-subterra-01",
            "dj_subterra",
            "04a1b2c3d4e5f6",
            "Crew",
        )
        .unwrap();

        let gate_req = SubTerraNtagGateRequest {
            attestation: valid_attestation.clone(),
            required_role: Some("Crew".to_string()),
            venue: "SubTerra Vault Stage A".to_string(),
            easter_egg_code: Some("METRO-GENESIS-EGG".to_string()),
        };

        let gate_ok_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/subterra/verify-ntag424")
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
        let gate_denied_req = SubTerraNtagGateRequest {
            attestation: valid_attestation,
            required_role: Some("Authority".to_string()),
            venue: "SubTerra Root Vault".to_string(),
            easter_egg_code: None,
        };
        let gate_denied_resp = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/subterra/verify-ntag424")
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
}
