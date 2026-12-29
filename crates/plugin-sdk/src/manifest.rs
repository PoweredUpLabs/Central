//! `plugin.toml`: the plugin manifest, trust tier, category and SDK compatibility
//! (`ENG.EXT.010.101.COR`, `ENG.EXT.010.102.COR`, `ENG.EXT.010.401.COR`).

use std::collections::BTreeSet;

use semver::{Version, VersionReq};
use serde::{Deserialize, Serialize};
use toml::Value;

/// Prefix reserved for Central's own first-party plugins.
pub const FIRST_PARTY_PREFIX: &str = "central-plugin-";

/// A parsed `plugin.toml`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Manifest {
    pub plugin: PluginInfo,
    pub permissions: Permissions,
    pub contributes: Contributes,
    pub requires: Requires,
}

/// The `[plugin]` table.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PluginInfo {
    /// Cargo package name, lowercase kebab case.
    pub id: String,
    pub name: String,
    pub version: Version,
    /// SDK versions this plugin builds against (Cargo caret rules: `"0.1"` means `^0.1`).
    pub sdk: VersionReq,
    /// Declared tier. A claim only: the host computes the effective tier ([`effective_tier`]).
    pub tier: Tier,
    pub category: Category,
    pub summary: String,
    /// Material Symbols glyph name for the shell icon picker.
    pub icon: String,
    pub authors: Vec<String>,
    pub license: String,
    pub repository: Option<String>,
    /// Install on first run. Only honoured in a first-party build (`ENG.EXT.010.103.COR`).
    pub default_installed: bool,
}

/// Trust tier, used by the Marketplace to sort. Kebab case in TOML.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[non_exhaustive]
pub enum Tier {
    CentralVerified,
    MarketplaceVerified,
    Community,
}

impl Tier {
    pub const ALL: [Tier; 3] = [
        Tier::CentralVerified,
        Tier::MarketplaceVerified,
        Tier::Community,
    ];

    /// What the Marketplace badge says.
    pub fn label(&self) -> &'static str {
        match self {
            Tier::CentralVerified => "Central verified",
            Tier::MarketplaceVerified => "Marketplace verified",
            Tier::Community => "Community",
        }
    }

    /// Sort rank: 0 is the most trusted.
    pub fn rank(&self) -> u8 {
        match self {
            Tier::CentralVerified => 0,
            Tier::MarketplaceVerified => 1,
            Tier::Community => 2,
        }
    }

    /// TOML key (`central-verified`).
    pub fn key(&self) -> &'static str {
        match self {
            Tier::CentralVerified => "central-verified",
            Tier::MarketplaceVerified => "marketplace-verified",
            Tier::Community => "community",
        }
    }

    pub fn from_key(key: &str) -> Option<Tier> {
        Tier::ALL.into_iter().find(|t| t.key() == key)
    }
}

/// Marketplace category. One per plugin; a filter, never a folder. Kebab case in TOML.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[non_exhaustive]
pub enum Category {
    TimeManagement,
    Productivity,
    CommunityHubs,
    Finance,
    Tools,
    Misc,
}

impl Category {
    pub const ALL: [Category; 6] = [
        Category::TimeManagement,
        Category::Productivity,
        Category::CommunityHubs,
        Category::Finance,
        Category::Tools,
        Category::Misc,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            Category::TimeManagement => "Time management",
            Category::Productivity => "Productivity",
            Category::CommunityHubs => "Community hubs",
            Category::Finance => "Finance",
            Category::Tools => "Tools",
            Category::Misc => "Misc",
        }
    }

    /// TOML key (`time-management`).
    pub fn key(&self) -> &'static str {
        match self {
            Category::TimeManagement => "time-management",
            Category::Productivity => "productivity",
            Category::CommunityHubs => "community-hubs",
            Category::Finance => "finance",
            Category::Tools => "tools",
            Category::Misc => "misc",
        }
    }

    pub fn from_key(key: &str) -> Option<Category> {
        Category::ALL.into_iter().find(|c| c.key() == key)
    }
}

/// The `[permissions]` table. The host enforces these through [`crate::Host`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Permissions {
    pub read_types: Vec<String>,
    pub write_types: Vec<String>,
    /// Domains the plugin talks to. Declarative for native plugins: shown as "Connects to".
    pub network: Vec<String>,
    pub secrets: bool,
    /// May read the MCP catalog and call other plugins' tools.
    pub serve_mcp: bool,
    /// May show notices (`Host::notify`, `ENG.EXT.010.203.COR`).
    pub notify: bool,
}

/// The `[contributes]` table: every id a plugin may offer through a seam.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Contributes {
    pub panels: Vec<String>,
    pub commands: Vec<String>,
    pub topbar_launchers: Vec<String>,
    pub status_items: Vec<String>,
    pub channel_pins: Vec<String>,
    pub settings_pages: Vec<String>,
    pub mcp_tools: Vec<String>,
    pub types: Vec<String>,
    pub type_properties: Vec<String>,
    pub space_sections: Vec<String>,
    /// Widget ids (`ENG.EXT.010.202.COR`); share the seam namespace with panels and commands.
    pub widgets: Vec<String>,
}

/// The `[requires]` table.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Requires {
    /// Type pack ids the plugin needs in the Space, lowercase kebab case
    /// (`pack-freelance-ops`). Installing the plugin offers to install any that are
    /// missing first (`MKT.PCK.210.203.DSK`).
    pub packs: Vec<String>,
}

/// A problem that does not stop the manifest loading.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ManifestWarning {
    UnknownKey(String),
    UnknownCategory(String),
    UnknownTier(String),
    DefaultInstallNeedsFirstParty,
}

impl std::fmt::Display for ManifestWarning {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ManifestWarning::UnknownKey(k) => write!(f, "unknown key `{k}` ignored"),
            ManifestWarning::UnknownCategory(c) => {
                write!(f, "unknown category `{c}`, read as misc")
            }
            ManifestWarning::UnknownTier(t) => write!(f, "unknown tier `{t}`, read as community"),
            ManifestWarning::DefaultInstallNeedsFirstParty => {
                write!(
                    f,
                    "default_installed is only honoured in a first-party build"
                )
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum ManifestError {
    #[error("plugin.toml is not valid TOML: {0}")]
    Toml(String),
    #[error("plugin.toml is missing `{0}`")]
    Missing(&'static str),
    #[error("plugin.toml `{key}` has the wrong type, expected {expected}")]
    WrongType { key: String, expected: &'static str },
    #[error("plugin id `{0}` must be lowercase kebab case (a-z, 0-9, -)")]
    BadId(String),
    #[error("plugin.toml `{key}` is not a valid version: {message}")]
    BadVersion { key: &'static str, message: String },
    #[error("contribution id `{0}` is listed twice")]
    DuplicateContribution(String),
    #[error("pack id `{0}` in `requires.packs` must be lowercase kebab case (a-z, 0-9, -)")]
    BadPackId(String),
}

impl Manifest {
    /// Parses `plugin.toml`. Unknown keys, categories and tiers are warnings, so older hosts
    /// keep reading newer manifests.
    pub fn from_toml(s: &str) -> Result<(Manifest, Vec<ManifestWarning>), ManifestError> {
        let root: toml::Table = s
            .parse()
            .map_err(|e: toml::de::Error| ManifestError::Toml(e.message().to_string()))?;
        let mut warnings = Vec::new();
        for key in root.keys() {
            if !["plugin", "permissions", "contributes", "requires"].contains(&key.as_str()) {
                warnings.push(ManifestWarning::UnknownKey(key.clone()));
            }
        }

        let empty = toml::Table::new();
        let plugin = match root.get("plugin") {
            Some(Value::Table(t)) => t,
            Some(_) => return Err(wrong("plugin", "a table")),
            None => return Err(ManifestError::Missing("plugin")),
        };
        let mut t = Section::new("plugin", plugin, &mut warnings);
        let id = t.req_str("id", "plugin.id")?;
        let name = t.req_str("name", "plugin.name")?;
        let version_s = t.req_str("version", "plugin.version")?;
        let sdk_s = t.req_str("sdk", "plugin.sdk")?;
        let tier_s = t.opt_str("tier")?;
        let category_s = t.opt_str("category")?;
        let summary = t.opt_str("summary")?.unwrap_or_default();
        let icon = t.opt_str("icon")?.unwrap_or_else(|| "puzzle".to_string());
        let authors = t.opt_list("authors")?;
        let license = t.opt_str("license")?.unwrap_or_default();
        let repository = t.opt_str("repository")?;
        let default_installed = t.opt_bool("default_installed")?;
        t.finish(&[
            "id",
            "name",
            "version",
            "sdk",
            "tier",
            "category",
            "summary",
            "icon",
            "authors",
            "license",
            "repository",
            "default_installed",
        ]);

        if !is_kebab(&id) {
            return Err(ManifestError::BadId(id));
        }
        let version = Version::parse(&version_s).map_err(|e| ManifestError::BadVersion {
            key: "plugin.version",
            message: e.to_string(),
        })?;
        let sdk = VersionReq::parse(&sdk_s).map_err(|e| ManifestError::BadVersion {
            key: "plugin.sdk",
            message: e.to_string(),
        })?;
        let tier = match tier_s {
            None => Tier::Community,
            Some(k) => Tier::from_key(&k).unwrap_or_else(|| {
                warnings.push(ManifestWarning::UnknownTier(k));
                Tier::Community
            }),
        };
        let category = match category_s {
            None => Category::Misc,
            Some(k) => Category::from_key(&k).unwrap_or_else(|| {
                warnings.push(ManifestWarning::UnknownCategory(k));
                Category::Misc
            }),
        };

        let perms_t = table(&root, "permissions")?.unwrap_or(&empty);
        let mut p = Section::new("permissions", perms_t, &mut warnings);
        let permissions = Permissions {
            read_types: p.opt_list("read_types")?,
            write_types: p.opt_list("write_types")?,
            network: p.opt_list("network")?,
            secrets: p.opt_bool("secrets")?,
            serve_mcp: p.opt_bool("serve_mcp")?,
            notify: p.opt_bool("notify")?,
        };
        p.finish(&[
            "read_types",
            "write_types",
            "network",
            "secrets",
            "serve_mcp",
            "notify",
        ]);

        let contrib_t = table(&root, "contributes")?.unwrap_or(&empty);
        let mut c = Section::new("contributes", contrib_t, &mut warnings);
        let contributes = Contributes {
            panels: c.opt_list("panels")?,
            commands: c.opt_list("commands")?,
            topbar_launchers: c.opt_list("topbar_launchers")?,
            status_items: c.opt_list("status_items")?,
            channel_pins: c.opt_list("channel_pins")?,
            settings_pages: c.opt_list("settings_pages")?,
            mcp_tools: c.opt_list("mcp_tools")?,
            types: c.opt_list("types")?,
            type_properties: c.opt_list("type_properties")?,
            space_sections: c.opt_list("space_sections")?,
            widgets: c.opt_list("widgets")?,
        };
        c.finish(&[
            "panels",
            "commands",
            "topbar_launchers",
            "status_items",
            "channel_pins",
            "settings_pages",
            "mcp_tools",
            "types",
            "type_properties",
            "space_sections",
            "widgets",
        ]);
        check_duplicates(&contributes)?;

        let req_t = table(&root, "requires")?.unwrap_or(&empty);
        let mut r = Section::new("requires", req_t, &mut warnings);
        let requires = Requires {
            packs: r.opt_list("packs")?,
        };
        r.finish(&["packs"]);
        if let Some(bad) = requires.packs.iter().find(|id| !is_kebab(id)) {
            return Err(ManifestError::BadPackId(bad.clone()));
        }

        let manifest = Manifest {
            plugin: PluginInfo {
                id,
                name,
                version,
                sdk,
                tier,
                category,
                summary,
                icon,
                authors,
                license,
                repository,
                default_installed,
            },
            permissions,
            contributes,
            requires,
        };
        Ok((manifest, warnings))
    }

    /// The SDK requirement in plain words, for example `0.2` (no caret).
    pub fn sdk_label(&self) -> String {
        sdk_label(&self.plugin.sdk)
    }
}

/// `^0.2` → `0.2`; other requirements print as written.
pub fn sdk_label(req: &VersionReq) -> String {
    let s = req.to_string();
    s.strip_prefix('^').map(str::to_string).unwrap_or(s)
}

/// True when a plugin built against `sdk` can load in a host whose SDK is `host`.
pub fn is_compatible(sdk: &VersionReq, host: &Version) -> bool {
    sdk.matches(host)
}

/// What the host can prove about where a plugin came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum TierProof {
    /// Compiled into this build from `plugins/`.
    FirstPartyBuild,
    /// Carries a valid marketplace signature (not built yet).
    MarketplaceSigned,
    None,
}

/// The tier the Marketplace shows. Never exceeds the declared tier: `central-verified` needs a
/// first-party build and the reserved id prefix, `marketplace-verified` needs a signature,
/// anything else is Community.
pub fn effective_tier(declared: Tier, id: &str, proof: TierProof) -> Tier {
    let first_party = proof == TierProof::FirstPartyBuild && id.starts_with(FIRST_PARTY_PREFIX);
    match declared {
        Tier::CentralVerified if first_party => Tier::CentralVerified,
        Tier::CentralVerified | Tier::MarketplaceVerified
            if proof == TierProof::MarketplaceSigned =>
        {
            Tier::MarketplaceVerified
        }
        _ => Tier::Community,
    }
}

/// Whether the shell installs a plugin on first run (`ENG.EXT.010.103.COR`). Only a first-party
/// build with the reserved id prefix can ask for it.
pub fn effective_default_installed(declared: bool, id: &str, proof: TierProof) -> bool {
    declared && proof == TierProof::FirstPartyBuild && id.starts_with(FIRST_PARTY_PREFIX)
}

/// The warning for a manifest that asks for a first-run install it may not have.
pub fn default_install_warning(
    declared: bool,
    id: &str,
    proof: TierProof,
) -> Option<ManifestWarning> {
    (declared && !effective_default_installed(declared, id, proof))
        .then_some(ManifestWarning::DefaultInstallNeedsFirstParty)
}

/// Lowercase kebab case: `a-z`, `0-9` and single inner hyphens.
pub fn is_kebab(id: &str) -> bool {
    !id.is_empty()
        && !id.starts_with('-')
        && !id.ends_with('-')
        && !id.contains("--")
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && id.as_bytes()[0].is_ascii_lowercase()
}

fn wrong(key: &str, expected: &'static str) -> ManifestError {
    ManifestError::WrongType {
        key: key.to_string(),
        expected,
    }
}

fn table<'a>(root: &'a toml::Table, key: &str) -> Result<Option<&'a toml::Table>, ManifestError> {
    match root.get(key) {
        None => Ok(None),
        Some(Value::Table(t)) => Ok(Some(t)),
        Some(_) => Err(wrong(key, "a table")),
    }
}

fn check_duplicates(c: &Contributes) -> Result<(), ManifestError> {
    // Seam ids share one namespace; MCP tool names are their own.
    let mut seen = BTreeSet::new();
    for id in c
        .panels
        .iter()
        .chain(&c.commands)
        .chain(&c.topbar_launchers)
        .chain(&c.status_items)
        .chain(&c.channel_pins)
        .chain(&c.settings_pages)
        .chain(&c.widgets)
    {
        if !seen.insert(id.as_str()) {
            return Err(ManifestError::DuplicateContribution(id.clone()));
        }
    }
    let mut tools = BTreeSet::new();
    for name in &c.mcp_tools {
        if !tools.insert(name.as_str()) {
            return Err(ManifestError::DuplicateContribution(name.clone()));
        }
    }
    Ok(())
}

struct Section<'a> {
    name: &'static str,
    table: &'a toml::Table,
    warnings: &'a mut Vec<ManifestWarning>,
}

impl<'a> Section<'a> {
    fn new(
        name: &'static str,
        table: &'a toml::Table,
        warnings: &'a mut Vec<ManifestWarning>,
    ) -> Self {
        Self {
            name,
            table,
            warnings,
        }
    }

    fn full(&self, key: &str) -> String {
        format!("{}.{key}", self.name)
    }

    fn req_str(&mut self, key: &str, full: &'static str) -> Result<String, ManifestError> {
        self.opt_str(key)?.ok_or(ManifestError::Missing(full))
    }

    fn opt_str(&mut self, key: &str) -> Result<Option<String>, ManifestError> {
        match self.table.get(key) {
            None => Ok(None),
            Some(Value::String(s)) => Ok(Some(s.clone())),
            Some(_) => Err(wrong(&self.full(key), "a string")),
        }
    }

    fn opt_bool(&mut self, key: &str) -> Result<bool, ManifestError> {
        match self.table.get(key) {
            None => Ok(false),
            Some(Value::Boolean(b)) => Ok(*b),
            Some(_) => Err(wrong(&self.full(key), "true or false")),
        }
    }

    fn opt_list(&mut self, key: &str) -> Result<Vec<String>, ManifestError> {
        match self.table.get(key) {
            None => Ok(Vec::new()),
            Some(Value::Array(items)) => items
                .iter()
                .map(|v| {
                    v.as_str()
                        .map(str::to_string)
                        .ok_or_else(|| wrong(&self.full(key), "a list of strings"))
                })
                .collect(),
            Some(_) => Err(wrong(&self.full(key), "a list of strings")),
        }
    }

    fn finish(self, known: &[&str]) {
        for key in self.table.keys() {
            if !known.contains(&key.as_str()) {
                self.warnings
                    .push(ManifestWarning::UnknownKey(format!("{}.{key}", self.name)));
            }
        }
    }
}
