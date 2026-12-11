//! `POST /mcp` streamable HTTP transport (JSON responses only, no SSE).

use std::sync::{Arc, Mutex};

use axum::body::Bytes;
use axum::extract::State;
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use db_core::VaultManager;
use serde_json::Value;

use super::{parse_error, Disposition, McpServer};

/// Router serving `POST /mcp`, for `LocalApiServer::start_with_routes`.
pub fn router(vault: Arc<Mutex<VaultManager>>) -> Router {
    router_for(McpServer::new(vault))
}

/// Same, with a configured server (tests set a low rate limit).
pub fn router_for(server: McpServer) -> Router {
    Router::new().route("/mcp", post(handle)).with_state(server)
}

async fn handle(State(server): State<McpServer>, headers: HeaderMap, body: Bytes) -> Response {
    let bearer = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .map(str::to_string);
    let message: Value = match serde_json::from_slice(&body) {
        Ok(v) => v,
        Err(e) => {
            return (StatusCode::BAD_REQUEST, Json(parse_error(&e.to_string()))).into_response()
        }
    };
    let (reply, disposition) =
        tokio::task::spawn_blocking(move || server.handle(bearer.as_deref(), &message))
            .await
            .unwrap_or((None, Disposition::Ok));
    let status = match disposition {
        Disposition::Ok => StatusCode::OK,
        Disposition::Unauthorized => StatusCode::UNAUTHORIZED,
    };
    match reply {
        Some(body) => (status, Json(body)).into_response(),
        None if status == StatusCode::OK => StatusCode::ACCEPTED.into_response(),
        None => status.into_response(),
    }
}
