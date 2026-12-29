//! Host-side plugin registry (`ENG.EXT.010.201.COR`, MCP routing `ENG.EXT.510.501.COR`).
//!
//! Central's shell builds one [`PluginHost`], registers its compiled-in plugins and asks it
//! for the Marketplace catalog and for each seam's contributions. Every call into a plugin
//! gets a [`PermissionedHost`] that enforces that plugin's `[permissions]`.

use std::collections::BTreeMap;
use std::sync::{Arc, RwLock, Weak};

use semver::Version;

use crate::{
    effective_tier, is_compatible, mcp_slug, sdk_label, Category, ChannelPinItem, Command,
    CommandOutcome, ContributedGrantee, ContributedProperty, ContributedType, Host, HostError,
    Manifest, ObjectQuery, ObjectSnapshot, PanelEvent, PanelView, Plugin, PluginError,
    RegisteredMcpTool, Seam, SettingValue, SettingsPage, SpaceSection, SpaceSectionRow, StatusItem,
    Tier, TierProof, TopbarLauncher, TypeRegistration, FIRST_PARTY_PREFIX,
};

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum RegisterError {
    #[error("a plugin with id `{0}` is already registered")]
    Duplicate(String),
    #[error(
        "`{0}` uses the `central-plugin-` prefix, which is reserved for Central's own plugins"
    )]
    ReservedPrefix(String),
    #[error("`{plugin}` offers {kind} `{item}` that its plugin.toml [contributes] does not list")]
    Undeclared {
        plugin: String,
        kind: &'static str,
        item: String,
    },
    #[error("MCP tool `{0}` is already registered by another plugin")]
    DuplicateMcpTool(String),
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum UseError {
    #[error("no plugin `{0}`")]
    UnknownPlugin(String),
    #[error("`{0}` is not installed")]
    NotInstalled(String),
    #[error("{0}")]
    Incompatible(String),
    #[error("`{plugin}` does not offer {kind} `{item}`")]
    Undeclared {
        plugin: String,
        kind: &'static str,
        item: String,
    },
    #[error(transparent)]
    Plugin(#[from] PluginError),
}

/// One row of the Marketplace Plugins tab.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct CatalogEntry {
    pub id: String,
    pub name: String,
    pub version: String,
    pub summary: String,
    pub icon: String,
    pub declared_tier: Tier,
    /// What the Marketplace shows and sorts by.
    pub tier: Tier,
    pub category: Category,
    /// From `permissions.network`, for "Connects to".
    pub connects_to: Vec<String>,
    pub compatible: bool,
    /// Why it can't be installed, for example "Needs plugin SDK 0.2".
    pub reason: Option<String>,
    pub installed: bool,
    /// Type pack ids from `[requires] packs`, offered before install (`MKT.PCK.210.203.DSK`).
    pub required_packs: Vec<String>,
}

struct Entry {
    plugin: Arc<dyn Plugin>,
    tier: Tier,
    reason: Option<String>,
    installed: bool,
    default_installed: bool,
}

impl Entry {
    fn manifest(&self) -> &Manifest {
        self.plugin.manifest()
    }
}

struct Inner {
    sdk: Version,
    backend: RwLock<Arc<dyn Host>>,
    plugins: RwLock<Vec<Entry>>,
}

/// The registry. Cheap to clone; clones share state.
#[derive(Clone)]
pub struct PluginHost {
    inner: Arc<Inner>,
}

impl PluginHost {
    /// A registry for a host whose SDK is `host_sdk`, with no backend (every vault call fails
    /// with `Unsupported`) until [`PluginHost::set_backend`].
    pub fn new(host_sdk: Version) -> Self {
        Self {
            inner: Arc::new(Inner {
                sdk: host_sdk,
                backend: RwLock::new(Arc::new(NoBackend)),
                plugins: RwLock::new(Vec::new()),
            }),
        }
    }

    /// The shell's own [`Host`]: vault, settings, secrets, UI requests.
    pub fn set_backend(&self, backend: Arc<dyn Host>) {
        *self.inner.backend.write().expect("backend lock") = backend;
    }

    pub fn sdk(&self) -> &Version {
        &self.inner.sdk
    }

    /// Adds a plugin. An incompatible plugin is kept and listed as disabled.
    pub fn register(&self, plugin: Box<dyn Plugin>, proof: TierProof) -> Result<(), RegisterError> {
        let plugin: Arc<dyn Plugin> = Arc::from(plugin);
        let m = plugin.manifest();
        let id = m.plugin.id.clone();
        if id.starts_with(FIRST_PARTY_PREFIX) && proof != TierProof::FirstPartyBuild {
            return Err(RegisterError::ReservedPrefix(id));
        }
        check_declared(plugin.as_ref())?;
        let mut plugins = self.inner.plugins.write().expect("plugins lock");
        if plugins.iter().any(|e| e.manifest().plugin.id == id) {
            return Err(RegisterError::Duplicate(id));
        }
        if let Some(tools) = plugin.mcp_tools() {
            let slug = mcp_slug(&id);
            for tool in tools.list() {
                let qualified = format!("{slug}_{}", tool.name);
                let taken = plugins.iter().any(|e| {
                    e.plugin.mcp_tools().is_some_and(|t| {
                        let s = mcp_slug(&e.manifest().plugin.id);
                        t.list()
                            .iter()
                            .any(|o| format!("{s}_{}", o.name) == qualified)
                    })
                });
                if taken {
                    return Err(RegisterError::DuplicateMcpTool(qualified));
                }
            }
        }
        let reason = (!is_compatible(&m.plugin.sdk, &self.inner.sdk))
            .then(|| format!("Needs plugin SDK {}", sdk_label(&m.plugin.sdk)));
        let tier = effective_tier(m.plugin.tier, &id, proof);
        let default_installed =
            crate::manifest::effective_default_installed(m.plugin.default_installed, &id, proof);
        plugins.push(Entry {
            plugin,
            tier,
            reason,
            installed: false,
            default_installed,
        });
        Ok(())
    }

    /// Every registered plugin, sorted by effective tier, then name A to Z.
    pub fn catalog(&self) -> Vec<CatalogEntry> {
        let plugins = self.inner.plugins.read().expect("plugins lock");
        let mut rows: Vec<CatalogEntry> = plugins
            .iter()
            .map(|e| {
                let p = &e.manifest().plugin;
                CatalogEntry {
                    id: p.id.clone(),
                    name: p.name.clone(),
                    version: p.version.to_string(),
                    summary: p.summary.clone(),
                    icon: p.icon.clone(),
                    declared_tier: p.tier,
                    tier: e.tier,
                    category: p.category,
                    connects_to: e.manifest().permissions.network.clone(),
                    compatible: e.reason.is_none(),
                    reason: e.reason.clone(),
                    installed: e.installed,
                    required_packs: e.manifest().requires.packs.clone(),
                }
            })
            .collect();
        rows.sort_by(|a, b| {
            a.tier
                .rank()
                .cmp(&b.tier.rank())
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
                .then_with(|| a.id.cmp(&b.id))
        });
        rows
    }

    pub fn manifest(&self, id: &str) -> Option<Manifest> {
        self.with_entry(id, |e| e.manifest().clone()).ok()
    }

    pub fn is_installed(&self, id: &str) -> bool {
        self.with_entry(id, |e| e.installed).unwrap_or(false)
    }

    /// Enables a plugin and calls `activate`. Installing twice is a no-op.
    pub fn install(&self, id: &str) -> Result<(), UseError> {
        let plugin = {
            let plugins = self.inner.plugins.read().expect("plugins lock");
            let e = find(&plugins, id)?;
            if let Some(reason) = &e.reason {
                return Err(UseError::Incompatible(reason.clone()));
            }
            if e.installed {
                return Ok(());
            }
            e.plugin.clone()
        };
        let host = self.host_for(id);
        plugin.activate(&host)?;
        self.sync_type_registration(&plugin, &host, true)?;
        self.set_installed(id, true);
        Ok(())
    }

    /// Calls `deactivate` and disables the plugin. Its objects stay.
    pub fn uninstall(&self, id: &str) -> Result<(), UseError> {
        let plugin = {
            let plugins = self.inner.plugins.read().expect("plugins lock");
            let e = find(&plugins, id)?;
            if !e.installed {
                return Ok(());
            }
            e.plugin.clone()
        };
        let host = self.host_for(id);
        self.sync_type_registration(&plugin, &host, false)?;
        plugin.deactivate(&host);
        self.set_installed(id, false);
        Ok(())
    }

    /// Re-applies contributed types after the vault opens (idempotent).
    pub fn refresh_type_registration(&self, id: &str) -> Result<(), UseError> {
        let plugin = self.installed_plugin(id)?;
        let host = self.host_for(id);
        self.sync_type_registration(&plugin, &host, true)
    }

    fn sync_type_registration(
        &self,
        plugin: &Arc<dyn Plugin>,
        host: &PermissionedHost,
        install: bool,
    ) -> Result<(), UseError> {
        let Some(reg) = plugin.type_registration() else {
            return Ok(());
        };
        let id = plugin.manifest().plugin.id.clone();
        if install {
            let types = reg.types();
            let properties = reg.properties();
            host.register_types(&id, &types, &properties)
                .map_err(PluginError::from)?;
        } else {
            let keys: Vec<String> = reg.types().into_iter().map(|t| t.key).collect();
            host.unregister_types(&id, &keys)
                .map_err(PluginError::from)?;
        }
        Ok(())
    }

    /// Installed plugins' Space sidebar sections: `(plugin id, section id, title, rows, summary)`.
    pub fn space_sections(
        &self,
        space_id: &str,
    ) -> Vec<(
        String,
        String,
        String,
        String,
        String,
        String,
        String,
        Vec<SpaceSectionRow>,
    )> {
        let mut out = Vec::new();
        for (id, p) in self.installed() {
            let Some(section) = p.space_section() else {
                continue;
            };
            let allowed = &p.manifest().contributes.space_sections;
            if !allowed.iter().any(|s| s == section.section_id()) {
                continue;
            }
            let host = self.host_for(&id);
            out.push((
                id.clone(),
                section.section_id().to_string(),
                section.title().to_string(),
                section.header_dewey().to_string(),
                section.row_dewey().to_string(),
                section.add_dewey().to_string(),
                section.summary(&host, space_id),
                section.rows(&host, space_id),
            ));
        }
        out
    }

    pub fn space_section_create(
        &self,
        plugin_id: &str,
        space_id: &str,
        title: &str,
    ) -> Result<String, UseError> {
        let p = self.installed_plugin(plugin_id)?;
        let section = p.space_section().ok_or_else(|| UseError::Undeclared {
            plugin: plugin_id.to_string(),
            kind: "space section",
            item: "(any)".to_string(),
        })?;
        declared(&p, "space section", section.section_id(), |m| {
            &m.contributes.space_sections
        })?;
        Ok(section.create(&self.host_for(plugin_id), space_id, title)?)
    }

    pub fn space_section_open(&self, plugin_id: &str, object_id: &str) -> Result<(), UseError> {
        let p = self.installed_plugin(plugin_id)?;
        let section = p.space_section().ok_or_else(|| UseError::Undeclared {
            plugin: plugin_id.to_string(),
            kind: "space section",
            item: "(any)".to_string(),
        })?;
        declared(&p, "space section", section.section_id(), |m| {
            &m.contributes.space_sections
        })?;
        Ok(section.open_row(&self.host_for(plugin_id), object_id)?)
    }

    /// Commands of installed plugins: `(plugin id, command)`.
    pub fn commands(&self) -> Vec<(String, Command)> {
        self.installed()
            .into_iter()
            .flat_map(|(id, p)| {
                p.commands()
                    .map(|c| c.list())
                    .unwrap_or_default()
                    .into_iter()
                    .map(move |c| (id.clone(), c))
            })
            .collect()
    }

    pub fn run_command(
        &self,
        plugin_id: &str,
        command_id: &str,
    ) -> Result<CommandOutcome, UseError> {
        let p = self.installed_plugin(plugin_id)?;
        declared(&p, "command", command_id, |m| &m.contributes.commands)?;
        let commands = p
            .commands()
            .ok_or_else(|| undeclared(plugin_id, "command", command_id))?;
        Ok(commands.run(&self.host_for(plugin_id), command_id)?)
    }

    /// Status items of installed plugins; items not listed in `[contributes]` are dropped.
    pub fn status_items(&self) -> Vec<(String, StatusItem)> {
        let mut out = Vec::new();
        for (id, p) in self.installed() {
            let Some(bar) = p.status_bar() else { continue };
            let allowed = &p.manifest().contributes.status_items;
            for item in bar.items(&self.host_for(&id)) {
                if allowed.contains(&item.id) {
                    out.push((id.clone(), item));
                }
            }
        }
        out
    }

    pub fn topbar_launchers(&self) -> Vec<(String, TopbarLauncher)> {
        let mut out = Vec::new();
        for (id, p) in self.installed() {
            let Some(bar) = p.topbar() else { continue };
            let allowed = &p.manifest().contributes.topbar_launchers;
            for item in bar.launchers(&self.host_for(&id)) {
                if allowed.contains(&item.id) {
                    out.push((id.clone(), item));
                }
            }
        }
        out
    }

    pub fn channel_pins(&self) -> Vec<(String, ChannelPinItem)> {
        let mut out = Vec::new();
        for (id, p) in self.installed() {
            let Some(rail) = p.channel_rail() else {
                continue;
            };
            let allowed = &p.manifest().contributes.channel_pins;
            for item in rail.pins(&self.host_for(&id)) {
                if allowed.contains(&item.id) {
                    out.push((id.clone(), item));
                }
            }
        }
        out
    }

    /// Settings pages of installed plugins: `(plugin id, page id)`, in manifest order.
    pub fn settings_pages(&self) -> Vec<(String, String)> {
        self.installed()
            .into_iter()
            .filter(|(_, p)| p.settings().is_some())
            .flat_map(|(id, p)| {
                p.manifest()
                    .contributes
                    .settings_pages
                    .clone()
                    .into_iter()
                    .map(move |page| (id.clone(), page))
            })
            .collect()
    }

    pub fn settings_page(&self, plugin_id: &str, page_id: &str) -> Result<SettingsPage, UseError> {
        let p = self.installed_plugin(plugin_id)?;
        declared(&p, "settings page", page_id, |m| {
            &m.contributes.settings_pages
        })?;
        let s = p
            .settings()
            .ok_or_else(|| undeclared(plugin_id, "settings page", page_id))?;
        Ok(s.page(&self.host_for(plugin_id), page_id)?)
    }

    pub fn setting_changed(
        &self,
        plugin_id: &str,
        page_id: &str,
        key: &str,
        value: SettingValue,
    ) -> Result<(), UseError> {
        let p = self.installed_plugin(plugin_id)?;
        declared(&p, "settings page", page_id, |m| {
            &m.contributes.settings_pages
        })?;
        let s = p
            .settings()
            .ok_or_else(|| undeclared(plugin_id, "settings page", page_id))?;
        Ok(s.on_change(&self.host_for(plugin_id), page_id, key, value)?)
    }

    pub fn panel_view(&self, plugin_id: &str, panel_id: &str) -> Result<PanelView, UseError> {
        let p = self.installed_plugin(plugin_id)?;
        declared(&p, "panel", panel_id, |m| &m.contributes.panels)?;
        let panels = p
            .panels()
            .ok_or_else(|| undeclared(plugin_id, "panel", panel_id))?;
        Ok(panels.view(&self.host_for(plugin_id), panel_id)?)
    }

    pub fn panel_event(&self, plugin_id: &str, event: PanelEvent) -> Result<(), UseError> {
        let p = self.installed_plugin(plugin_id)?;
        declared(&p, "panel", &event.panel_id, |m| &m.contributes.panels)?;
        let panels = p
            .panels()
            .ok_or_else(|| undeclared(plugin_id, "panel", &event.panel_id))?;
        Ok(panels.on_event(&self.host_for(plugin_id), event)?)
    }

    /// Whether the shell installs this plugin on first run (`ENG.EXT.010.103.COR`). Only a
    /// first-party build can ask for it.
    pub fn default_installed(&self, id: &str) -> bool {
        self.with_entry(id, |e| e.default_installed)
            .unwrap_or(false)
    }

    pub fn widget_view(
        &self,
        plugin_id: &str,
        widget_id: &str,
    ) -> Result<crate::WidgetView, UseError> {
        let p = self.installed_plugin(plugin_id)?;
        declared(&p, "widget", widget_id, |m| &m.contributes.widgets)?;
        let widgets = p
            .widgets()
            .ok_or_else(|| undeclared(plugin_id, "widget", widget_id))?;
        Ok(widgets.view(&self.host_for(plugin_id), widget_id)?)
    }

    pub fn widget_event(&self, plugin_id: &str, event: PanelEvent) -> Result<(), UseError> {
        let p = self.installed_plugin(plugin_id)?;
        declared(&p, "widget", &event.panel_id, |m| &m.contributes.widgets)?;
        let widgets = p
            .widgets()
            .ok_or_else(|| undeclared(plugin_id, "widget", &event.panel_id))?;
        Ok(widgets.on_event(&self.host_for(plugin_id), event)?)
    }

    /// Fire a wake timer for an installed plugin (`ENG.EXT.010.203.COR`).
    pub fn wake(&self, plugin_id: &str, id: &str) -> Result<(), UseError> {
        let p = self.installed_plugin(plugin_id)?;
        Ok(p.on_wake(&self.host_for(plugin_id), id)?)
    }

    /// MCP tools of installed plugins, named `<slug>_<name>`.
    pub fn mcp_tools(&self) -> Vec<RegisteredMcpTool> {
        let mut out = Vec::new();
        for (id, p) in self.installed() {
            let Some(tools) = p.mcp_tools() else { continue };
            let slug = mcp_slug(&id);
            for tool in tools.list() {
                out.push(RegisteredMcpTool::new(
                    format!("{slug}_{}", tool.name),
                    id.clone(),
                    tool,
                ));
            }
        }
        out
    }

    /// Routes an MCP call by qualified name.
    pub fn call_mcp(
        &self,
        qualified: &str,
        args: serde_json::Value,
    ) -> Result<serde_json::Value, UseError> {
        let tool = self
            .mcp_tools()
            .into_iter()
            .find(|t| t.qualified == qualified)
            .ok_or_else(|| UseError::UnknownPlugin(qualified.to_string()))?;
        let p = self.installed_plugin(&tool.plugin_id)?;
        let tools = p
            .mcp_tools()
            .ok_or_else(|| undeclared(&tool.plugin_id, "MCP tool", &tool.tool.name))?;
        Ok(tools.call(&self.host_for(&tool.plugin_id), &tool.tool.name, args)?)
    }

    /// The permission-checked [`Host`] a plugin gets.
    pub fn host_for(&self, plugin_id: &str) -> PermissionedHost {
        let manifest = self.manifest(plugin_id);
        PermissionedHost {
            plugin_id: plugin_id.to_string(),
            permissions: manifest.map(|m| m.permissions).unwrap_or_default(),
            registry: Arc::downgrade(&self.inner),
        }
    }

    fn with_entry<T>(&self, id: &str, f: impl FnOnce(&Entry) -> T) -> Result<T, UseError> {
        let plugins = self.inner.plugins.read().expect("plugins lock");
        find(&plugins, id).map(f)
    }

    fn set_installed(&self, id: &str, on: bool) {
        let mut plugins = self.inner.plugins.write().expect("plugins lock");
        if let Some(e) = plugins.iter_mut().find(|e| e.manifest().plugin.id == id) {
            e.installed = on;
        }
    }

    fn installed(&self) -> Vec<(String, Arc<dyn Plugin>)> {
        let plugins = self.inner.plugins.read().expect("plugins lock");
        plugins
            .iter()
            .filter(|e| e.installed)
            .map(|e| (e.manifest().plugin.id.clone(), e.plugin.clone()))
            .collect()
    }

    fn installed_plugin(&self, id: &str) -> Result<Arc<dyn Plugin>, UseError> {
        let plugins = self.inner.plugins.read().expect("plugins lock");
        let e = find(&plugins, id)?;
        if !e.installed {
            return Err(UseError::NotInstalled(id.to_string()));
        }
        Ok(e.plugin.clone())
    }
}

fn find<'a>(plugins: &'a [Entry], id: &str) -> Result<&'a Entry, UseError> {
    plugins
        .iter()
        .find(|e| e.manifest().plugin.id == id)
        .ok_or_else(|| UseError::UnknownPlugin(id.to_string()))
}

fn undeclared(plugin: &str, kind: &'static str, item: &str) -> UseError {
    UseError::Undeclared {
        plugin: plugin.to_string(),
        kind,
        item: item.to_string(),
    }
}

fn declared(
    p: &Arc<dyn Plugin>,
    kind: &'static str,
    item: &str,
    list: impl Fn(&Manifest) -> &Vec<String>,
) -> Result<(), UseError> {
    if list(p.manifest()).iter().any(|i| i == item) {
        Ok(())
    } else {
        Err(undeclared(&p.manifest().plugin.id, kind, item))
    }
}

/// Register-time check: listed commands and MCP tools must be declared, and a plugin may not
/// fill a seam its manifest declares nothing for. Panels, status items and settings pages are
/// checked again on every call.
fn check_declared(plugin: &dyn Plugin) -> Result<(), RegisterError> {
    let m = plugin.manifest();
    let id = &m.plugin.id;
    let err = |kind: &'static str, item: &str| RegisterError::Undeclared {
        plugin: id.clone(),
        kind,
        item: item.to_string(),
    };
    if let Some(c) = plugin.commands() {
        for cmd in c.list() {
            if !m.contributes.commands.contains(&cmd.id) {
                return Err(err("command", &cmd.id));
            }
        }
    }
    if let Some(t) = plugin.mcp_tools() {
        for tool in t.list() {
            if !m.contributes.mcp_tools.contains(&tool.name) {
                return Err(err("MCP tool", &tool.name));
            }
        }
    }
    if plugin.panels().is_some() && m.contributes.panels.is_empty() {
        return Err(err("panel", "(any)"));
    }
    if plugin.status_bar().is_some() && m.contributes.status_items.is_empty() {
        return Err(err("status item", "(any)"));
    }
    if plugin.settings().is_some() && m.contributes.settings_pages.is_empty() {
        return Err(err("settings page", "(any)"));
    }
    if plugin.topbar().is_some() && m.contributes.topbar_launchers.is_empty() {
        return Err(err("topbar launcher", "(any)"));
    }
    if plugin.channel_rail().is_some() && m.contributes.channel_pins.is_empty() {
        return Err(err("channel pin", "(any)"));
    }
    if let Some(reg) = plugin.type_registration() {
        for ty in reg.types() {
            if !m.contributes.types.contains(&ty.key) {
                return Err(err("type", &ty.key));
            }
        }
        for prop in reg.properties() {
            if !m.contributes.type_properties.contains(&prop.key) {
                return Err(err("type property", &prop.key));
            }
        }
    }
    if plugin.widgets().is_some() && m.contributes.widgets.is_empty() {
        return Err(err("widget", "widgets"));
    }
    if plugin.space_section().is_some() && m.contributes.space_sections.is_empty() {
        return Err(err("space section", "(any)"));
    }
    if let Some(section) = plugin.space_section() {
        if !m
            .contributes
            .space_sections
            .contains(&section.section_id().to_string())
        {
            return Err(err("space section", section.section_id()));
        }
    }
    Ok(())
}

/// The [`Host`] one plugin sees: the shell's backend behind that plugin's permissions.
/// Setting, secret and panel ids are qualified as `<plugin-id>/<id>` before they reach the
/// backend, so plugins can't read each other's settings.
pub struct PermissionedHost {
    plugin_id: String,
    permissions: crate::Permissions,
    registry: Weak<Inner>,
}

impl PermissionedHost {
    fn inner(&self) -> Result<Arc<Inner>, HostError> {
        self.registry
            .upgrade()
            .ok_or_else(|| HostError::Backend("Central is shutting down".into()))
    }

    fn backend(&self) -> Result<Arc<dyn Host>, HostError> {
        Ok(self.inner()?.backend.read().expect("backend lock").clone())
    }

    fn qualify(&self, key: &str) -> String {
        format!("{}/{key}", self.plugin_id)
    }

    fn denied(&self, what: &str) -> HostError {
        HostError::NotPermitted(format!("{} {what}", self.plugin_id))
    }

    fn may_write(&self, type_key: &str) -> Result<(), HostError> {
        if type_allowed(&self.permissions.write_types, type_key) {
            Ok(())
        } else {
            Err(self.denied(&format!("may not write `{type_key}` objects")))
        }
    }
}

/// `agent` in `plugin.toml` matches `system/agent` objects at runtime.
fn type_allowed(allowed: &[String], type_key: &str) -> bool {
    let short = type_key.rsplit('/').next().unwrap_or(type_key);
    allowed.iter().any(|t| t == type_key || t == short)
}

impl Host for PermissionedHost {
    fn query(&self, q: &ObjectQuery) -> Result<Vec<ObjectSnapshot>, HostError> {
        let read = &self.permissions.read_types;
        if read.is_empty() {
            return Ok(Vec::new());
        }
        // A range query needs a type the plugin may read (`ENG.EXT.010.203.COR`).
        if !q.ranges.is_empty() {
            match &q.type_key {
                Some(t) if type_allowed(read, t) => {}
                _ => return Err(self.denied("may run a range query only on a type it may read")),
            }
        }
        if let Some(t) = &q.type_key {
            if !type_allowed(read, t) {
                return Ok(Vec::new());
            }
        }
        let rows = self.backend()?.query_for_plugin(&self.plugin_id, q)?;
        Ok(rows
            .into_iter()
            .filter(|o| type_allowed(read, &o.type_key))
            .collect())
    }

    fn create_object(
        &self,
        space_id: &str,
        type_key: &str,
        props: BTreeMap<String, serde_json::Value>,
    ) -> Result<String, HostError> {
        self.may_write(type_key)?;
        self.backend()?.create_object(space_id, type_key, props)
    }

    fn update_properties(
        &self,
        object_id: &str,
        props: BTreeMap<String, serde_json::Value>,
    ) -> Result<(), HostError> {
        let backend = self.backend()?;
        let type_key = backend
            .object_type_for_plugin(&self.plugin_id, object_id)?
            .ok_or_else(|| HostError::NotFound(object_id.to_string()))?;
        self.may_write(&type_key)?;
        backend.update_properties(object_id, props)
    }

    fn move_to_bin(&self, object_id: &str) -> Result<(), HostError> {
        let backend = self.backend()?;
        let type_key = backend
            .object_type_for_plugin(&self.plugin_id, object_id)?
            .ok_or_else(|| HostError::NotFound(object_id.to_string()))?;
        self.may_write(&type_key)?;
        backend.move_to_bin(object_id)
    }

    fn object_type(&self, object_id: &str) -> Result<Option<String>, HostError> {
        let backend = self.backend()?;
        let t = backend.object_type_for_plugin(&self.plugin_id, object_id)?;
        Ok(t.filter(|t| {
            type_allowed(&self.permissions.read_types, t)
                || type_allowed(&self.permissions.write_types, t)
        }))
    }

    fn setting(&self, key: &str) -> Option<SettingValue> {
        let backend = self.backend().ok()?;
        let qualified = if key.starts_with("central/") {
            key.to_string()
        } else {
            self.qualify(key)
        };
        backend.setting(&qualified)
    }

    fn secret(&self, key: &str) -> Result<Option<String>, HostError> {
        if !self.permissions.secrets {
            return Err(self.denied("may not read secrets"));
        }
        self.backend()?.secret(&self.qualify(key))
    }

    fn set_secret(&self, key: &str, value: &str) -> Result<(), HostError> {
        if !self.permissions.secrets {
            return Err(self.denied("may not store secrets"));
        }
        self.backend()?.set_secret(&self.qualify(key), value)
    }

    fn refresh(&self, seam: Seam) {
        let seam = match seam {
            Seam::Panel(p) => Seam::Panel(self.qualify(&p)),
            Seam::Settings(p) => Seam::Settings(self.qualify(&p)),
            other => other,
        };
        if let Ok(b) = self.backend() {
            b.refresh(seam);
        }
    }

    fn open_panel(&self, panel_id: &str) {
        if let Ok(b) = self.backend() {
            b.open_panel(&self.qualify(panel_id));
        }
    }

    fn wake_at(&self, id: &str, at_ms: i64) -> Result<(), HostError> {
        self.backend()?.wake_at(&self.qualify(id), at_ms)
    }

    fn cancel_wake(&self, id: &str) -> Result<(), HostError> {
        self.backend()?.cancel_wake(&self.qualify(id))
    }

    fn notify(&self, notice: crate::Notice) -> Result<(), HostError> {
        if !self.permissions.notify {
            return Err(self.denied("may not show notices"));
        }
        self.backend()?.notify(notice)
    }

    fn set_setting(&self, key: &str, value: crate::SettingValue) -> Result<(), HostError> {
        if key.starts_with("secret.") {
            return Err(self.denied("may not store secrets as settings; use set_secret"));
        }
        self.backend()?.set_setting(&self.qualify(key), value)
    }

    fn mcp_catalog(&self) -> Result<Vec<RegisteredMcpTool>, HostError> {
        if !self.permissions.serve_mcp {
            return Err(self.denied("may not read the MCP catalog"));
        }
        Ok(PluginHost {
            inner: self.inner()?,
        }
        .mcp_tools())
    }

    fn call_mcp(
        &self,
        qualified: &str,
        args: serde_json::Value,
    ) -> Result<serde_json::Value, HostError> {
        if !self.permissions.serve_mcp {
            return Err(self.denied("may not call MCP tools"));
        }
        PluginHost {
            inner: self.inner()?,
        }
        .call_mcp(qualified, args)
        .map_err(|e| HostError::Backend(e.to_string()))
    }

    fn ensure_contributed_grantee(&self, grantee: ContributedGrantee) -> Result<(), HostError> {
        self.backend()?
            .ensure_contributed_grantee_for_plugin(&self.plugin_id, grantee)
    }

    fn contributed_grantee_enabled(&self, key: &str) -> Result<bool, HostError> {
        self.backend()?.contributed_grantee_enabled(key)
    }

    fn register_types(
        &self,
        plugin_id: &str,
        types: &[ContributedType],
        properties: &[ContributedProperty],
    ) -> Result<(), HostError> {
        if plugin_id != self.plugin_id {
            return Err(self.denied("plugin id mismatch"));
        }
        let inner = self.inner()?;
        let manifest = inner.plugins.read().expect("plugins lock");
        let m = find(&manifest, &self.plugin_id).map(|e| e.manifest()).ok();
        if let Some(m) = m {
            for ty in types {
                if !m.contributes.types.contains(&ty.key) {
                    return Err(self.denied(&format!("undeclared type `{}`", ty.key)));
                }
            }
            for prop in properties {
                if !m.contributes.type_properties.contains(&prop.key) {
                    return Err(self.denied(&format!("undeclared type property `{}`", prop.key)));
                }
            }
        }
        self.backend()?
            .register_types(&self.plugin_id, types, properties)
    }

    fn unregister_types(&self, plugin_id: &str, type_keys: &[String]) -> Result<(), HostError> {
        if plugin_id != self.plugin_id {
            return Err(self.denied("plugin id mismatch"));
        }
        self.backend()?.unregister_types(&self.plugin_id, type_keys)
    }
}

/// Backend used before the shell sets one.
struct NoBackend;

impl Host for NoBackend {
    fn query(&self, _q: &ObjectQuery) -> Result<Vec<ObjectSnapshot>, HostError> {
        Err(HostError::Unsupported)
    }
    fn create_object(
        &self,
        _: &str,
        _: &str,
        _: BTreeMap<String, serde_json::Value>,
    ) -> Result<String, HostError> {
        Err(HostError::Unsupported)
    }
    fn update_properties(
        &self,
        _: &str,
        _: BTreeMap<String, serde_json::Value>,
    ) -> Result<(), HostError> {
        Err(HostError::Unsupported)
    }
    fn setting(&self, _key: &str) -> Option<SettingValue> {
        None
    }
    fn secret(&self, _key: &str) -> Result<Option<String>, HostError> {
        Err(HostError::Unsupported)
    }
    fn set_secret(&self, _key: &str, _value: &str) -> Result<(), HostError> {
        Err(HostError::Unsupported)
    }
    fn refresh(&self, _seam: Seam) {}
    fn open_panel(&self, _panel_id: &str) {}
    fn mcp_catalog(&self) -> Result<Vec<RegisteredMcpTool>, HostError> {
        Err(HostError::Unsupported)
    }
    fn call_mcp(&self, _: &str, _: serde_json::Value) -> Result<serde_json::Value, HostError> {
        Err(HostError::Unsupported)
    }
    fn contributed_grantee_enabled(&self, _: &str) -> Result<bool, HostError> {
        Err(HostError::Unsupported)
    }
}
