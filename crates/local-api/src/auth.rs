//! Pairing challenge and API-key authentication.

use std::sync::{Arc, Mutex};

use axum::http::StatusCode;
use db_core::{LocalApiKey, LocalApiKeyAccess, VaultManager};
use rand::Rng;
use serde::{Deserialize, Serialize};

/// Live 4-digit pairing challenge shown in settings.
#[derive(Debug, Clone)]
pub struct PairingChallenge {
    pub code: String,
}

impl PairingChallenge {
    pub fn fresh() -> Self {
        let n: u32 = rand::thread_rng().gen_range(0..10_000);
        Self {
            code: format!("{n:04}"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct AuthState {
    inner: Arc<Mutex<PairingChallenge>>,
}

impl AuthState {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(Mutex::new(PairingChallenge::fresh())),
        }
    }

    pub fn current_challenge(&self) -> String {
        self.inner
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .code
            .clone()
    }

    pub fn refresh(&self) -> String {
        let next = PairingChallenge::fresh();
        let code = next.code.clone();
        *self.inner.lock().unwrap_or_else(|p| p.into_inner()) = next;
        code
    }

    pub fn matches(&self, presented: &str) -> bool {
        let current = self.current_challenge();
        current == presented.trim()
    }
}

impl Default for AuthState {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct PairRequest {
    pub challenge: String,
    #[serde(default)]
    pub space_ids: Vec<String>,
    #[serde(default = "default_access")]
    pub access: String,
}

fn default_access() -> String {
    "read-write".into()
}

#[derive(Debug, Clone, Serialize)]
pub struct PairResponse {
    pub key_id: String,
    pub token: String,
    pub prefix: String,
    pub space_ids: Vec<String>,
    pub access: String,
}

pub fn pair(
    vault: &VaultManager,
    auth: &AuthState,
    req: &PairRequest,
) -> Result<PairResponse, (StatusCode, String)> {
    if !auth.matches(&req.challenge) {
        return Err((StatusCode::UNAUTHORIZED, "challenge mismatch".into()));
    }
    let mut space_ids = req.space_ids.clone();
    if space_ids.is_empty() {
        space_ids = vault
            .list_spaces()
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
            .into_iter()
            .map(|s| s.space_id)
            .collect();
    }
    if space_ids.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            "no spaces available for pairing".into(),
        ));
    }
    let access = LocalApiKeyAccess::parse(&req.access).unwrap_or(LocalApiKeyAccess::ReadWrite);
    let issued = vault
        .create_local_api_key(&space_ids, access)
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    // Rotate challenge after a successful pair so the code is single-use.
    auth.refresh();
    let stored = vault
        .get_local_api_key(&issued.key_id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or_else(|| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "key missing after create".into(),
            )
        })?;
    Ok(PairResponse {
        key_id: issued.key_id,
        token: issued.token,
        prefix: stored.display_prefix(),
        space_ids: issued.space_ids,
        access: access.as_str().to_string(),
    })
}

pub fn require_key(
    vault: &VaultManager,
    authorization: Option<&str>,
) -> Result<LocalApiKey, (StatusCode, String)> {
    let header = authorization.unwrap_or("");
    let raw = header
        .strip_prefix("Bearer ")
        .or_else(|| header.strip_prefix("bearer "))
        .unwrap_or(header)
        .trim();
    if raw.is_empty() {
        return Err((StatusCode::UNAUTHORIZED, "missing bearer token".into()));
    }
    vault
        .authenticate_local_api_key(raw)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or_else(|| (StatusCode::UNAUTHORIZED, "invalid api key".into()))
}
