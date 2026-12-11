//! Access ledger: every way an object can leave the owner's hands, in one place.
//!
//! One record per grant (who, what, how much), one check on every non-owner read
//! and write, one owner-only query, and an append-only audit trail (#218).
//!
//! Dewey: `ENG.VLT.420.201.COR` (ledger), `ENG.VLT.420.101.COR` (query),
//! `ENG.VLT.420.401.COR` (check), `ENG.VLT.420.402.COR` (switch off),
//! `ENG.VLT.420.403.COR` (audit trail). Core has no AI code: "AI" is a label here.

mod ledger;
mod query;

pub use query::{AccessGroupBy, AccessPage, AccessQuery, AccessRow, AccessState};

/// SQL fragment: grant `g` covers object `o` (active, scope match, not excluded).
pub(crate) fn covers_sql() -> &'static str {
    ledger::COVERS_SQL
}

use serde::{Deserialize, Serialize};

/// Who receives access.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GranteeKind {
    /// A member of a shared Space.
    Person,
    /// Another Space, through a share grant.
    Space,
    /// An AI provider used by an agent, or an outside agent holding an API key.
    Ai,
    /// An outside service that is not AI (bank, mail, calendar, GitHub).
    Connector,
    /// Installed plugin code on this device.
    Plugin,
    /// A published page, a public Space or a community hub.
    Public,
}

impl GranteeKind {
    pub const ALL: [GranteeKind; 6] = [
        Self::Person,
        Self::Space,
        Self::Ai,
        Self::Connector,
        Self::Plugin,
        Self::Public,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Person => "person",
            Self::Space => "space",
            Self::Ai => "ai",
            Self::Connector => "connector",
            Self::Plugin => "plugin",
            Self::Public => "public",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.as_str() == value)
    }

    /// Plain label for the UI ("People", "AI", ...).
    pub fn label(self) -> &'static str {
        match self {
            Self::Person => "People",
            Self::Space => "Spaces",
            Self::Ai => "AI",
            Self::Connector => "Connectors",
            Self::Plugin => "Plugins",
            Self::Public => "Public",
        }
    }
}

/// Where data goes once it leaves the vault. Names follow #140/#141 exactly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tier {
    /// Same machine (loopback).
    Local,
    /// A gate the owner adds, such as Hermes on Deandra.
    PrivateRemote,
    /// Cloud APIs, community hubs, other people's servers.
    PublicRemote,
}

impl Tier {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Local => "local",
            Self::PrivateRemote => "private_remote",
            Self::PublicRemote => "public_remote",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "local" => Some(Self::Local),
            "private_remote" => Some(Self::PrivateRemote),
            "public_remote" => Some(Self::PublicRemote),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Local => "Local",
            Self::PrivateRemote => "Private remote",
            Self::PublicRemote => "Public remote",
        }
    }
}

/// What a grant covers.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum GrantScope {
    Space {
        space_id: String,
    },
    /// A type in one Space, or in every Space when `space_id` is `None`.
    Type {
        space_id: Option<String>,
        type_key: String,
    },
    Object {
        space_id: String,
        object_id: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GrantAccess {
    Read,
    ReadWrite,
}

impl GrantAccess {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::ReadWrite => "read_write",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "read" => Some(Self::Read),
            "read_write" => Some(Self::ReadWrite),
            _ => None,
        }
    }
}

/// Whether a grantee may ever receive private properties (decision 3 of #218).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrivateRule {
    /// Never: Public remote, Person, Space and Public.
    Never,
    /// Off by default, the owner may switch it on: Private remote.
    Switchable,
    /// On-device code: Local and Plugin.
    Always,
}

impl PrivateRule {
    pub fn for_grantee(kind: GranteeKind, tier: Option<Tier>) -> Self {
        match kind {
            GranteeKind::Person | GranteeKind::Space | GranteeKind::Public => Self::Never,
            GranteeKind::Plugin => Self::Always,
            GranteeKind::Ai | GranteeKind::Connector => match tier {
                Some(Tier::Local) => Self::Always,
                Some(Tier::PrivateRemote) => Self::Switchable,
                Some(Tier::PublicRemote) | None => Self::Never,
            },
        }
    }
}

/// Who: a stable key, a kind, a label and (for anything leaving the device) a tier.
///
/// Keys: `member:<pubkey>`, `space:<id>`, `ai:<connector object id>`, `key:<key id>`,
/// `plugin:<id>`, `connector:<plugin id>/<name>`, `public:page:<object id>`,
/// `public:space:<id>`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Grantee {
    pub key: String,
    pub kind: GranteeKind,
    pub label: String,
    pub tier: Option<Tier>,
}

impl Grantee {
    pub fn api_key(key_id: &str, label: &str) -> Self {
        Self {
            key: format!("key:{key_id}"),
            kind: GranteeKind::Ai,
            label: label.to_string(),
            tier: Some(Tier::PublicRemote),
        }
    }
}

/// One row of the ledger.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AccessGrant {
    pub grant_id: String,
    pub grantee: Grantee,
    pub scope: GrantScope,
    pub access: GrantAccess,
    pub include_private: bool,
    /// Where the row came from (`share_grant:<id>`, `member:<id>`, `key:<id>:<space>`,
    /// `publish:<event>`, `public_space:<id>`), or `None` for a direct grant.
    pub source: Option<String>,
    pub created_at: i64,
    pub revoked_at: Option<i64>,
    pub ucan_cid: Option<String>,
    pub last_used_at: Option<i64>,
    pub use_count: i64,
}

impl AccessGrant {
    pub fn is_active(&self) -> bool {
        self.revoked_at.is_none()
    }

    pub fn private_rule(&self) -> PrivateRule {
        PrivateRule::for_grantee(self.grantee.kind, self.grantee.tier)
    }
}

/// One audit-trail row. Rows are never edited or removed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AccessEvent {
    pub event_id: String,
    pub at: i64,
    pub actor: String,
    pub action: String,
    pub grant_id: Option<String>,
    pub grantee_key: Option<String>,
    pub object_id: Option<String>,
    pub detail_json: String,
}

/// Filter for [`crate::VaultManager::access_log`].
#[derive(Debug, Clone, Default)]
pub struct AccessLogFilter {
    pub grantee_key: Option<String>,
    pub object_id: Option<String>,
    pub limit: usize,
}

/// Result of [`crate::VaultManager::check_access`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccessDecision {
    Allow { include_private: bool },
    Deny,
}

/// One entry of the computed **Shared with** System property (`ENG.VLT.320.287.COR`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SharedWithEntry {
    pub grant_id: String,
    pub kind: GranteeKind,
    pub grantee_key: String,
    pub grantee_label: String,
    pub tier: Option<Tier>,
    /// `direct`, `space` or `type`.
    pub via: String,
    pub access: GrantAccess,
    /// `yes`, `no` or `never`.
    pub private: String,
    pub since: i64,
}

/// Key of the computed System property.
pub const SHARED_WITH_KEY: &str = "shared_with";
