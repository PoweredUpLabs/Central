//! Sprint 54 — search palette and sync pill intents over the vault query API.

use db_core::{
    search::SearchHit, QueryCapability, SearchOpts, SyncPhase, VaultError, VaultManager,
};
use serde::{Deserialize, Serialize};

/// Live sync tone shown in the top-bar pill (`SHL.TOP.140.301`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SyncPillStatus {
    Offline,
    Syncing,
    Synced,
    Error,
}

impl SyncPillStatus {
    pub fn as_tone(self) -> &'static str {
        match self {
            Self::Offline => "offline",
            Self::Syncing => "syncing",
            Self::Synced => "synced",
            Self::Error => "error",
        }
    }

    pub fn as_label(self) -> &'static str {
        match self {
            Self::Offline => "Offline",
            Self::Syncing => "Syncing",
            Self::Synced => "Synced",
            Self::Error => "Error",
        }
    }

    pub fn from_phase(phase: SyncPhase) -> Self {
        match phase {
            SyncPhase::Offline | SyncPhase::Unknown => Self::Offline,
            SyncPhase::Syncing => Self::Syncing,
            SyncPhase::Synced => Self::Synced,
            SyncPhase::Error => Self::Error,
        }
    }
}

/// One row in the Ctrl+K palette.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PaletteHit {
    pub object_id: String,
    pub title: String,
    pub snippet: String,
    pub block_id: Option<String>,
    pub space_id: String,
    pub score: f32,
    pub is_title_hit: bool,
}

impl From<&SearchHit> for PaletteHit {
    fn from(hit: &SearchHit) -> Self {
        Self {
            object_id: hit.object_id.clone(),
            title: hit.title.clone(),
            snippet: hit.snippet.clone(),
            block_id: hit.block_id.clone(),
            space_id: hit.space_id.clone(),
            score: hit.score,
            is_title_hit: hit.block_id.is_none() && hit.snippet == hit.title,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SearchPaletteState {
    pub open: bool,
    pub query: String,
    pub filter_type: String,
    pub filter_space: String,
    pub hits: Vec<PaletteHit>,
    pub selected: usize,
    pub open_object_id: String,
    pub open_block_id: String,
    pub open_beside: bool,
    pub save_collection_id: String,
    pub sync_status: SyncPillStatus,
    pub sync_space_id: String,
    pub network_settings_open: bool,
}

impl Default for SearchPaletteState {
    fn default() -> Self {
        Self {
            open: false,
            query: String::new(),
            filter_type: String::new(),
            filter_space: String::new(),
            hits: Vec::new(),
            selected: 0,
            open_object_id: String::new(),
            open_block_id: String::new(),
            open_beside: false,
            save_collection_id: String::new(),
            sync_status: SyncPillStatus::Offline,
            sync_space_id: String::new(),
            network_settings_open: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SearchIntent {
    OpenPalette,
    ClosePalette,
    SetQuery(String),
    SetTypeFilter(String),
    SetSpaceFilter(String),
    MoveSelection(i32),
    OpenSelected {
        beside: bool,
    },
    OpenHit {
        object_id: String,
        beside: bool,
    },
    SaveSearchAsCollection {
        title: String,
        collection_id: Option<String>,
    },
    /// Test / host hook: drive the sync pill from a fake status.
    SetSyncStatus(SyncPillStatus),
    RefreshSyncFromVault,
    OpenNetworkSettings,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SearchError {
    Vault(String),
}

impl From<VaultError> for SearchError {
    fn from(value: VaultError) -> Self {
        Self::Vault(value.to_string())
    }
}

/// Apply a palette / sync-pill intent. Vault reads go through `VaultManager::search` only.
pub fn apply_search_intent(
    vault: &VaultManager,
    state: &mut SearchPaletteState,
    intent: SearchIntent,
    capability: &QueryCapability,
) -> Result<(), SearchError> {
    match intent {
        SearchIntent::OpenPalette => {
            state.open = true;
            refresh_hits(vault, state, capability)?;
        }
        SearchIntent::ClosePalette => {
            state.open = false;
        }
        SearchIntent::SetQuery(query) => {
            state.query = query;
            state.selected = 0;
            refresh_hits(vault, state, capability)?;
        }
        SearchIntent::SetTypeFilter(type_key) => {
            state.filter_type = type_key;
            state.selected = 0;
            refresh_hits(vault, state, capability)?;
        }
        SearchIntent::SetSpaceFilter(space_id) => {
            state.filter_space = space_id;
            state.selected = 0;
            refresh_hits(vault, state, capability)?;
        }
        SearchIntent::MoveSelection(delta) => {
            if state.hits.is_empty() {
                state.selected = 0;
            } else {
                let len = state.hits.len() as i32;
                let next = state.selected as i32 + delta;
                state.selected = ((next % len) + len) as usize % state.hits.len();
            }
        }
        SearchIntent::OpenSelected { beside } => {
            if let Some(hit) = state.hits.get(state.selected) {
                state.open_object_id = hit.object_id.clone();
                state.open_block_id = hit.block_id.clone().unwrap_or_default();
                state.open_beside = beside;
                state.open = false;
            }
        }
        SearchIntent::OpenHit { object_id, beside } => {
            if let Some(hit) = state.hits.iter().find(|h| h.object_id == object_id) {
                state.open_object_id = hit.object_id.clone();
                state.open_block_id = hit.block_id.clone().unwrap_or_default();
                state.open_beside = beside;
                state.open = false;
            }
        }
        SearchIntent::SaveSearchAsCollection {
            title,
            collection_id,
        } => {
            let space = if state.filter_space.is_empty() {
                state
                    .hits
                    .first()
                    .map(|h| h.space_id.as_str())
                    .unwrap_or("space-personal-vault")
            } else {
                state.filter_space.as_str()
            };
            let saved = vault.save_search_as_collection(
                space,
                &state.query,
                collection_id.as_deref(),
                &title,
                Some(capability),
            )?;
            state.save_collection_id = saved.collection_id;
        }
        SearchIntent::SetSyncStatus(status) => {
            state.sync_status = status;
        }
        SearchIntent::RefreshSyncFromVault => {
            let space = if state.sync_space_id.is_empty() {
                "space-personal-vault"
            } else {
                state.sync_space_id.as_str()
            };
            let detail = vault.space_sync(space)?;
            state.sync_status = SyncPillStatus::from_phase(detail.phase);
        }
        SearchIntent::OpenNetworkSettings => {
            state.network_settings_open = true;
        }
    }
    Ok(())
}

fn refresh_hits(
    vault: &VaultManager,
    state: &mut SearchPaletteState,
    capability: &QueryCapability,
) -> Result<(), SearchError> {
    if state.query.trim().is_empty() {
        state.hits.clear();
        return Ok(());
    }
    let opts = SearchOpts {
        space_id: if state.filter_space.is_empty() {
            None
        } else {
            Some(state.filter_space.clone())
        },
        type_key: if state.filter_type.is_empty() {
            None
        } else {
            Some(state.filter_type.clone())
        },
        limit: Some(40),
    };
    let hits = vault.search(&state.query, opts, Some(capability))?;
    state.hits = hits.iter().map(PaletteHit::from).collect();
    if state.selected >= state.hits.len() {
        state.selected = 0;
    }
    Ok(())
}
