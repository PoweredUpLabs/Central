//! Live connection and integration telemetry for `/v1/voice/status`.

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::{Arc, RwLock};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};

use crate::voice::server::protocol::SessionSettings;

#[derive(Debug, Clone)]
pub struct SessionUpdateSummary {
    pub voice: String,
    pub instructions_snippet: String,
    pub tools_count: usize,
}

impl SessionUpdateSummary {
    pub fn from_settings(settings: &SessionSettings) -> Self {
        let voice = settings
            .voice
            .clone()
            .unwrap_or_else(|| "unknown".to_string());
        let instructions_snippet = snippet(&settings.instructions, 80);
        Self {
            voice,
            instructions_snippet,
            tools_count: settings.tools.len(),
        }
    }
}

fn snippet(text: &str, max_chars: usize) -> String {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        "unknown".into()
    } else {
        trimmed.chars().take(max_chars).collect()
    }
}

#[derive(Debug, Clone)]
struct ClientRecord {
    session_id: String,
    peer_addr: String,
    connected_at_unix: u64,
    mode: &'static str,
    last_session_update: Option<SessionUpdateSummary>,
}

/// Thread-safe registry updated from Realtime WebSocket handlers.
#[derive(Clone, Default)]
pub struct RuntimeTelemetry {
    inner: Arc<RwLock<TelemetryInner>>,
}

#[derive(Default)]
struct TelemetryInner {
    clients: HashMap<String, ClientRecord>,
    last_error: Option<String>,
}

impl RuntimeTelemetry {
    pub fn register(
        &self,
        session_id: impl Into<String>,
        peer: Option<SocketAddr>,
        mode: &'static str,
    ) {
        let session_id = session_id.into();
        let peer_addr = peer
            .map(|a| a.to_string())
            .unwrap_or_else(|| "unknown".to_string());
        let record = ClientRecord {
            session_id: session_id.clone(),
            peer_addr,
            connected_at_unix: unix_now(),
            mode,
            last_session_update: None,
        };
        if let Ok(mut inner) = self.inner.write() {
            inner.clients.insert(session_id, record);
        }
    }

    pub fn record_session_update(&self, session_id: &str, settings: &SessionSettings) {
        if let Ok(mut inner) = self.inner.write() {
            if let Some(record) = inner.clients.get_mut(session_id) {
                record.last_session_update = Some(SessionUpdateSummary::from_settings(settings));
            }
        }
    }

    pub fn unregister(&self, session_id: &str) {
        if let Ok(mut inner) = self.inner.write() {
            inner.clients.remove(session_id);
        }
    }

    pub fn record_error(&self, message: impl Into<String>) {
        if let Ok(mut inner) = self.inner.write() {
            inner.last_error = Some(message.into());
        }
    }

    pub fn clients_json(&self) -> Vec<Value> {
        let Ok(inner) = self.inner.read() else {
            return Vec::new();
        };
        inner
            .clients
            .values()
            .map(|c| {
                let update = c.last_session_update.as_ref().map(|u| {
                    json!({
                        "voice": u.voice,
                        "instructions_snippet": u.instructions_snippet,
                        "tools_count": u.tools_count,
                    })
                });
                json!({
                    "session_id": c.session_id,
                    "peer_addr": c.peer_addr,
                    "connected_at_unix": c.connected_at_unix,
                    "mode": c.mode,
                    "last_session_update": update.unwrap_or(json!("unknown")),
                })
            })
            .collect()
    }

    pub fn last_error(&self) -> String {
        self.inner
            .read()
            .ok()
            .and_then(|inner| inner.last_error.clone())
            .unwrap_or_else(|| "unknown".to_string())
    }

    pub fn active_count(&self) -> usize {
        self.inner
            .read()
            .map(|inner| inner.clients.len())
            .unwrap_or(0)
    }
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}
