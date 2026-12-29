//! The seams a plugin can fill and the [`Host`] it talks to (`ENG.EXT.010.201.COR`).
//!
//! Everything here is plain serde data, so the same API works for plugins compiled into
//! Central today and Wasm plugins later. Central renders every descriptor with its own
//! components; a plugin never draws UI itself.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::local_runtime::ContributedLocalRuntime;
use crate::Manifest;

/// What every plugin implements. Each seam is optional and `None` by default.
pub trait Plugin: Send + Sync {
    fn manifest(&self) -> &Manifest;
    /// Called when the plugin is installed (enabled) and at each start while installed.
    fn activate(&self, _host: &dyn Host) -> Result<(), PluginError> {
        Ok(())
    }
    /// Called on uninstall. Objects the plugin made stay.
    fn deactivate(&self, _host: &dyn Host) {}
    fn panels(&self) -> Option<&dyn Panels> {
        None
    }
    fn commands(&self) -> Option<&dyn Commands> {
        None
    }
    fn status_bar(&self) -> Option<&dyn StatusBar> {
        None
    }
    fn settings(&self) -> Option<&dyn Settings> {
        None
    }
    fn mcp_tools(&self) -> Option<&dyn McpTools> {
        None
    }
    fn topbar(&self) -> Option<&dyn Topbar> {
        None
    }
    fn channel_rail(&self) -> Option<&dyn ChannelRail> {
        None
    }
    /// Optional loopback model runtime (CNTRL-F-014).
    fn contributed_local_runtime(&self) -> Option<&dyn ContributedLocalRuntime> {
        None
    }
    /// Registers object types and library properties (`AGT.RUN.110.201.COR`).
    fn type_registration(&self) -> Option<&dyn TypeRegistration> {
        None
    }
    /// One block in the Space sidebar widgets rail (`SHL.RAL.210.*`).
    fn space_section(&self) -> Option<&dyn SpaceSection> {
        None
    }
    /// Widgets on the canvas or in a header bar (`ENG.EXT.010.202.COR`).
    fn widgets(&self) -> Option<&dyn Widgets> {
        None
    }
    /// A wake timer from [`Host::wake_at`] fired (`ENG.EXT.010.203.COR`).
    fn on_wake(&self, _host: &dyn Host, _id: &str) -> Result<(), PluginError> {
        Ok(())
    }
}

/// Plugin-contributed type library entries (`AGT.RUN.110.201.COR`).
pub trait TypeRegistration: Send + Sync {
    fn types(&self) -> Vec<ContributedType>;
    fn properties(&self) -> Vec<ContributedProperty>;
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ContributedType {
    pub key: String,
    pub name: String,
    pub plural: String,
    pub icon: String,
    pub layout: String,
    pub property_keys: Vec<String>,
    pub opens_panel: Option<String>,
}

impl ContributedType {
    pub fn new(
        key: impl Into<String>,
        name: impl Into<String>,
        plural: impl Into<String>,
        icon: impl Into<String>,
        layout: impl Into<String>,
    ) -> Self {
        Self {
            key: key.into(),
            name: name.into(),
            plural: plural.into(),
            icon: icon.into(),
            layout: layout.into(),
            property_keys: Vec::new(),
            opens_panel: None,
        }
    }

    pub fn with_property_keys(mut self, keys: Vec<String>) -> Self {
        self.property_keys = keys;
        self
    }

    pub fn with_opens_panel(mut self, panel: impl Into<String>) -> Self {
        self.opens_panel = Some(panel.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ContributedProperty {
    pub key: String,
    pub name: String,
    pub format: String,
    pub options: Vec<String>,
    pub default: Option<serde_json::Value>,
    pub description: String,
    /// Stored as a private property, so core strips it for grantees that may not see
    /// private properties (#218 decision 3; #141 Tool calls and Approvals).
    #[serde(default)]
    pub private: bool,
}

impl ContributedProperty {
    pub fn new(key: impl Into<String>, name: impl Into<String>, format: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            name: name.into(),
            format: format.into(),
            options: Vec::new(),
            default: None,
            description: String::new(),
            private: false,
        }
    }

    /// Mark the property private (stored in `private_properties`).
    pub fn with_private(mut self) -> Self {
        self.private = true;
        self
    }

    pub fn with_options(mut self, options: Vec<String>) -> Self {
        self.options = options;
        self
    }

    pub fn with_default(mut self, value: serde_json::Value) -> Self {
        self.default = Some(value);
        self
    }

    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }
}

/// Space sidebar section from a plugin (`SHL.RAL.210.001.DSK` and kin).
pub trait SpaceSection: Send + Sync {
    fn section_id(&self) -> &str;
    fn title(&self) -> &str;
    fn header_dewey(&self) -> &str;
    fn row_dewey(&self) -> &str;
    fn add_dewey(&self) -> &str;
    fn rows(&self, host: &dyn Host, space_id: &str) -> Vec<SpaceSectionRow>;
    fn summary(&self, host: &dyn Host, space_id: &str) -> String;
    fn create(&self, host: &dyn Host, space_id: &str, title: &str) -> Result<String, PluginError>;
    fn open_row(&self, host: &dyn Host, object_id: &str) -> Result<(), PluginError>;
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SpaceSectionRow {
    pub object_id: String,
    pub title: String,
    pub detail: String,
}

impl SpaceSectionRow {
    pub fn new(
        object_id: impl Into<String>,
        title: impl Into<String>,
        detail: impl Into<String>,
    ) -> Self {
        Self {
            object_id: object_id.into(),
            title: title.into(),
            detail: detail.into(),
        }
    }
}

/// Top bar launcher buttons (`SHL.ENT.120.101.DSK`).
pub trait Topbar: Send + Sync {
    fn launchers(&self, host: &dyn Host) -> Vec<TopbarLauncher>;
}

/// Channel rail pin below the command center (`SHL.DOK.120.201.DSK`).
pub trait ChannelRail: Send + Sync {
    fn pins(&self, host: &dyn Host) -> Vec<ChannelPinItem>;
}

/// Canvas (Zone 4) panels.
pub trait Panels: Send + Sync {
    fn view(&self, host: &dyn Host, panel_id: &str) -> Result<PanelView, PluginError>;
    fn on_event(&self, host: &dyn Host, event: PanelEvent) -> Result<(), PluginError>;
}

/// Commands listed in Ctrl+K.
pub trait Commands: Send + Sync {
    fn list(&self) -> Vec<Command>;
    fn run(&self, host: &dyn Host, id: &str) -> Result<CommandOutcome, PluginError>;
}

/// Items in the status bar.
pub trait StatusBar: Send + Sync {
    fn items(&self, host: &dyn Host) -> Vec<StatusItem>;
}

/// Pages under Settings › Plugins.
pub trait Settings: Send + Sync {
    fn page(&self, host: &dyn Host, page_id: &str) -> Result<SettingsPage, PluginError>;
    fn on_change(
        &self,
        host: &dyn Host,
        page_id: &str,
        key: &str,
        value: SettingValue,
    ) -> Result<(), PluginError>;
}

/// Tools the plugin exposes to agents over MCP. The host lists them as `<slug>_<name>`.
pub trait McpTools: Send + Sync {
    fn list(&self) -> Vec<McpTool>;
    fn call(
        &self,
        host: &dyn Host,
        name: &str,
        args: serde_json::Value,
    ) -> Result<serde_json::Value, PluginError>;
}

/// What a plugin may ask of Central. The shell implements it; with the `host` feature the SDK
/// wraps it in a permission check per plugin. Setting, secret and panel ids reach the shell
/// qualified as `<plugin-id>/<id>`.
pub trait Host: Send + Sync {
    fn query(&self, q: &ObjectQuery) -> Result<Vec<ObjectSnapshot>, HostError>;
    fn create_object(
        &self,
        space_id: &str,
        type_key: &str,
        props: BTreeMap<String, serde_json::Value>,
    ) -> Result<String, HostError>;
    fn update_properties(
        &self,
        object_id: &str,
        props: BTreeMap<String, serde_json::Value>,
    ) -> Result<(), HostError>;
    /// Type key of an object, used for write checks. Hosts that can't tell return `Unsupported`.
    fn object_type(&self, _object_id: &str) -> Result<Option<String>, HostError> {
        Err(HostError::Unsupported)
    }
    /// Move an object to the bin, checked like [`Self::update_properties`]
    /// (`ENG.EXT.010.402.COR`). Used by the AI plugin's run Undo (#141).
    /// Hosts that can't bin return `Unsupported`.
    fn move_to_bin(&self, object_id: &str) -> Result<(), HostError> {
        let _ = object_id;
        Err(HostError::Unsupported)
    }
    fn setting(&self, key: &str) -> Option<SettingValue>;
    fn secret(&self, key: &str) -> Result<Option<String>, HostError>;
    fn set_secret(&self, key: &str, value: &str) -> Result<(), HostError>;
    /// Ask Central to read a seam again.
    fn refresh(&self, seam: Seam);
    fn open_panel(&self, panel_id: &str);
    /// MCP tools of every installed plugin. Needs `serve_mcp = true`.
    fn mcp_catalog(&self) -> Result<Vec<RegisteredMcpTool>, HostError>;
    /// Call another plugin's MCP tool by its qualified name. Needs `serve_mcp = true`.
    fn call_mcp(
        &self,
        qualified: &str,
        args: serde_json::Value,
    ) -> Result<serde_json::Value, HostError>;

    /// Object reads for an installed plugin, scoped to that plugin's grantee in
    /// the access ledger (`ENG.EXT.010.402.COR`). Defaults to [`Self::query`] on
    /// test backends that don't model grants.
    fn query_for_plugin(
        &self,
        plugin_id: &str,
        q: &ObjectQuery,
    ) -> Result<Vec<ObjectSnapshot>, HostError> {
        let _ = plugin_id;
        self.query(q)
    }

    /// Type lookup for a plugin-scoped object read (`ENG.EXT.010.402.COR`).
    fn object_type_for_plugin(
        &self,
        plugin_id: &str,
        object_id: &str,
    ) -> Result<Option<String>, HostError> {
        let _ = plugin_id;
        self.object_type(object_id)
    }

    /// Register a contributed grantee on the Privacy & sharing ledger (#218).
    fn ensure_contributed_grantee(&self, grantee: ContributedGrantee) -> Result<(), HostError> {
        let _ = grantee;
        Ok(())
    }

    /// Whether the grantee still has an active ledger grant (defaults to enabled).
    fn contributed_grantee_enabled(&self, key: &str) -> Result<bool, HostError> {
        let _ = key;
        Ok(true)
    }

    /// Shell backend: register a plugin-contributed grantee (`plugin_id` from the permissioned host).
    fn ensure_contributed_grantee_for_plugin(
        &self,
        plugin_id: &str,
        grantee: ContributedGrantee,
    ) -> Result<(), HostError> {
        let _ = (plugin_id, grantee);
        Ok(())
    }

    /// Install or restore contributed types and properties in every Space (`ENG.VLT.230.204.COR`).
    fn register_types(
        &self,
        plugin_id: &str,
        types: &[ContributedType],
        properties: &[ContributedProperty],
    ) -> Result<(), HostError> {
        let _ = (plugin_id, types, properties);
        Err(HostError::Unsupported)
    }

    /// Hide types and properties this plugin registered; stored values stay.
    fn unregister_types(&self, plugin_id: &str, type_keys: &[String]) -> Result<(), HostError> {
        let _ = (plugin_id, type_keys);
        Err(HostError::Unsupported)
    }

    /// Ask Central to fire [`Plugin::on_wake`] with `id` at `at_ms` (Unix ms). Setting an id
    /// again moves its timer (`ENG.EXT.010.203.COR`). Hosts without timers return `Unsupported`.
    fn wake_at(&self, id: &str, at_ms: i64) -> Result<(), HostError> {
        let _ = (id, at_ms);
        Err(HostError::Unsupported)
    }

    /// Cancel a wake timer. A missing id is not an error.
    fn cancel_wake(&self, id: &str) -> Result<(), HostError> {
        let _ = id;
        Err(HostError::Unsupported)
    }

    /// Show a notice. Needs `notify = true` in `[permissions]`.
    fn notify(&self, notice: Notice) -> Result<(), HostError> {
        let _ = notice;
        Err(HostError::Unsupported)
    }

    /// Save one of the plugin's own non-secret settings. Keys starting `secret.` are refused;
    /// use [`Self::set_secret`] for those.
    fn set_setting(&self, key: &str, value: SettingValue) -> Result<(), HostError> {
        let _ = (key, value);
        Err(HostError::Unsupported)
    }
}

/// A grantee row a plugin contributes to Privacy & sharing (`ENG.EXT.010.402.COR`, #218).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ContributedGrantee {
    pub key: String,
    pub label: String,
    /// `local`, `private-remote`, or `public-remote`.
    pub tier: String,
}

impl ContributedGrantee {
    pub fn new(key: impl Into<String>, label: impl Into<String>, tier: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            tier: tier.into(),
        }
    }
}

/// A seam to re-read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Seam {
    Panel(String),
    StatusBar,
    Commands,
    Settings(String),
    Topbar,
    ChannelRail,
    SpaceSection(String),
    Widget(String),
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Serialize, Deserialize)]
#[non_exhaustive]
pub enum HostError {
    #[error("not permitted: {0}")]
    NotPermitted(String),
    #[error("not found: {0}")]
    NotFound(String),
    #[error("this host does not support that")]
    Unsupported,
    #[error("{0}")]
    Backend(String),
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Serialize, Deserialize)]
#[non_exhaustive]
pub enum PluginError {
    #[error("{0}")]
    Message(String),
    #[error("unknown id `{0}`")]
    UnknownId(String),
    #[error(transparent)]
    Host(#[from] HostError),
}

impl PluginError {
    pub fn msg(text: impl Into<String>) -> Self {
        PluginError::Message(text.into())
    }
}

// ---- Panels ---------------------------------------------------------------------------------

/// One panel: a title and a flat list of nodes (no nesting; Slint renders it with one `for`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PanelView {
    pub title: String,
    pub nodes: Vec<ViewNode>,
}

impl PanelView {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            nodes: Vec::new(),
        }
    }
    pub fn node(mut self, id: impl Into<String>, kind: NodeKind) -> Self {
        self.nodes.push(ViewNode::new(id, kind));
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ViewNode {
    pub id: String,
    pub kind: NodeKind,
}

impl ViewNode {
    pub fn new(id: impl Into<String>, kind: NodeKind) -> Self {
        Self {
            id: id.into(),
            kind,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
#[non_exhaustive]
pub enum NodeKind {
    Heading {
        text: String,
    },
    Text {
        text: String,
    },
    Row {
        icon: String,
        title: String,
        subtitle: String,
        trailing: String,
    },
    Button {
        label: String,
        primary: bool,
    },
    TextInput {
        placeholder: String,
        value: String,
    },
    Toggle {
        label: String,
        on: bool,
    },
    Select {
        label: String,
        options: Vec<String>,
        value: String,
    },
    Divider,
    Message {
        author: String,
        text: String,
    },
    /// A countdown bar for the current task (`ENG.EXT.010.202.COR`).
    Countdown {
        ends_at_ms: i64,
        total_ms: i64,
        paused_left_ms: Option<i64>,
        tone: Tone,
    },
    /// An icon-only button.
    IconButton {
        icon: String,
        label: String,
    },
    /// A list of rows; `reorderable` lets the user drag them (`Reordered` event).
    Rows {
        rows: Vec<RowItem>,
        reorderable: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PanelEvent {
    pub panel_id: String,
    pub node_id: String,
    pub kind: EventKind,
}

impl PanelEvent {
    pub fn new(panel_id: impl Into<String>, node_id: impl Into<String>, kind: EventKind) -> Self {
        Self {
            panel_id: panel_id.into(),
            node_id: node_id.into(),
            kind,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum EventKind {
    Pressed,
    Submitted(String),
    Toggled(bool),
    Selected(String),
    /// Row ids in their new order.
    Reordered(Vec<String>),
    /// A row's menu item was picked.
    MenuPicked {
        row: String,
        item: String,
    },
}

// ---- Commands and status bar ----------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Command {
    pub id: String,
    pub title: String,
    /// Material Symbols glyph name for the shell icon picker.
    pub icon: String,
}

impl Command {
    pub fn new(id: impl Into<String>, title: impl Into<String>, icon: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            icon: icon.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum CommandOutcome {
    Done,
    Status(String),
    OpenPanel(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StatusItem {
    pub id: String,
    /// Dewey `accessible-label`; when empty the shell uses [`Self::id`].
    pub dewey: String,
    pub text: String,
    pub icon: String,
    pub tone: Tone,
    /// Command run on click.
    pub command: Option<String>,
}

impl StatusItem {
    pub fn new(id: impl Into<String>, text: impl Into<String>, icon: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            dewey: String::new(),
            text: text.into(),
            icon: icon.into(),
            tone: Tone::Neutral,
            command: None,
        }
    }
    pub fn dewey(mut self, code: impl Into<String>) -> Self {
        self.dewey = code.into();
        self
    }
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
    pub fn on_click(mut self, command: impl Into<String>) -> Self {
        self.command = Some(command.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TopbarLauncher {
    pub id: String,
    pub label: String,
    pub icon: String,
    pub dewey: String,
    pub command: String,
    pub shortcut: Option<String>,
    pub checkable: bool,
    pub checked: bool,
}

impl TopbarLauncher {
    pub fn new(
        id: impl Into<String>,
        label: impl Into<String>,
        icon: impl Into<String>,
        dewey: impl Into<String>,
        command: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: icon.into(),
            dewey: dewey.into(),
            command: command.into(),
            shortcut: None,
            checkable: false,
            checked: false,
        }
    }
    pub fn shortcut(mut self, keys: impl Into<String>) -> Self {
        self.shortcut = Some(keys.into());
        self
    }
    pub fn toggle(mut self, checked: bool) -> Self {
        self.checkable = true;
        self.checked = checked;
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChannelPinItem {
    pub id: String,
    pub dewey: String,
    pub pin_key: String,
    pub label: String,
    pub icon: String,
    pub selected: bool,
}

impl ChannelPinItem {
    pub fn new(
        id: impl Into<String>,
        dewey: impl Into<String>,
        pin_key: impl Into<String>,
        label: impl Into<String>,
        icon: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            dewey: dewey.into(),
            pin_key: pin_key.into(),
            label: label.into(),
            icon: icon.into(),
            selected: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[non_exhaustive]
pub enum Tone {
    Neutral,
    Positive,
    Attention,
    Negative,
}

impl Tone {
    pub fn key(&self) -> &'static str {
        match self {
            Tone::Neutral => "neutral",
            Tone::Positive => "positive",
            Tone::Attention => "attention",
            Tone::Negative => "negative",
        }
    }
}

// ---- Settings -------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SettingsPage {
    pub id: String,
    pub title: String,
    pub fields: Vec<SettingField>,
}

impl SettingsPage {
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            fields: Vec::new(),
        }
    }
    pub fn field(mut self, field: SettingField) -> Self {
        self.fields.push(field);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SettingField {
    pub key: String,
    pub label: String,
    pub help: String,
    pub kind: FieldKind,
    pub value: SettingValue,
}

impl SettingField {
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        kind: FieldKind,
        value: SettingValue,
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            help: String::new(),
            kind,
            value,
        }
    }
    pub fn help(mut self, help: impl Into<String>) -> Self {
        self.help = help.into();
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
#[non_exhaustive]
pub enum FieldKind {
    Toggle,
    Text,
    Number,
    Select {
        options: Vec<String>,
    },
    /// Stored sealed in the vault; never shown, only "Set" or "Not set".
    Secret,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum SettingValue {
    Bool(bool),
    Number(f64),
    Text(String),
    Secret { set: bool },
}

// ---- MCP ------------------------------------------------------------------------------------

/// What a tool does to the world. The policy gate (#141) decides on this.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum EffectClass {
    /// Reads Central data.
    Read,
    /// Changes Central data (inside Central).
    Write,
    /// Leaves Central: mail, HTTP, outside MCP.
    Outside,
    /// Deletes outside Central.
    OutsideDelete,
    /// Spends or moves money.
    Money,
}

impl EffectClass {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Write => "write",
            Self::Outside => "outside",
            Self::OutsideDelete => "outside_delete",
            Self::Money => "money",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "read" => Some(Self::Read),
            "write" => Some(Self::Write),
            "outside" => Some(Self::Outside),
            "outside_delete" => Some(Self::OutsideDelete),
            "money" => Some(Self::Money),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct McpTool {
    pub name: String,
    pub title: String,
    pub description: String,
    /// JSON Schema of the arguments.
    pub input_schema: serde_json::Value,
    /// `None` is gated as [`EffectClass::Outside`].
    #[serde(default)]
    pub effect: Option<EffectClass>,
}

impl McpTool {
    pub fn new(
        name: impl Into<String>,
        title: impl Into<String>,
        description: impl Into<String>,
        input_schema: serde_json::Value,
    ) -> Self {
        Self {
            name: name.into(),
            title: title.into(),
            description: description.into(),
            input_schema,
            effect: None,
        }
    }

    pub fn with_effect(mut self, effect: EffectClass) -> Self {
        self.effect = Some(effect);
        self
    }

    pub fn effective_effect(&self) -> EffectClass {
        self.effect.unwrap_or(EffectClass::Outside)
    }
}

/// An MCP tool as the host lists it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RegisteredMcpTool {
    /// `<slug>_<name>`, for example `hello_greet`.
    pub qualified: String,
    pub plugin_id: String,
    pub tool: McpTool,
}

impl RegisteredMcpTool {
    pub fn new(qualified: impl Into<String>, plugin_id: impl Into<String>, tool: McpTool) -> Self {
        Self {
            qualified: qualified.into(),
            plugin_id: plugin_id.into(),
            tool,
        }
    }
}

/// `central-plugin-time-tracker` → `time_tracker`; other ids keep their whole name.
pub fn mcp_slug(plugin_id: &str) -> String {
    plugin_id
        .strip_prefix(crate::FIRST_PARTY_PREFIX)
        .unwrap_or(plugin_id)
        .replace('-', "_")
}

// ---- Objects --------------------------------------------------------------------------------

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ObjectQuery {
    pub space_id: Option<String>,
    pub type_key: Option<String>,
    /// Property key → value that must match.
    pub filters: BTreeMap<String, serde_json::Value>,
    pub limit: Option<usize>,
    /// Property key and inclusive `[from, to]` range in Unix ms (`ENG.EXT.010.203.COR`).
    #[serde(default)]
    pub ranges: Vec<(String, i64, i64)>,
}

impl ObjectQuery {
    pub fn of_type(type_key: impl Into<String>) -> Self {
        Self {
            type_key: Some(type_key.into()),
            ..Self::default()
        }
    }
    pub fn in_space(mut self, space_id: impl Into<String>) -> Self {
        self.space_id = Some(space_id.into());
        self
    }
    pub fn filter(mut self, key: impl Into<String>, value: serde_json::Value) -> Self {
        self.filters.insert(key.into(), value);
        self
    }
    pub fn between(mut self, key: impl Into<String>, from_ms: i64, to_ms: i64) -> Self {
        self.ranges.push((key.into(), from_ms, to_ms));
        self
    }

    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = Some(limit);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ObjectSnapshot {
    pub id: String,
    pub space_id: String,
    pub type_key: String,
    pub title: String,
    pub properties: BTreeMap<String, serde_json::Value>,
}

impl ObjectSnapshot {
    pub fn new(
        id: impl Into<String>,
        space_id: impl Into<String>,
        type_key: impl Into<String>,
        title: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            space_id: space_id.into(),
            type_key: type_key.into(),
            title: title.into(),
            properties: BTreeMap::new(),
        }
    }
}

// ---- Widgets (ENG.EXT.010.202.COR) ----------------------------------------------------------

/// A widget a plugin describes; Central draws it on the canvas or in a header bar. A plugin
/// never draws UI itself.
pub trait Widgets: Send + Sync {
    fn view(&self, host: &dyn Host, widget_id: &str) -> Result<WidgetView, PluginError>;
    fn on_event(&self, host: &dyn Host, event: PanelEvent) -> Result<(), PluginError>;
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WidgetView {
    pub title: String,
    pub header: Vec<ViewNode>,
    pub body: Vec<ViewNode>,
    pub default_placement: Placement,
}

impl WidgetView {
    pub fn new(title: impl Into<String>, default_placement: Placement) -> Self {
        Self {
            title: title.into(),
            header: Vec::new(),
            body: Vec::new(),
            default_placement,
        }
    }

    pub fn header_node(mut self, id: impl Into<String>, kind: NodeKind) -> Self {
        self.header.push(ViewNode::new(id, kind));
        self
    }

    pub fn body_node(mut self, id: impl Into<String>, kind: NodeKind) -> Self {
        self.body.push(ViewNode::new(id, kind));
        self
    }
}

/// Where a widget sits when it is first shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
#[non_exhaustive]
pub enum Placement {
    Floating { x: i32, y: i32, w: u32, h: u32 },
    Header,
}

/// One row in a `NodeKind::Rows` list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RowItem {
    pub id: String,
    pub icon: String,
    pub title: String,
    pub subtitle: String,
    pub trailing: String,
    /// `(item id, label)` pairs for the row's menu.
    pub menu: Vec<(String, String)>,
}

impl RowItem {
    pub fn new(id: impl Into<String>, icon: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            icon: icon.into(),
            title: title.into(),
            subtitle: String::new(),
            trailing: String::new(),
            menu: Vec::new(),
        }
    }

    pub fn subtitle(mut self, text: impl Into<String>) -> Self {
        self.subtitle = text.into();
        self
    }

    pub fn trailing(mut self, text: impl Into<String>) -> Self {
        self.trailing = text.into();
        self
    }

    pub fn menu_item(mut self, id: impl Into<String>, label: impl Into<String>) -> Self {
        self.menu.push((id.into(), label.into()));
        self
    }
}

/// A notice shown to the user (`Host::notify`, `ENG.EXT.010.203.COR`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Notice {
    pub title: String,
    pub body: String,
    pub tone: Tone,
    /// `(action id, label)` pairs.
    pub actions: Vec<(String, String)>,
}

impl Notice {
    pub fn new(title: impl Into<String>, body: impl Into<String>, tone: Tone) -> Self {
        Self {
            title: title.into(),
            body: body.into(),
            tone,
            actions: Vec::new(),
        }
    }

    pub fn action(mut self, id: impl Into<String>, label: impl Into<String>) -> Self {
        self.actions.push((id.into(), label.into()));
        self
    }
}
