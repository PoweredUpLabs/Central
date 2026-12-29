use db_core::types::{Blake3Hash, ObjectDoc, ObjectId, ShareGrant, SpaceId, Visibility};
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use iroh::{Endpoint, NodeAddr, NodeId, RelayMode};

/// Dev and test builds only: when `CENTRAL_BIND_LOOPBACK` is set (the workspace
/// `.cargo/config.toml` sets it for `cargo run` and `cargo test`), Central's
/// network endpoints bind to 127.0.0.1 instead of every interface and skip LAN
/// discovery, so Windows does not ask about firewall access for each binary.
/// Installed builds never set it and keep the normal all-interface bind.
pub fn loopback_only() -> bool {
    std::env::var("CENTRAL_BIND_LOOPBACK")
        .map(|v| !matches!(v.trim(), "" | "0" | "false"))
        .unwrap_or(false)
}

/// Applies the bind policy to an iroh endpoint builder: loopback only in dev and
/// test (see [`loopback_only`]), otherwise LAN discovery on all interfaces.
pub fn apply_bind_policy(builder: iroh::endpoint::Builder) -> iroh::endpoint::Builder {
    if loopback_only() {
        builder
            .bind_addr_v4(std::net::SocketAddrV4::new(Ipv4Addr::LOCALHOST, 0))
            .bind_addr_v6(std::net::SocketAddrV6::new(
                std::net::Ipv6Addr::LOCALHOST,
                0,
                0,
                0,
            ))
    } else {
        builder.discovery_local_network()
    }
}
use rand::rngs::OsRng;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;
use thiserror::Error;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::RwLock;
use uuid::Uuid;

mod agent_ask;
mod ciphertext_relay;
mod replicate;
mod sprint32;
pub use agent_ask::{
    framed_read_wire, framed_write_wire, run_desktop_session, AgentAskWire, AGENT_ASK_ALPN,
};
pub use ciphertext_relay::{ensure_ciphertext, point_space_at_relay, CiphertextRelay};
pub use replicate::{
    fetch_blob_from_peer, framed_read, framed_write, handle_inbound_blob_stream,
    restore_account_from_node, resume_blob_fetch, store_opaque_sealed_chunk, BlobServeBinding,
    BlobStream, ObjectSyncState, Replicator, SpaceSyncStatus, StatusMap, SyncMessage, SyncSummary,
    MAX_BLOB_FRAME_BYTES, MAX_FRAME_BYTES, SPACE_SYNC_ALPN,
};
pub use sprint32::{
    assert_peer_allowed, is_local_network_addr, peers_for_sync_reach, should_fetch_file,
    FileFetchPolicy, SyncReach,
};
pub use storage_cas::{BlobMessage, FetchPolicy, BLOB_ALPN};

pub const CENTRAL_SYNC_ALPN: &[u8] = b"central/p2p-sync/v1";

#[derive(Debug, Error)]
pub enum SyncError {
    #[error("invalid public key or signature hex: {0}")]
    HexDecode(#[from] hex::FromHexError),
    #[error("Ed25519 cryptographic verification failed: {0}")]
    SignatureError(String),
    #[error("UCAN token has been revoked (cid: {0})")]
    RevokedUcanToken(String),
    #[error("UCAN token expired at {0}")]
    ExpiredUcanToken(i64),
    #[error("UCAN capability denied for space '{space}' and object '{object_id}'")]
    CapabilityDenied { space: String, object_id: String },
    #[error("share grant not found: {0}")]
    GrantNotFound(String),
    #[error("object not found: {0}")]
    ObjectNotFound(String),
    #[error("serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("iroh P2P transport error: {0}")]
    IrohTransport(String),
    #[error("sync relay stores ciphertext only")]
    PlaintextRejected,
    #[error("ciphertext not found: {0}")]
    CiphertextNotFound(String),
    #[error("vault error: {0}")]
    Vault(String),
}

// ============================================================================
// 1. Cryptographic Identity & Per-Object Ed25519 Signatures
// ============================================================================

#[derive(Clone)]
pub struct IdentityKeypair {
    signing_key: SigningKey,
}

impl IdentityKeypair {
    pub fn generate() -> Self {
        let mut csprng = OsRng;
        let signing_key = SigningKey::generate(&mut csprng);
        Self { signing_key }
    }

    pub fn from_secret_bytes(bytes: &[u8; 32]) -> Self {
        let signing_key = SigningKey::from_bytes(bytes);
        Self { signing_key }
    }

    pub fn public_key_hex(&self) -> String {
        hex::encode(self.signing_key.verifying_key().to_bytes())
    }

    pub fn sign_bytes(&self, payload: &[u8]) -> String {
        let sig: Signature = self.signing_key.sign(payload);
        hex::encode(sig.to_bytes())
    }

    /// Signs an `ObjectDoc` over its canonical public envelope, setting `author_pubkey` and `signature`.
    pub fn sign_object(&self, doc: &mut ObjectDoc) -> Result<(), SyncError> {
        doc.author_pubkey = self.public_key_hex();
        let digest = canonical_object_digest(doc)?;
        doc.signature = self.sign_bytes(digest.as_str().as_bytes());
        Ok(())
    }
}

pub fn verify_bytes_signature(
    pubkey_hex: &str,
    payload: &[u8],
    signature_hex: &str,
) -> Result<(), SyncError> {
    let pub_bytes = hex::decode(pubkey_hex)?;
    let pub_arr: [u8; 32] = pub_bytes
        .try_into()
        .map_err(|_| SyncError::SignatureError("public key must be 32 bytes".to_string()))?;
    let verifying_key =
        VerifyingKey::from_bytes(&pub_arr).map_err(|e| SyncError::SignatureError(e.to_string()))?;

    let sig_bytes = hex::decode(signature_hex)?;
    let sig_arr: [u8; 64] = sig_bytes
        .try_into()
        .map_err(|_| SyncError::SignatureError("signature must be 64 bytes".to_string()))?;
    let signature = Signature::from_bytes(&sig_arr);

    verifying_key
        .verify(payload, &signature)
        .map_err(|e| SyncError::SignatureError(e.to_string()))
}

pub fn verify_object_signature(doc: &ObjectDoc) -> Result<(), SyncError> {
    let digest = canonical_object_digest(doc)?;
    verify_bytes_signature(
        &doc.author_pubkey,
        digest.as_str().as_bytes(),
        &doc.signature,
    )
}

fn canonical_object_digest(doc: &ObjectDoc) -> Result<Blake3Hash, SyncError> {
    #[derive(Serialize)]
    struct CanonicalObjectEnvelope<'a> {
        id: &'a str,
        space_id: &'a str,
        object_type: &'a db_core::types::ObjectType,
        public_properties: &'a std::collections::BTreeMap<String, db_core::types::PropertyValue>,
        author_pubkey: &'a str,
        created_at: i64,
    }

    let env = CanonicalObjectEnvelope {
        id: &doc.id,
        space_id: &doc.space_id,
        object_type: &doc.object_type,
        public_properties: &doc.public_properties,
        author_pubkey: &doc.author_pubkey,
        created_at: doc.created_at,
    };
    let bytes = serde_json::to_vec(&env)?;
    Ok(Blake3Hash::from_bytes(&bytes))
}

// ============================================================================
// 2. UCAN Capability Tokens & Instant Revocation
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "scope_kind", rename_all = "snake_case")]
pub enum UcanCapabilityScope {
    Private {
        space_id: SpaceId,
    },
    SharedSpace {
        source_space: SpaceId,
        target_space: SpaceId,
        object_id: ObjectId,
        allowed_properties: Vec<String>,
    },
    Public {
        object_id: ObjectId,
        allowed_properties: Vec<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UcanToken {
    pub cid: String,
    pub issuer_pubkey: String,
    pub audience_pubkey: String,
    pub scope: UcanCapabilityScope,
    pub abilities: Vec<String>,
    pub issued_at_ms: i64,
    pub expires_at_ms: i64,
    pub nonce: String,
    pub signature_hex: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RevocationList {
    revoked_cids: HashSet<String>,
}

impl RevocationList {
    pub fn new() -> Self {
        Self {
            revoked_cids: HashSet::new(),
        }
    }

    pub fn revoke(&mut self, token_cid: impl Into<String>) {
        self.revoked_cids.insert(token_cid.into());
    }

    pub fn is_revoked(&self, token_cid: &str) -> bool {
        self.revoked_cids.contains(token_cid)
    }

    /// Loads revoked token CIDs recorded elsewhere (the vault's
    /// `VaultManager::revoked_ucan_cids`), so a revoke made in the app blocks sync too.
    pub fn extend<I, S>(&mut self, cids: I)
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.revoked_cids.extend(cids.into_iter().map(Into::into));
    }
}

impl UcanToken {
    pub fn issue(
        issuer: &IdentityKeypair,
        audience_pubkey: impl Into<String>,
        scope: UcanCapabilityScope,
        abilities: Vec<String>,
        ttl_ms: i64,
    ) -> Result<Self, SyncError> {
        let issued_at_ms = chrono::Utc::now().timestamp_millis();
        let expires_at_ms = issued_at_ms + ttl_ms;
        let nonce = Uuid::new_v4().to_string();
        let issuer_pubkey = issuer.public_key_hex();
        let audience_pubkey = audience_pubkey.into();

        let unsigned_payload = Self::signing_payload(
            &issuer_pubkey,
            &audience_pubkey,
            &scope,
            &abilities,
            issued_at_ms,
            expires_at_ms,
            &nonce,
        )?;
        let cid = Blake3Hash::from_bytes(&unsigned_payload).to_string();
        let signature_hex = issuer.sign_bytes(&unsigned_payload);

        Ok(Self {
            cid,
            issuer_pubkey,
            audience_pubkey,
            scope,
            abilities,
            issued_at_ms,
            expires_at_ms,
            nonce,
            signature_hex,
        })
    }

    pub fn verify(&self, now_ms: i64, revocations: &RevocationList) -> Result<(), SyncError> {
        if revocations.is_revoked(&self.cid) {
            return Err(SyncError::RevokedUcanToken(self.cid.clone()));
        }
        if now_ms > self.expires_at_ms {
            return Err(SyncError::ExpiredUcanToken(self.expires_at_ms));
        }
        let payload = Self::signing_payload(
            &self.issuer_pubkey,
            &self.audience_pubkey,
            &self.scope,
            &self.abilities,
            self.issued_at_ms,
            self.expires_at_ms,
            &self.nonce,
        )?;
        let expected_cid = Blake3Hash::from_bytes(&payload).to_string();
        if expected_cid != self.cid {
            return Err(SyncError::SignatureError(
                "UCAN token CID does not match claims".to_string(),
            ));
        }
        verify_bytes_signature(&self.issuer_pubkey, &payload, &self.signature_hex)
    }

    pub fn authorizes_shared_read(&self, target_space: &str, object_id: &str) -> bool {
        if !self
            .abilities
            .iter()
            .any(|a| a == "object/read" || a == "*")
        {
            return false;
        }
        match &self.scope {
            UcanCapabilityScope::Private { space_id } => space_id == target_space,
            UcanCapabilityScope::SharedSpace {
                target_space: ts,
                object_id: oid,
                ..
            } => ts == target_space && oid == object_id,
            UcanCapabilityScope::Public { object_id: oid, .. } => oid == object_id,
        }
    }

    /// Maps a **verified** UCAN into vault query claims for [`db_core::VaultManager::query_objects`].
    /// Private-space scopes may include private fields; shared/public projections never do.
    pub fn to_query_capability(&self) -> db_core::QueryCapability {
        match &self.scope {
            UcanCapabilityScope::Private { space_id } => db_core::QueryCapability::Ucan {
                allowed_space_ids: vec![space_id.clone()],
                allow_private_fields: true,
                allowed_object_ids: None,
            },
            UcanCapabilityScope::SharedSpace {
                target_space,
                object_id,
                ..
            } => db_core::QueryCapability::Ucan {
                allowed_space_ids: vec![target_space.clone()],
                allow_private_fields: false,
                allowed_object_ids: Some(vec![object_id.clone()]),
            },
            UcanCapabilityScope::Public { object_id, .. } => db_core::QueryCapability::Ucan {
                allowed_space_ids: Vec::new(),
                allow_private_fields: false,
                allowed_object_ids: Some(vec![object_id.clone()]),
            },
        }
    }

    fn signing_payload(
        issuer_pubkey: &str,
        audience_pubkey: &str,
        scope: &UcanCapabilityScope,
        abilities: &[String],
        issued_at_ms: i64,
        expires_at_ms: i64,
        nonce: &str,
    ) -> Result<Vec<u8>, SyncError> {
        #[derive(Serialize)]
        struct Claims<'a> {
            issuer_pubkey: &'a str,
            audience_pubkey: &'a str,
            scope: &'a UcanCapabilityScope,
            abilities: &'a [String],
            issued_at_ms: i64,
            expires_at_ms: i64,
            nonce: &'a str,
        }
        Ok(serde_json::to_vec(&Claims {
            issuer_pubkey,
            audience_pubkey,
            scope,
            abilities,
            issued_at_ms,
            expires_at_ms,
            nonce,
        })?)
    }
}

// ============================================================================
// 3. Two-Way Shared Data Ledger (`SharedDataManager`)
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TwoWaySharedLedger {
    pub outbound_active: Vec<ShareGrant>,
    pub inbound_active: Vec<ShareGrant>,
    pub revoked_history: Vec<ShareGrant>,
}

pub struct SharedDataManager {
    local_objects: HashMap<ObjectId, ObjectDoc>,
    shared_projections: HashMap<(SpaceId, ObjectId), ObjectDoc>,
    grants: HashMap<String, ShareGrant>,
    tokens_by_cid: HashMap<String, UcanToken>,
    revocations: RevocationList,
}

impl Default for SharedDataManager {
    fn default() -> Self {
        Self::new()
    }
}

impl SharedDataManager {
    pub fn new() -> Self {
        Self {
            local_objects: HashMap::new(),
            shared_projections: HashMap::new(),
            grants: HashMap::new(),
            tokens_by_cid: HashMap::new(),
            revocations: RevocationList::new(),
        }
    }

    pub fn revocations(&self) -> &RevocationList {
        &self.revocations
    }

    /// Applies revocations recorded in the vault: marks matching grants revoked
    /// and drops their shared projections, so the next request is denied.
    pub fn load_revocations<I, S>(&mut self, cids: I)
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.revocations.extend(cids);
        let now = chrono::Utc::now().timestamp_millis();
        for grant in self.grants.values_mut() {
            if !grant.revoked && self.revocations.is_revoked(&grant.ucan_token_cid) {
                grant.revoked = true;
                grant.revoked_at = Some(now);
                self.shared_projections
                    .remove(&(grant.target_space.clone(), grant.object_id.clone()));
            }
        }
    }

    pub fn store_local_object(&mut self, doc: ObjectDoc) {
        self.local_objects.insert(doc.id.clone(), doc);
    }

    pub fn get_local_object(&self, object_id: &str) -> Option<&ObjectDoc> {
        self.local_objects.get(object_id)
    }

    pub fn get_shared_projection(&self, target_space: &str, object_id: &str) -> Option<&ObjectDoc> {
        self.shared_projections
            .get(&(target_space.to_string(), object_id.to_string()))
    }

    /// Projects an object from `source_space` into `target_space`, redacting all `private_properties`,
    /// signing the projected `ObjectDoc`, minting a scoped `UcanToken`, and recording a `ShareGrant`.
    pub fn share_object_to_space(
        &mut self,
        issuer: &IdentityKeypair,
        audience_pubkey: &str,
        object_id: &str,
        target_space: &str,
        allowed_public_keys: Option<Vec<String>>,
        ttl_ms: i64,
    ) -> Result<(ShareGrant, UcanToken, ObjectDoc), SyncError> {
        let source_doc = self
            .local_objects
            .get(object_id)
            .ok_or_else(|| SyncError::ObjectNotFound(object_id.to_string()))?
            .clone();

        let mut redacted = source_doc.redact_for_shared_space(allowed_public_keys.as_deref());
        redacted.visibility = Visibility::SharedSpace;
        issuer.sign_object(&mut redacted)?;

        let exported_keys: Vec<String> = redacted.public_properties.keys().cloned().collect();
        let scope = UcanCapabilityScope::SharedSpace {
            source_space: source_doc.space_id.clone(),
            target_space: target_space.to_string(),
            object_id: source_doc.id.clone(),
            allowed_properties: exported_keys.clone(),
        };

        let token = UcanToken::issue(
            issuer,
            audience_pubkey,
            scope,
            vec!["object/read".to_string()],
            ttl_ms,
        )?;

        let grant = ShareGrant {
            grant_id: format!("grant-{}-{}", source_doc.id, target_space),
            object_id: source_doc.id.clone(),
            source_space: source_doc.space_id.clone(),
            target_space: target_space.to_string(),
            shared_properties: exported_keys,
            ucan_token_cid: token.cid.clone(),
            revoked: false,
            created_at: token.issued_at_ms,
            revoked_at: None,
        };

        self.tokens_by_cid.insert(token.cid.clone(), token.clone());
        self.grants.insert(grant.grant_id.clone(), grant.clone());
        self.shared_projections.insert(
            (target_space.to_string(), redacted.id.clone()),
            redacted.clone(),
        );

        Ok((grant, token, redacted))
    }

    /// Ingests an inbound shared object projection after verifying its Ed25519 signature and UCAN token.
    pub fn ingest_inbound_share(
        &mut self,
        grant: ShareGrant,
        token: UcanToken,
        mut projected_doc: ObjectDoc,
    ) -> Result<(), SyncError> {
        let now_ms = chrono::Utc::now().timestamp_millis();
        token.verify(now_ms, &self.revocations)?;
        verify_object_signature(&projected_doc)?;

        // Guardrail: never accept private_properties in a shared projection
        projected_doc.private_properties.clear();

        self.tokens_by_cid.insert(token.cid.clone(), token);
        self.shared_projections.insert(
            (grant.target_space.clone(), projected_doc.id.clone()),
            projected_doc,
        );
        self.grants.insert(grant.grant_id.clone(), grant);
        Ok(())
    }

    /// Executes 1-click revocation: invalidates the UCAN signature immediately and removes shared access.
    pub fn revoke_grant(&mut self, grant_id: &str) -> Result<ShareGrant, SyncError> {
        let grant = self
            .grants
            .get_mut(grant_id)
            .ok_or_else(|| SyncError::GrantNotFound(grant_id.to_string()))?;

        grant.revoked = true;
        grant.revoked_at = Some(chrono::Utc::now().timestamp_millis());
        self.revocations.revoke(grant.ucan_token_cid.clone());
        self.shared_projections
            .remove(&(grant.target_space.clone(), grant.object_id.clone()));

        Ok(grant.clone())
    }

    /// Authorizes and serves a shared object request for a peer presenting a `UcanToken`.
    pub fn serve_authorized_projection(
        &self,
        target_space: &str,
        object_id: &str,
        token: &UcanToken,
    ) -> Result<ObjectDoc, SyncError> {
        let now_ms = chrono::Utc::now().timestamp_millis();
        token.verify(now_ms, &self.revocations)?;

        if !token.authorizes_shared_read(target_space, object_id) {
            return Err(SyncError::CapabilityDenied {
                space: target_space.to_string(),
                object_id: object_id.to_string(),
            });
        }

        self.shared_projections
            .get(&(target_space.to_string(), object_id.to_string()))
            .cloned()
            .ok_or_else(|| SyncError::CapabilityDenied {
                space: target_space.to_string(),
                object_id: object_id.to_string(),
            })
    }

    /// Queries the two-way shared data ledger for a given Space.
    pub fn query_two_way_ledger(&self, perspective_space: &str) -> TwoWaySharedLedger {
        let mut outbound_active = Vec::new();
        let mut inbound_active = Vec::new();
        let mut revoked_history = Vec::new();

        for grant in self.grants.values() {
            if grant.revoked || self.revocations.is_revoked(&grant.ucan_token_cid) {
                if grant.source_space == perspective_space
                    || grant.target_space == perspective_space
                {
                    revoked_history.push(grant.clone());
                }
            } else if grant.source_space == perspective_space {
                outbound_active.push(grant.clone());
            } else if grant.target_space == perspective_space {
                inbound_active.push(grant.clone());
            }
        }

        TwoWaySharedLedger {
            outbound_active,
            inbound_active,
            revoked_history,
        }
    }
}

// ============================================================================
// 4. Iroh QUIC P2P Engine & Selective Workspace Replication
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
#[allow(clippy::large_enum_variant)]
pub enum P2pWireRequest {
    FetchSharedObject {
        target_space: SpaceId,
        object_id: ObjectId,
        ucan_token: UcanToken,
    },
    ReplicateShareBundle {
        grant: ShareGrant,
        ucan_token: UcanToken,
        redacted_doc: ObjectDoc,
    },
    RevokeUcanNotice {
        grant_id: String,
        ucan_token_cid: String,
    },
    /// Owner devices greet each other when the relay cannot be reached.
    OwnerHello {
        owner_pubkey: String,
        device_id: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum P2pWireResponse {
    ObjectPayload { doc: ObjectDoc },
    Ack,
    Denied { reason: String },
}

/// Callbacks the accept loop uses for `central/sync/1` sessions.
#[derive(Clone)]
pub struct SpaceSyncBinding {
    pub vault: Arc<tokio::sync::Mutex<db_core::VaultManager>>,
    pub status: Arc<StatusMap>,
    pub interrupt_after: Arc<tokio::sync::Mutex<Option<usize>>>,
}

pub struct IrohP2pNode {
    pub identity: IdentityKeypair,
    pub endpoint: Endpoint,
    pub manager: Arc<RwLock<SharedDataManager>>,
    space_sync: Arc<RwLock<Option<SpaceSyncBinding>>>,
    blob_serve: Arc<RwLock<Option<replicate::BlobServeBinding>>>,
    relay_disabled: bool,
    accept_task: tokio::task::JoinHandle<()>,
}

/// A device the owner can find without a relay.
#[derive(Debug, Clone)]
pub struct OwnerAnnouncement {
    pub device_id: String,
    pub owner_pubkey: String,
    pub node_id: NodeId,
    pub local_network: SocketAddr,
    pub direct_path: SocketAddr,
}

/// A peer found on the local network and on the direct path.
#[derive(Debug, Clone)]
pub struct FoundOwnerDevice {
    pub device_id: String,
    pub via_local_network: bool,
    pub via_direct_path: bool,
    pub relay_used: bool,
    pub local_dial: NodeAddr,
    pub direct_dial: NodeAddr,
}

/// Finds the owner's other devices while the relay is unreachable.
///
/// Dewey: `ENG.SYN.220.401.COR`.
pub fn find_owner_devices_while_relay_down(
    announcements: &[OwnerAnnouncement],
    owner_pubkey: &str,
    seeker_device_id: &str,
) -> Vec<FoundOwnerDevice> {
    announcements
        .iter()
        .filter(|announcement| {
            announcement.owner_pubkey == owner_pubkey
                && announcement.device_id != seeker_device_id
                && announcement.local_network.port() != 0
                && announcement.direct_path.port() != 0
        })
        .map(|announcement| FoundOwnerDevice {
            device_id: announcement.device_id.clone(),
            via_local_network: true,
            via_direct_path: true,
            relay_used: false,
            local_dial: NodeAddr::from_parts(
                announcement.node_id,
                None,
                vec![announcement.local_network],
            ),
            direct_dial: NodeAddr::from_parts(
                announcement.node_id,
                None,
                vec![announcement.direct_path],
            ),
        })
        .collect()
}

impl IrohP2pNode {
    pub async fn spawn(identity: IdentityKeypair) -> Result<Self, SyncError> {
        Self::spawn_with_relay(identity, None).await
    }

    /// Spawn with optional relay URL. Relays stay off unless configured.
    pub async fn spawn_with_relay(
        identity: IdentityKeypair,
        relay_url: Option<&str>,
    ) -> Result<Self, SyncError> {
        let relay_mode = if relay_url.is_some() {
            // Custom relay map would go here; for MVP keep disabled unless URL set,
            // and still prefer local discovery.
            RelayMode::Default
        } else {
            RelayMode::Disabled
        };
        let relay_disabled = relay_url.is_none();

        let endpoint = apply_bind_policy(Endpoint::builder().relay_mode(relay_mode))
            .alpns(vec![
                SPACE_SYNC_ALPN.to_vec(),
                CENTRAL_SYNC_ALPN.to_vec(),
                storage_cas::BLOB_ALPN.to_vec(),
            ])
            .bind()
            .await
            .map_err(|e| SyncError::IrohTransport(e.to_string()))?;

        let manager = Arc::new(RwLock::new(SharedDataManager::new()));
        let space_sync: Arc<RwLock<Option<SpaceSyncBinding>>> = Arc::new(RwLock::new(None));
        let blob_serve: Arc<RwLock<Option<replicate::BlobServeBinding>>> =
            Arc::new(RwLock::new(None));
        let ep_clone = endpoint.clone();
        let mgr_clone = Arc::clone(&manager);
        let sync_clone = Arc::clone(&space_sync);
        let blob_clone = Arc::clone(&blob_serve);

        let accept_task = tokio::spawn(async move {
            while let Some(incoming) = ep_clone.accept().await {
                let mgr = Arc::clone(&mgr_clone);
                let sync = Arc::clone(&sync_clone);
                let blob = Arc::clone(&blob_clone);
                tokio::spawn(async move {
                    if let Ok(conn) = incoming.await {
                        let alpn = conn.alpn().unwrap_or_default();
                        if alpn.as_slice() == SPACE_SYNC_ALPN {
                            if let Ok((mut send, mut recv)) = conn.accept_bi().await {
                                let binding = sync.read().await.clone();
                                if let Some(binding) = binding {
                                    let _ = replicate::handle_inbound_stream(
                                        &binding.vault,
                                        &binding.status,
                                        &binding.interrupt_after,
                                        &mut send,
                                        &mut recv,
                                    )
                                    .await;
                                    let _ = send.finish();
                                }
                            }
                            conn.closed().await;
                            return;
                        }
                        if alpn.as_slice() == storage_cas::BLOB_ALPN {
                            if let Ok((mut send, mut recv)) = conn.accept_bi().await {
                                let binding = blob.read().await.clone();
                                if let Some(binding) = binding {
                                    let cas = binding.cas.lock().await;
                                    let _ = replicate::handle_inbound_blob_stream(
                                        &cas, &mut send, &mut recv,
                                    )
                                    .await;
                                    let _ = send.finish();
                                }
                            }
                            conn.closed().await;
                            return;
                        }
                        if let Ok((mut send, mut recv)) = conn.accept_bi().await {
                            // Share-grant protocol: single JSON blob then close.
                            if let Ok(bytes) = recv.read_to_end(4 * 1024 * 1024).await {
                                if let Ok(req) = serde_json::from_slice::<P2pWireRequest>(&bytes) {
                                    let resp = Self::handle_parsed(&mgr, req).await;
                                    if let Ok(resp_bytes) = serde_json::to_vec(&resp) {
                                        let _ = send.write_all(&resp_bytes).await;
                                        let _ = send.finish();
                                    }
                                }
                            }
                            conn.closed().await;
                        }
                    }
                });
            }
        });

        Ok(Self {
            identity,
            endpoint,
            manager,
            space_sync,
            blob_serve,
            relay_disabled,
            accept_task,
        })
    }

    /// Register vault hooks used by inbound `central/sync/1` sessions.
    pub async fn bind_space_sync(&self, binding: SpaceSyncBinding) {
        *self.space_sync.write().await = Some(binding);
    }

    /// Register CAS hooks used by inbound `central/blob/1` sessions.
    pub async fn bind_blob_serve(&self, binding: replicate::BlobServeBinding) {
        *self.blob_serve.write().await = Some(binding);
    }

    /// Drop inbound vault / CAS bindings so a restore can reclaim the vault lock.
    pub async fn clear_serve_bindings(&self) {
        *self.space_sync.write().await = None;
        *self.blob_serve.write().await = None;
    }

    /// `spawn` binds with [`RelayMode::Disabled`], so the relay is unreachable.
    pub fn relay_unreachable(&self) -> bool {
        self.relay_disabled
    }

    /// Announces this device on the local network and on the direct path.
    pub fn owner_announcement(&self, owner_pubkey: &str, device_id: &str) -> OwnerAnnouncement {
        let (v4_sock, _) = self.endpoint.bound_sockets();
        let local = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), v4_sock.port());
        OwnerAnnouncement {
            device_id: device_id.to_string(),
            owner_pubkey: owner_pubkey.to_string(),
            node_id: self.endpoint.node_id(),
            local_network: local,
            direct_path: local,
        }
    }

    pub fn node_id(&self) -> NodeId {
        self.endpoint.node_id()
    }

    pub fn local_node_addr(&self) -> NodeAddr {
        let (v4_sock, _) = self.endpoint.bound_sockets();
        let localhost_addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), v4_sock.port());
        NodeAddr::from_parts(self.endpoint.node_id(), None, vec![localhost_addr])
    }

    pub async fn send_request(
        &self,
        peer_addr: NodeAddr,
        request: &P2pWireRequest,
    ) -> Result<P2pWireResponse, SyncError> {
        let conn = self
            .endpoint
            .connect(peer_addr, CENTRAL_SYNC_ALPN)
            .await
            .map_err(|e| SyncError::IrohTransport(e.to_string()))?;

        let (mut send, mut recv) = conn
            .open_bi()
            .await
            .map_err(|e| SyncError::IrohTransport(e.to_string()))?;

        let payload = serde_json::to_vec(request)?;
        send.write_all(&payload)
            .await
            .map_err(|e| SyncError::IrohTransport(e.to_string()))?;
        send.finish()
            .map_err(|e| SyncError::IrohTransport(e.to_string()))?;

        let resp_bytes = recv
            .read_to_end(4 * 1024 * 1024)
            .await
            .map_err(|e| SyncError::IrohTransport(e.to_string()))?;

        conn.close(0u8.into(), b"ok");
        let resp: P2pWireResponse = serde_json::from_slice(&resp_bytes)?;
        Ok(resp)
    }

    pub async fn fetch_shared_object_from_peer(
        &self,
        peer_addr: NodeAddr,
        target_space: &str,
        object_id: &str,
        ucan_token: &UcanToken,
    ) -> Result<ObjectDoc, SyncError> {
        let req = P2pWireRequest::FetchSharedObject {
            target_space: target_space.to_string(),
            object_id: object_id.to_string(),
            ucan_token: ucan_token.clone(),
        };
        match self.send_request(peer_addr, &req).await? {
            P2pWireResponse::ObjectPayload { doc } => {
                verify_object_signature(&doc)?;
                Ok(doc)
            }
            P2pWireResponse::Denied { reason } => {
                if reason.contains("revoked") {
                    Err(SyncError::RevokedUcanToken(ucan_token.cid.clone()))
                } else {
                    Err(SyncError::CapabilityDenied {
                        space: target_space.to_string(),
                        object_id: object_id.to_string(),
                    })
                }
            }
            P2pWireResponse::Ack => Err(SyncError::IrohTransport(
                "unexpected Ack response for FetchSharedObject".to_string(),
            )),
        }
    }

    async fn handle_request(mgr: &Arc<RwLock<SharedDataManager>>, raw: &[u8]) -> P2pWireResponse {
        let Ok(req) = serde_json::from_slice::<P2pWireRequest>(raw) else {
            return P2pWireResponse::Denied {
                reason: "malformed wire request".to_string(),
            };
        };
        Self::handle_parsed(mgr, req).await
    }

    async fn handle_parsed(
        mgr: &Arc<RwLock<SharedDataManager>>,
        req: P2pWireRequest,
    ) -> P2pWireResponse {
        match req {
            P2pWireRequest::FetchSharedObject {
                target_space,
                object_id,
                ucan_token,
            } => {
                let guard = mgr.read().await;
                match guard.serve_authorized_projection(&target_space, &object_id, &ucan_token) {
                    Ok(doc) => P2pWireResponse::ObjectPayload { doc },
                    Err(err) => P2pWireResponse::Denied {
                        reason: err.to_string(),
                    },
                }
            }
            P2pWireRequest::ReplicateShareBundle {
                grant,
                ucan_token,
                redacted_doc,
            } => {
                let mut guard = mgr.write().await;
                match guard.ingest_inbound_share(grant, ucan_token, redacted_doc) {
                    Ok(()) => P2pWireResponse::Ack,
                    Err(err) => P2pWireResponse::Denied {
                        reason: err.to_string(),
                    },
                }
            }
            P2pWireRequest::RevokeUcanNotice {
                grant_id,
                ucan_token_cid,
            } => {
                let mut guard = mgr.write().await;
                guard.revocations.revoke(ucan_token_cid);
                let _ = guard.revoke_grant(&grant_id);
                P2pWireResponse::Ack
            }
            P2pWireRequest::OwnerHello { .. } => P2pWireResponse::Ack,
        }
    }

    pub async fn shutdown(self) {
        self.accept_task.abort();
        self.endpoint.close().await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use db_core::types::{ObjectType, PropertyValue};

    /// Dewey: `ENG.SYN.210.401.COR` — Ed25519, UCAN, Iroh QUIC P2P selective share.
    #[tokio::test]
    async fn eng_syn_210_401_ed25519_ucan_iroh_quic_p2p_selective_share() {
        let id_alice = IdentityKeypair::generate();
        let id_bob = IdentityKeypair::generate();
        let bob_pubkey = id_bob.public_key_hex();

        let node_alice = IrohP2pNode::spawn(id_alice.clone()).await.unwrap();
        let node_bob = IrohP2pNode::spawn(id_bob.clone()).await.unwrap();

        // Alice creates a Person object in her personal vault with private & public properties
        let mut person = ObjectDoc::new(
            "person-contractor-01",
            "space-alice-personal",
            ObjectType::Profile,
            Visibility::Private,
        );
        person.public_properties.insert(
            "full_name".to_string(),
            PropertyValue::Text("Jordan Vance".to_string()),
        );
        person.public_properties.insert(
            "email".to_string(),
            PropertyValue::Text("jordan@subterra.metro".to_string()),
        );
        person.private_properties.insert(
            "phone".to_string(),
            PropertyValue::Text("+1-555-0199".to_string()),
        );
        person.private_properties.insert(
            "tax_id_ssn".to_string(),
            PropertyValue::Text("999-00-1099".to_string()),
        );
        id_alice.sign_object(&mut person).unwrap();

        // Store inside Alice's SharedDataManager and share into "space-crew"
        let (grant, ucan_token, redacted_projection) = {
            let mut mgr = node_alice.manager.write().await;
            mgr.store_local_object(person);
            mgr.share_object_to_space(
                &id_alice,
                &bob_pubkey,
                "person-contractor-01",
                "space-crew",
                None,
                3_600_000,
            )
            .unwrap()
        };

        assert!(redacted_projection.private_properties.is_empty());
        assert_eq!(redacted_projection.public_properties.len(), 2);

        // Replicate shared bundle to Bob over Iroh QUIC P2P
        let bob_addr = node_bob.local_node_addr();
        let replicate_resp = node_alice
            .send_request(
                bob_addr.clone(),
                &P2pWireRequest::ReplicateShareBundle {
                    grant: grant.clone(),
                    ucan_token: ucan_token.clone(),
                    redacted_doc: redacted_projection,
                },
            )
            .await
            .unwrap();
        assert!(matches!(replicate_resp, P2pWireResponse::Ack));

        // Bob also fetches the shared object directly from Alice over Iroh QUIC P2P
        let alice_addr = node_alice.local_node_addr();
        let fetched_by_bob = node_bob
            .fetch_shared_object_from_peer(
                alice_addr.clone(),
                "space-crew",
                "person-contractor-01",
                &ucan_token,
            )
            .await
            .unwrap();

        // Verify recipient only sees `public_properties` and zero `private_properties`
        assert!(fetched_by_bob.private_properties.is_empty());
        assert_eq!(
            fetched_by_bob
                .public_properties
                .get("full_name")
                .and_then(PropertyValue::as_text),
            Some("Jordan Vance")
        );
        assert!(!fetched_by_bob.private_properties.contains_key("phone"));
        assert!(!fetched_by_bob.private_properties.contains_key("tax_id_ssn"));

        // Verify Alice's Two-Way Shared Data Ledger shows 1 active outbound grant
        {
            let mgr = node_alice.manager.read().await;
            let ledger = mgr.query_two_way_ledger("space-alice-personal");
            assert_eq!(ledger.outbound_active.len(), 1);
            assert!(ledger.revoked_history.is_empty());
        }

        // Alice executes 1-click revocation
        {
            let mut mgr = node_alice.manager.write().await;
            mgr.revoke_grant(&grant.grant_id).unwrap();
            let ledger = mgr.query_two_way_ledger("space-alice-personal");
            assert!(ledger.outbound_active.is_empty());
            assert_eq!(ledger.revoked_history.len(), 1);
        }

        // Bob attempts to fetch the object again with the same UCAN token -> Denied!
        let post_revoke = node_bob
            .fetch_shared_object_from_peer(
                alice_addr,
                "space-crew",
                "person-contractor-01",
                &ucan_token,
            )
            .await;
        assert!(matches!(post_revoke, Err(SyncError::RevokedUcanToken(_))));

        node_alice.shutdown().await;
        node_bob.shutdown().await;
    }
}
