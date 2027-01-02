pub mod central_network;
pub mod contracts;
pub mod dashboard_data;
pub mod editor;
pub mod graph_layout;
pub mod io;
pub mod key_recovery;
pub mod privacy;
pub mod schema;
pub mod search;
pub mod settings;
pub mod shared_with;
pub mod sidebar;
mod sign_out;
pub mod templates;
pub mod type_draft;
pub mod type_property_draft;
mod vault_create;
pub mod vault_entry;
pub mod views;

pub use central_network::{
    build_register_payload, normalize_username, verify_register_payload, CentralNetworkBridge,
    CentralNetworkError, CentralNetworkRegisterPayload, CentralNetworkRegistry,
    CentralNetworkStatus, MockCentralNetworkRegistry, CENTRAL_NETWORK_USERNAME_KEY,
};
pub use io::{apply_io_intent, IoBridgeError, IoIntent, IoState};
pub use privacy::{
    apply_privacy_intent, needs_confirm, project_privacy, PrivacyFilter, PrivacyIntent,
    PrivacyOutcome, PrivacyProjection, PrivacyView,
};
pub use schema::{
    apply_schema_intent, content_model_property_rows, content_model_type_rows, duplicate_property,
    format_token, parse_format_token, SchemaIntent, SchemaListRow, ELEVEN_FORMATS,
};
pub use search::{
    apply_search_intent, PaletteHit, SearchError, SearchIntent, SearchPaletteState, SyncPillStatus,
};
pub use settings::{
    advance_idle_for_test, apply_settings_intent, clamp_auto_lock_secs, is_vault_key,
    lock_for_startup, mark_unlocked_at_launch, refresh_from_vault, refuses_non_local_dials,
    valid_local_api_port, vault_exists, DeviceRow, NetworkMode, SettingsError, SettingsIntent,
    SettingsState, LOCAL_API_DEFAULT_PORT, MIN_AUTO_LOCK_SECS, MIN_LOCK_PASSWORD_CHARS,
    NEUTRAL_VAULT_NAME,
};
pub use shared_with::{
    append_shared_with_sidebar_row, project_shared_with_popover, refresh_active_shared_with,
    shared_with_summary, UiSharedWithPopoverRow,
};
pub use sidebar::{
    apply_sidebar_intent, BentoKind, SidebarIntent, SidebarSession, SpaceHome as SidebarSpaceHome,
    BLANK_TEMPLATE_ID,
};
pub use sign_out::{sign_out, sign_out_in_place, SignedOut};
pub use templates::{
    apply_template_intent, chrome_digest, refresh_editor, refresh_picker, view_defaults_digest,
    Cover, Prefill, TemplateIntent, TemplatePickerRow, TemplatesSession,
};
pub use type_property_draft::TypePropertyDraft;
pub use vault_create::create_vault_from_answers;
pub use views::{BatchMode, CardSize, CoverFit, ListStyle, ViewsIntent, ViewsSession};

use contracts::{
    BlockEditorCanvasContract, BreadcrumbSegment, ChannelPreferencesContract, DockContract,
    DockSpaceItem, DockUserFooter, DoubleEntryLedgerContract, ExtensionLibraryContract,
    HeaderPosition, HomeDashboardContract, KanbanBoardContract, KanbanCardContract,
    KanbanColumnContract, LegacyViewMode, ObjectId, ObjectLayout, ObjectType,
    ObjectTypeEditorContract, PropertiesViewMode, PropertyFormat, PropertyRegistryContract,
    PropertyValue, RadialClockPickerContract, SelectOptionPill, ShareDirection,
    SharedDataDashboardContract, SharedGrantRowContract, SidebarContract, SidebarObjectLinkItem,
    SidebarSpaceItem, SidebarTypeTreeNode, SidebarViewItem, SidebarViewMode, SortOrder, SortRule,
    SpaceId, SyncHealthState, TopBarContract, ViewProperties, Visibility,
};
use db_core::model::view::ViewLayout;
use db_core::{
    canonical_task_status_owned, display_property_key, doc_property,
    object_is_done as vault_is_done, ChromeView, FilterOperator, FilterPredicate, QueryCapability,
    VaultManager, DUE_DATE_KEY, SHARED_WITH_KEY, TASK_STATUS_BACKLOG, TASK_STATUS_DESIGN,
    TASK_STATUS_DONE, TASK_STATUS_IN_PROGRESS, TASK_STATUS_TODO,
};
pub use editor::{
    apply_editor_intent, detect_markdown_shortcut, ensure_editable_body, filter_slash,
    fulfill_pending_editor_ops, markdown_shortcut_kind, outline_to_ui_blocks, slash_catalog,
    EditorApplyResult, EditorIntent, InlineKind, LinkStyle, PasteLinkChoice, PendingBookmarkInsert,
    PendingInlineInsert, PendingInlineViewUpdate, PendingMediaInsert, SlashItem,
};
pub use editor_block::{
    apply_sprint18_action, compose_mention_text, inline_property_kind, kind_for_type_token,
    kind_from_slash, link_card_kind, template_line, BlockDoc, BlockId, BlockKind, BlockKindV2,
    BlockNode, BlockTreeStateMachine, BlockView, LinkCardStyle, MentionKind, MentionPiece,
    ObjectDirectory, ProjectedBlock, ResolvedObject, Sprint18Surface, UndoStack,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use tokio::sync::mpsc;

// ============================================================================
// Reactive UI Models (Mirrored 1:1 with `apps/central-shell/ui/models.slint`)
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiSpace {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub is_private: bool,
    pub is_active: bool,
    pub object_count: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiObjectType {
    pub key: String,
    pub name: String,
    pub plural_name: String,
    pub icon: String,
    pub object_count: i32,
    pub is_system: bool,
    pub is_selected: bool,
    /// The type's default template, filled only in `ui_create_types`
    /// (CVS.SCM.400.101 marks it "Default" and preselects it).
    pub default_template_id: String,
}

/// One type in the rail's edit mode (`SHL.RAL.020.002`), and whether the rail lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiRailType {
    pub key: String,
    pub plural_name: String,
    pub shown: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiProperty {
    pub key: String,
    pub name: String,
    /// `"text"` | `"number"` | `"select"` | `"date"` | `"checkbox"` | `"object"`
    pub prop_type: String,
    pub value: String,
    /// Date only: the property's values carry a time of day.
    #[serde(default)]
    pub includes_time: bool,
    /// Date with a time: the local day (`YYYY-MM-DD`) and the hour and minute, empty without one.
    #[serde(default)]
    pub day: String,
    #[serde(default)]
    pub hour: String,
    #[serde(default)]
    pub minute: String,
    pub is_public: bool,
    pub target_object_id: String,
    pub target_object_title: String,
    /// Select only: the property's own object id, for "Edit options"
    /// (`CVS.SCM.230.209.DSK`); empty when the space has no property object.
    pub property_id: String,
    /// Select only: the colour token of the chosen option ("gray" when unset).
    pub value_color: String,
    /// Select only: the property's options in their saved order, for the
    /// select-value popover (`CVS.BLK.120.201.DSK`).
    pub options: Vec<UiPropertyOption>,
    /// Select only: every option name, lower case, each between `|` marks
    /// ("|todo|done|"), so the popover can tell an exact match from a new name.
    pub option_names_key: String,
    /// Where the row sits in the Properties sidebar (`SHL.RAL.270.001.DSK`):
    /// `"header"` and `"panel"` follow the type's sections, `"object"` is a
    /// value the type doesn't list.
    #[serde(default)]
    pub section: String,
    /// App-set values (Created by, the dates) show as text with no editor.
    #[serde(default)]
    pub read_only: bool,
    /// What an empty row shows, by format ("Select options", "Add link", ...).
    #[serde(default)]
    pub placeholder: String,
    /// Object properties: linked targets shown as chips (`CVS.SCM.230.201.DSK`).
    #[serde(default)]
    pub linked_objects: Vec<UiObjectChip>,
    /// Object properties: search hits for the picker (`CVS.SCM.230.207.DSK`).
    #[serde(default)]
    pub picker_candidates: Vec<UiObjectChip>,
    /// Object properties: allowed type keys, comma-separated; empty means any type.
    #[serde(default)]
    pub allowed_types_csv: String,
    /// Header chip hover copy (`CVS.BLK.120.301.DSK`); empty when there is no tip.
    #[serde(default)]
    pub hover_tip: String,
}

/// One linked object in an Objects-format property (chip or picker row).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiObjectChip {
    pub id: String,
    pub title: String,
    pub type_key: String,
}

/// One option of a select property (an option object in the vault).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiPropertyOption {
    pub id: String,
    pub name: String,
    /// Colour token: "gray", "red", "blue", ...
    pub color: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiBlock {
    pub id: String,
    pub index: i32,
    /// `"h1"` | `"h2"` | `"paragraph"` | `"todo"` | `"code"` | `"embed"` | v2 kinds
    pub block_type: String,
    pub text: String,
    pub checked: bool,
    pub meta: String,
    /// Nesting depth from [`BlockDoc::outline`] (1 = top-level).
    #[serde(default)]
    pub depth: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiObjectCard {
    pub id: String,
    pub space_id: String,
    pub title: String,
    pub type_key: String,
    pub type_name: String,
    pub status: String,
    pub priority: String,
    pub updated_at_label: String,
    pub summary_props: String,
    pub is_private: bool,
    pub start_minute_24h: i32,
    pub duration_minutes: i32,
    pub thumbnail_cid: String,
    pub thumbnail_bytes: i32,
    /// CVS.BLK.140.006 — the task's Done checkbox is ticked; every row that shows
    /// this object strikes its title through.
    #[serde(default)]
    pub is_done: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiShareGrantRow {
    pub grant_id: String,
    pub object_id: String,
    pub object_title: String,
    pub source_space: String,
    pub target_space: String,
    pub visibility_label: String,
    pub ucan_cid: String,
    pub revoked: bool,
}

/// One saved version of the open object, for Version history (`CVS.BLK.160.101.DSK`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiRevision {
    pub id: String,
    /// "Today", "Yesterday" or a date such as "Dec 1"; empty when it repeats the row above.
    pub day_label: String,
    /// Local time, such as "2:41 PM".
    pub time_label: String,
    /// What changed, such as "Changed title from …".
    pub summary: String,
    /// True for the newest version, the one the object shows now.
    pub current: bool,
}

/// One line of the Bin's History tab: an object that was removed from the space.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiRemovalRow {
    pub id: String,
    pub title: String,
    /// The object's kind as people see it ("Note").
    pub kind: String,
    /// "Dec 1" this year, "Dec 1, 2025" before it.
    pub removed_label: String,
    pub removed_at: i64,
    pub removed_by: String,
    /// Deleted forever, rather than moved to the Bin.
    pub permanent: bool,
}

/// One left-side-rail row: agent, favorite, saved view, tool shortcut, or bin item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiNavLink {
    pub id: String,
    pub title: String,
    pub detail: String,
    /// CVS.BLK.140.006 — a done task, shown struck through in the sidebar.
    #[serde(default)]
    pub done: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiSchemaProperty {
    pub key: String,
    pub name: String,
    pub format: String,
    pub required: bool,
    pub is_public: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiTemplateCard {
    pub id: String,
    pub name: String,
    pub target_type: String,
    pub block_preview: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiShareSpaceGroup {
    pub space_id: String,
    pub label: String,
    pub grant_count: i32,
    pub object_titles: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "intent", rename_all = "snake_case")]
pub enum UiIntent {
    SwitchSpace {
        space_id: SpaceId,
    },
    CreateSpace {
        name: String,
        is_private: bool,
    },
    SelectTypeSet {
        type_key: String,
    },
    CreateCustomType {
        name: String,
        default_properties_csv: String,
    },
    CreateObject {
        type_key: String,
        title: String,
        initial_status: Option<String>,
    },
    OpenObject {
        object_id: ObjectId,
    },
    /// A type's own page (`CVS.SCM.010.003`) or a property's (`SHL.RAL.230.002`).
    OpenSchemaPage {
        object_id: ObjectId,
    },
    DeleteObject {
        object_id: ObjectId,
    },
    UpdateObjectTitle {
        object_id: ObjectId,
        new_title: String,
    },
    ChangeObjectType {
        object_id: ObjectId,
        new_type_key: String,
    },
    UpdateObjectProperty {
        object_id: ObjectId,
        prop_key: String,
        prop_type: String,
        value: String,
        is_public: bool,
    },
    TogglePropertyVisibility {
        object_id: ObjectId,
        prop_key: String,
    },
    /// Local row's "Add to type" (`SHL.RAL.270.002.DSK@to-type:<key>`): attach the
    /// property to the end of the object's type Properties panel.
    MovePropertyToType {
        object_id: ObjectId,
        prop_key: String,
    },
    AddPropertyToObject {
        object_id: ObjectId,
        prop_name: String,
        prop_type: String,
        initial_value: String,
        is_public: bool,
        save_to_type_schema: bool,
    },
    UpdateBlockText {
        object_id: ObjectId,
        block_id: String,
        new_text: String,
    },
    SplitOrInsertBlock {
        object_id: ObjectId,
        after_block_id: String,
    },
    DeleteBlock {
        object_id: ObjectId,
        block_id: String,
    },
    ToggleBlockTodo {
        object_id: ObjectId,
        block_id: String,
    },
    SetBlockType {
        object_id: ObjectId,
        block_id: String,
        block_type: String,
    },
    /// Sprint 18 block edit. `action` is `toggle`, `link-style`, `table-cell`, or `refresh-mentions`.
    Sprint18Edit {
        object_id: ObjectId,
        block_id: String,
        action: String,
        arg: String,
    },
    ReorderBlock {
        object_id: ObjectId,
        from_index: usize,
        to_index: usize,
    },
    SetViewMode {
        view_mode: String,
    },
    SetViewTab {
        view_tab: String,
    },
    SetViewFilter {
        status_filter: String,
        sort_descending: bool,
    },
    SetGroupBy {
        group_by: String,
    },
    CreateSavedView,
    MoveCardStatus {
        object_id: ObjectId,
        new_status: String,
    },
    AdjustTimeBlock {
        object_id: ObjectId,
        start_minute_24h: i32,
        duration_minutes: i32,
    },
    CreateShareGrant {
        object_id: ObjectId,
        target_space: SpaceId,
    },
    ResetVault,
    FilterDock {
        query: String,
    },
    ToggleExtensionLibrary,
    UpdateChannelPreferences {
        space_id: SpaceId,
        homepage_object_id: ObjectId,
        sidebar_view_mode: SidebarViewMode,
        default_object_type: ObjectType,
    },
    SaveObjectTypeLayout {
        space_id: SpaceId,
        object_type: ObjectType,
        plural_name: String,
        layout_type: ObjectLayout,
        header_position: HeaderPosition,
        properties_view: PropertiesViewMode,
        full_width: bool,
        header_properties: Vec<String>,
        panel_properties: Vec<String>,
        hidden_properties: Vec<String>,
    },
    UpsertSpaceProperty {
        space_id: SpaceId,
        key: String,
        name: String,
        format: PropertyFormat,
        options: Vec<SelectOptionPill>,
    },
    MoveObjectToBin {
        object_id: ObjectId,
    },
    RestoreObjectFromBin {
        object_id: ObjectId,
    },
    /// Version history (`CVS.BLK.160.201.DSK`): bring back an older version; later
    /// versions are kept.
    RestoreObjectRevision {
        object_id: ObjectId,
        revision_id: String,
    },
    /// Select-value popover (`CVS.BLK.120.201.DSK`): add an option to the
    /// property and give the object that value.
    CreateSelectOption {
        object_id: ObjectId,
        prop_key: String,
        name: String,
        is_public: bool,
    },
    OpenView {
        view_id: ObjectId,
    },
    PurgeObjectFromBin {
        object_id: ObjectId,
    },
    SetSidebarViewMode {
        mode: String,
    },
    OpenSidebarBento {
        bento_id: String,
    },
    OpenSpaceConversation,
    MarkConversationRead,
    InstallTypeBundle {
        bundle_id: String,
    },
    AttachOfflinePaste,
    AttachOfflineDrag,
    RaiseFileBudget,
    RetryLimitedFile,
    ExportLinkGraph,
    ToggleFavorite {
        object_id: ObjectId,
    },
    OpenSpaceOverview,
    OpenToolShortcut {
        tool_id: String,
    },
    MoveKanbanCard {
        object_id: ObjectId,
        target_column_id: String,
    },
    ScheduleTimeBlock {
        time_block_id: ObjectId,
        start_minute_24h: u16,
        duration_minutes: u16,
    },
    RecordLedgerTransaction {
        description: String,
        debit_account: String,
        credit_account: String,
        amount_cents: i64,
        tax_deductible_1099: bool,
    },
    RevokeShareGrant {
        grant_id: String,
    },
    /// Exclude or restore one object for a grantee (`SHL.RAL.440.401.DSK`).
    ToggleSharedWithGrant {
        object_id: String,
        grant_id: String,
    },
    SaveTypeSchema {
        type_key: String,
        property_name: String,
        property_format: String,
    },
    SaveTemplate {
        name: String,
        target_type_key: String,
        block_lines: String,
    },
    ApplyTemplate {
        template_id: String,
    },
    SelectTemplate {
        template_id: String,
    },
    ObjectChrome {
        action: String,
        payload: String,
    },
    /// Sprint 43 views UI intents (grid, filters, sorts, view management).
    Views(views::ViewsIntent),
    SplitEditorBlock {
        note_id: ObjectId,
        block_index: usize,
        cursor_offset: usize,
    },
    MergeEditorBlock {
        note_id: ObjectId,
        block_index: usize,
    },
    ReorderEditorBlock {
        note_id: ObjectId,
        from_index: usize,
        to_index: usize,
    },
    ResolvePropertyConflict {
        object_id: ObjectId,
        property_key: String,
        chosen_value: PropertyValue,
    },
    /// Sprint 44 type / property schema mutations.
    Schema(schema::SchemaIntent),
    /// Sprint 45 — tree editor intents for the open object.
    Editor {
        object_id: ObjectId,
        /// Nested editor op (field cannot be named `intent` under the UiIntent tag).
        op: EditorIntent,
    },
    /// Sprint 50 — onboarding and vault settings.
    Settings(settings::SettingsIntent),
    /// Sprint 51 — space sidebar navigation, bentos, bin, and home.
    Sidebar(sidebar::SidebarIntent),
    /// Sprint 57 — templates and object header chrome.
    Template(templates::TemplateIntent),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UiViewportSnapshot {
    pub dock: Option<DockContract>,
    pub sidebar: SidebarContract,
    pub top_bar: TopBarContract,
    pub channel_preferences: Option<ChannelPreferencesContract>,
    pub home_dashboard: Option<HomeDashboardContract>,
    pub object_type_editor: Option<ObjectTypeEditorContract>,
    pub property_registry: Option<PropertyRegistryContract>,
    pub kanban: Option<KanbanBoardContract>,
    pub radial_clock: Option<RadialClockPickerContract>,
    pub ledger: Option<DoubleEntryLedgerContract>,
    pub shared_data: Option<SharedDataDashboardContract>,
    pub block_editor: Option<BlockEditorCanvasContract>,
    pub extension_library: Option<ExtensionLibraryContract>,
    // Reactive live-vault slices
    pub ui_spaces: Vec<UiSpace>,
    pub ui_object_types: Vec<UiObjectType>,
    /// Every type of the space, for the rail's edit mode.
    pub ui_rail_types: Vec<UiRailType>,
    /// Every type the New object dialog offers (CVS.BLK.400.201), with its default template.
    pub ui_create_types: Vec<UiObjectType>,
    pub ui_query_objects: Vec<UiObjectCard>,
    pub ui_share_grants: Vec<UiShareGrantRow>,
    pub ui_share_groups: Vec<UiShareSpaceGroup>,
    pub share_outbound_summary: String,
    pub share_inbound_summary: String,
    pub share_group_summary: String,
    pub share_revoke_target: String,
    pub share_revoke_title: String,
    pub selected_grant_id: String,
    pub ui_schema_properties: Vec<UiSchemaProperty>,
    pub schema_property_summary: String,
    pub ui_templates: Vec<UiTemplateCard>,
    /// Every type's templates, the ones a new object can start from (`CVS.BLK.400.201`).
    #[serde(default)]
    pub ui_type_templates: Vec<UiTemplateCard>,
    /// The open object's id while it is new and empty and its type has templates: the
    /// template picker shows under its body (`CVS.SCM.400.101`). Empty otherwise.
    #[serde(default)]
    pub template_picker_object_id: String,
    pub selected_template_id: String,
    pub active_object_card: Option<UiObjectCard>,
    pub active_object_properties: Vec<UiProperty>,
    /// The type's Hidden properties, shown only when the rail's Hidden row is open.
    pub active_object_hidden_properties: Vec<UiProperty>,
    /// Properties sidebar row keys, Type first ("type,tag,status"), for
    /// `SHL.RAL.270.001.DSK`'s accessible value.
    #[serde(default)]
    pub active_object_property_rows: String,
    /// Local section keys (`SHL.RAL.270.002.DSK`), comma-separated.
    #[serde(default)]
    pub active_object_local_rows: String,
    /// The active object's type object id, for the sidebar's Edit type button.
    #[serde(default)]
    pub active_object_type_id: String,
    /// Zone 4 template editor banner (`CVS.SCM.220.201.DSK`): hidden-collection template.
    #[serde(default)]
    pub active_object_is_type_template: bool,
    #[serde(default)]
    pub active_object_template_locked: bool,
    /// The open object's header, from its type's Layout panel (`SHL.RAL.320`):
    /// `left`, `center` or `right`.
    #[serde(default = "default_header_position")]
    pub active_object_header_position: String,
    /// `line` (featured items on one row) or `list` (one per line).
    #[serde(default = "default_properties_view")]
    pub active_object_properties_view: String,
    /// Full width lifts the object column's 728px cap.
    #[serde(default)]
    pub active_object_full_width: bool,
    /// Whether the active object's type shows Description under the title
    /// (`ENG.VLT.320.220.COR`, CNTRL-F-035).
    #[serde(default = "default_true")]
    pub active_object_description_visible: bool,
    /// Outgoing links for the open object (`CVS.BLK.150.101.DSK`).
    #[serde(default)]
    pub active_object_links: Vec<UiObjectCard>,
    /// Incoming backlinks for the open object (`CVS.BLK.150.101.DSK`).
    #[serde(default)]
    pub active_object_backlinks: Vec<UiObjectCard>,
    /// "Who can see this" popover rows (`SHL.RAL.440.401.DSK`).
    #[serde(default)]
    pub active_shared_with_rows: Vec<UiSharedWithPopoverRow>,
    /// Vault owner display name for template share empty states.
    #[serde(default)]
    pub vault_owner_display_name: String,
    /// `ENG.NET.110.201` vault id for Join Central Network UI.
    #[serde(default)]
    pub central_network_vault_id: String,
    /// Saved versions of the open object, newest first (`CVS.BLK.160.101.DSK`).
    pub active_object_revisions: Vec<UiRevision>,
    pub active_object_blocks: Vec<UiBlock>,
    /// Device-local undo stacks keyed by object id (sprint 45).
    #[serde(skip)]
    pub editor_undo: BTreeMap<String, UndoStack>,
    /// Last markdown copied from the editor (sprint 45).
    #[serde(skip)]
    pub editor_clipboard: String,
    /// Last find hits as `block_id:start-end` joined by `;`.
    #[serde(skip)]
    pub editor_find_hits: String,
    /// Sprint 48 — remembered paste-of-URL choice (`mention`/`bookmark`/`url`/`text`).
    #[serde(skip)]
    pub paste_link_choice: String,
    /// Sprint 48 — links / backlinks panel open for the active object.
    #[serde(skip)]
    pub links_panel_open: bool,
    /// Sprint 48 — digest `links:…|backlinks:…` for the panel.
    #[serde(skip)]
    pub links_panel_digest: String,
    /// Sprint 48 — TOC rail focus heading id.
    #[serde(skip)]
    pub toc_focus_id: String,
    /// Sprint 48 — table cell TSV clipboard.
    #[serde(skip)]
    pub table_clipboard: String,
    /// Sprint 48 — focused table cell `table_id:row:col`.
    #[serde(skip)]
    pub table_focus: String,
    /// Sprint 48 — temporary drop target digest for CVS.BLK.210.307 until sidebar owns it.
    #[serde(skip)]
    pub editor_drop_target: String,
    /// `CVS.BLK.210.306` digest. Empty when the open object has none of those kinds.
    pub sprint18_prose: String,
    /// `CVS.BLK.230.201` digest.
    pub sprint18_table: String,
    /// `CVS.BLK.230.202` digest.
    pub sprint18_links: String,
    /// `CVS.BLK.230.203` digest.
    pub sprint18_structure: String,
    /// `CVS.BLK.210.310` digest.
    pub sprint18_mentions: String,
    pub selected_type_key: String,
    pub selected_type_name: String,
    pub selected_type_plural: String,
    /// `"query_view"` or `"object_editor"`
    pub active_view_mode_str: String,
    /// `"table"` | `"kanban"` | `"timeline"` | `"gallery"` | `"shared_data"`
    pub active_view_tab: String,
    pub status_filter: String,
    pub sort_descending: bool,
    /// `"status"` | `"priority"` | `"none"`
    pub group_by: String,
    pub saved_view_name: String,
    pub saved_view_count: i32,
    pub gallery_thumb_cid: String,
    pub gallery_thumb_bytes: i32,
    pub clock_minute_24h: i32,
    pub ui_space_favorites: Vec<UiNavLink>,
    /// SHL.RAL.210.011 — objects pinned at the root of the left rail (the `pinned` checkbox), by title.
    #[serde(default)]
    pub ui_space_pinned: Vec<UiNavLink>,
    pub ui_space_saved_views: Vec<UiNavLink>,
    pub ui_space_tools: Vec<UiNavLink>,
    pub ui_space_bin: Vec<UiNavLink>,
    /// When each `ui_space_bin` row was deleted, in the same order ("Dec 1").
    pub ui_space_bin_deleted: Vec<String>,
    /// When each `ui_space_bin` row was deleted, in milliseconds, for sorting.
    #[serde(default)]
    pub ui_space_bin_deleted_at: Vec<i64>,
    /// The Bin's History tab, newest first.
    #[serde(default)]
    pub ui_space_removals: Vec<UiRemovalRow>,
    pub space_favorites_summary: String,
    pub space_saved_views_summary: String,
    pub space_tools_summary: String,
    pub space_bin_summary: String,
    pub space_type_counts: String,
    pub active_tool_id: String,
    pub active_saved_view_id: String,
    pub sprint19_mode: String,
    pub sprint19_bentos: Vec<UiNavLink>,
    pub sprint19_opened: String,
    pub sprint19_bento_cursor: i32,
    pub sprint19_favorites: Vec<UiNavLink>,
    pub sprint19_favorites_value: String,
    pub sprint19_conversation_id: String,
    pub sprint19_conversation_open: bool,
    pub sprint19_messages: Vec<UiNavLink>,
    pub sprint19_messages_value: String,
    pub sprint19_unread: i32,
    pub sprint19_bundle_value: String,
    pub sprint19_bundle_installed: bool,
    pub sprint24_file_list: String,
    pub sprint24_files: Vec<UiNavLink>,
    pub sprint24_attach: String,
    pub sprint24_graph: String,
    pub sprint24_graph_exported: bool,
    pub object_chrome: ChromeView,
    /// Sprint 43 live views session (tabs, filters, sorts, grid model).
    pub views_session: views::ViewsSession,
    /// Sprint 50 settings / onboarding session state.
    #[serde(skip)]
    #[serde(default = "default_settings_state")]
    pub settings_state: settings::SettingsState,
    /// Sprint 51 space sidebar session (home, create, pins, bentos, bin).
    pub sidebar_session: sidebar::SidebarSession,
    /// Sprint 57 templates + object header session.
    pub templates_session: templates::TemplatesSession,
}

fn default_true() -> bool {
    true
}

fn default_settings_state() -> settings::SettingsState {
    settings::SettingsState::new(std::path::PathBuf::new())
}

fn default_header_position() -> String {
    "left".to_string()
}

fn default_properties_view() -> String {
    "line".to_string()
}

impl UiViewportSnapshot {
    /// The open object's header settings from its type (`SHL.RAL.320.202`-`204`).
    /// Old `collapsible` and `hidden` views read as `line`.
    fn set_active_header_layout(&mut self, vault: &VaultManager) {
        self.reset_active_header_layout();
        let type_id = self.active_object_type_id.clone();
        if type_id.is_empty() {
            return;
        }
        if let Ok(settings) = vault.type_layout_settings(&type_id) {
            self.active_object_header_position = settings.header_position.slug().to_string();
            self.active_object_properties_view = match settings.properties_view {
                db_core::PropertiesViewMode::List => "list",
                _ => "line",
            }
            .to_string();
            self.active_object_full_width = settings.full_width;
        }
    }

    fn reset_active_header_layout(&mut self) {
        self.active_object_header_position = default_header_position();
        self.active_object_properties_view = default_properties_view();
        self.active_object_full_width = false;
        self.active_object_description_visible = true;
    }
}

impl UiViewportSnapshot {
    /// Builds a clean `UiViewportSnapshot` directly from a live `VaultManager` with zero hardcoded dummy rows.
    pub fn from_vault(vault: &VaultManager, active_space_id: &str) -> Self {
        let mut snap = Self {
            dock: Some(DockContract {
                filter_query: String::new(),
                pinned_spaces: Vec::new(),
                unpinned_spaces: Vec::new(),
                community_hubs: Vec::new(),
                user_profile: DockUserFooter {
                    username: format!("ed25519:{}…", &vault.public_key_hex()[..8]),
                    public_key_hex: vault.public_key_hex().to_string(),
                    avatar_cid: None,
                    sync_paused: false,
                    unread_notifications: 0,
                },
            }),
            sidebar: SidebarContract {
                active_space_id: active_space_id.to_string(),
                banner_cid: None,
                sidebar_view_mode: SidebarViewMode::Bentos,
                spaces: Vec::new(),
                pinned_bentos: Vec::new(),
                favorites: Vec::new(),
                recently_edited: Vec::new(),
                types_tree: Vec::new(),
                views: Vec::new(),
                pinned_objects: Vec::new(),
                bin_item_count: 0,
                shared_data_badge_count: 0,
                marketplace_updates_count: 0,
            },
            top_bar: TopBarContract {
                breadcrumbs: Vec::new(),
                active_view_mode: ViewLayout::Grid,
                sync_health: SyncHealthState::OfflineLocal,
                active_conflicts: Vec::new(),
                search_query: String::new(),
            },
            channel_preferences: None,
            home_dashboard: None,
            object_type_editor: None,
            property_registry: None,
            kanban: None,
            radial_clock: None,
            ledger: None,
            shared_data: Some(SharedDataDashboardContract {
                active_outbound_grants: Vec::new(),
                active_inbound_grants: Vec::new(),
                revoked_audit_log: Vec::new(),
            }),
            block_editor: None,
            extension_library: Some(ExtensionLibraryContract {
                is_open: false,
                active_tab: 0,
                trigger_icon_token: "extension".to_string(),
                community_hubs: Vec::new(),
                workspace_packs: Vec::new(),
                extensions: Vec::new(),
            }),
            ui_spaces: Vec::new(),
            ui_object_types: Vec::new(),
            ui_rail_types: Vec::new(),
            ui_create_types: Vec::new(),
            ui_query_objects: Vec::new(),
            ui_share_grants: Vec::new(),
            ui_share_groups: Vec::new(),
            share_outbound_summary: "none".to_string(),
            share_inbound_summary: "none".to_string(),
            share_group_summary: "none".to_string(),
            share_revoke_target: String::new(),
            share_revoke_title: String::new(),
            selected_grant_id: String::new(),
            ui_schema_properties: Vec::new(),
            schema_property_summary: "none".to_string(),
            ui_templates: Vec::new(),
            ui_type_templates: Vec::new(),
            template_picker_object_id: String::new(),
            selected_template_id: String::new(),
            active_object_card: None,
            active_object_properties: Vec::new(),
            active_object_hidden_properties: Vec::new(),
            active_object_property_rows: String::new(),
            active_object_local_rows: String::new(),
            active_object_type_id: String::new(),
            active_object_is_type_template: false,
            active_object_template_locked: false,
            active_object_header_position: default_header_position(),
            active_object_properties_view: default_properties_view(),
            active_object_full_width: false,
            active_object_description_visible: true,
            active_object_links: Vec::new(),
            active_object_backlinks: Vec::new(),
            active_shared_with_rows: Vec::new(),
            vault_owner_display_name: String::new(),
            central_network_vault_id: String::new(),
            active_object_revisions: Vec::new(),
            active_object_blocks: Vec::new(),
            editor_undo: BTreeMap::new(),
            editor_clipboard: String::new(),
            editor_find_hits: String::new(),
            paste_link_choice: "mention".into(),
            links_panel_open: false,
            links_panel_digest: String::new(),
            toc_focus_id: String::new(),
            table_clipboard: String::new(),
            table_focus: String::new(),
            editor_drop_target: String::new(),
            sprint18_prose: String::new(),
            sprint18_table: String::new(),
            sprint18_links: String::new(),
            sprint18_structure: String::new(),
            sprint18_mentions: String::new(),
            selected_type_key: "task".to_string(),
            selected_type_name: "Task".to_string(),
            selected_type_plural: "Tasks".to_string(),
            active_view_mode_str: "query_view".to_string(),
            active_view_tab: "table".to_string(),
            status_filter: "All".to_string(),
            sort_descending: true,
            group_by: "status".to_string(),
            saved_view_name: String::new(),
            saved_view_count: 0,
            gallery_thumb_cid: String::new(),
            gallery_thumb_bytes: 0,
            clock_minute_24h: 540,
            ui_space_favorites: Vec::new(),
            ui_space_pinned: Vec::new(),
            ui_space_saved_views: Vec::new(),
            ui_space_tools: Vec::new(),
            ui_space_bin: Vec::new(),
            ui_space_bin_deleted: Vec::new(),
            ui_space_bin_deleted_at: Vec::new(),
            ui_space_removals: Vec::new(),
            space_favorites_summary: "0".to_string(),
            space_saved_views_summary: "0".to_string(),
            space_tools_summary: "0".to_string(),
            space_bin_summary: "0".to_string(),
            space_type_counts: String::new(),
            active_tool_id: String::new(),
            active_saved_view_id: String::new(),
            sprint19_mode: "bentos".to_string(),
            sprint19_bentos: Vec::new(),
            sprint19_opened: "ready:".to_string(),
            sprint19_bento_cursor: 0,
            sprint19_favorites: Vec::new(),
            sprint19_favorites_value: "space-pins:".to_string(),
            sprint19_conversation_id: "count:0".to_string(),
            sprint19_conversation_open: false,
            sprint19_messages: Vec::new(),
            sprint19_messages_value: "unread:0".to_string(),
            sprint19_unread: 0,
            sprint19_bundle_value: String::new(),
            sprint19_bundle_installed: false,
            sprint24_file_list: "count:0".to_string(),
            sprint24_files: Vec::new(),
            sprint24_attach: "offline|stored:0|sending:0|limited:0|retry:waiting".to_string(),
            sprint24_graph: "nodes:0|edges:0".to_string(),
            sprint24_graph_exported: false,
            object_chrome: ChromeView::default(),
            views_session: views::ViewsSession::default(),
            settings_state: settings::SettingsState::new(vault.data_dir()),
            sidebar_session: sidebar::SidebarSession::default(),
            templates_session: templates::TemplatesSession {
                space_id: active_space_id.to_string(),
                ..templates::TemplatesSession::default()
            },
        };
        let _ = settings::refresh_from_vault(vault, &mut snap.settings_state);
        // Opening an existing vault with a PIN starts locked; fresh sync leaves that flag.
        snap.sync_with_vault(vault);
        snap.object_chrome = vault.object_chrome_view(active_space_id);
        snap.sidebar_session
            .refresh(vault, &snap.sidebar.active_space_id);
        snap
    }

    /// Recomputes all reactive models (`ui_spaces`, `ui_object_types`, `ui_query_objects`,
    /// `kanban`, `active_object_*`, `ui_share_grants`) directly from SQLite WAL + Automerge.
    pub fn sync_with_vault(&mut self, vault: &VaultManager) {
        let mut spaces = vault.list_spaces().unwrap_or_default();
        // A vault made before the rename keeps its stored name; show the new one.
        for space in &mut spaces {
            if space.space_id == "space-personal-vault" && space.name == "Personal Vault" {
                space.name = "Personal Space".to_string();
            }
        }
        if !spaces
            .iter()
            .any(|s| s.space_id == self.sidebar.active_space_id)
        {
            if let Some(first) = spaces.first() {
                self.sidebar.active_space_id = first.space_id.clone();
            }
        }
        let active_space_id = self.sidebar.active_space_id.clone();

        let types_with_counts = vault
            .list_types_with_counts(&active_space_id)
            .unwrap_or_default();

        // Ensure selected_type_key exists in this space
        if !types_with_counts
            .iter()
            .any(|(l, _)| l.object_type.canonical_name() == self.selected_type_key)
        {
            if let Some((first_layout, _)) = types_with_counts.first() {
                self.selected_type_key = first_layout.object_type.canonical_name().to_string();
                self.selected_type_name = first_layout.singular_name.clone();
                self.selected_type_plural = first_layout.plural_name.clone();
            }
        }

        let mut ui_spaces = Vec::with_capacity(spaces.len());
        let mut rail_items = Vec::with_capacity(spaces.len());
        let mut sidebar_spaces = Vec::with_capacity(spaces.len());

        for sp in &spaces {
            let is_active = sp.space_id == active_space_id;
            let is_private = sp.visibility == Visibility::Private;
            let obj_count = vault
                .indexer()
                .count_objects_in_space(&sp.space_id)
                .unwrap_or(0) as i32;
            let initial = sp
                .name
                .chars()
                .next()
                .map(|c| c.to_uppercase().to_string())
                .unwrap_or_else(|| "S".to_string());

            ui_spaces.push(UiSpace {
                id: sp.space_id.clone(),
                name: sp.name.clone(),
                icon: initial.clone(),
                is_private,
                is_active,
                object_count: obj_count,
            });

            rail_items.push(DockSpaceItem {
                space_id: sp.space_id.clone(),
                name: sp.name.clone(),
                subtitle: if is_private {
                    "Private Vault".to_string()
                } else {
                    "Shared Space".to_string()
                },
                icon_token: initial.clone(),
                is_pinned: true,
                is_selected: is_active,
            });

            sidebar_spaces.push(SidebarSpaceItem {
                space_id: sp.space_id.clone(),
                display_name: sp.name.clone(),
                icon_token: initial,
                visibility: sp.visibility.clone(),
                unread_conflict_count: 0,
                is_active,
            });
        }

        let show_empty = self.sidebar_session.show_empty_types;
        let mut ui_object_types = Vec::with_capacity(types_with_counts.len());
        let mut ui_rail_types = Vec::with_capacity(types_with_counts.len());
        let (rail_on, rail_off) = sidebar::rail_type_choices(vault, &active_space_id);
        let mut ui_create_types = Vec::with_capacity(types_with_counts.len());
        let mut types_tree = Vec::with_capacity(types_with_counts.len());
        let mut type_count_parts = Vec::with_capacity(types_with_counts.len());
        for (layout, count) in &types_with_counts {
            let key = layout.object_type.canonical_name().to_string();
            let hidden = vault.type_is_hidden_key(&active_space_id, &key);
            let is_selected = key == self.selected_type_key;
            // CVS.BLK.400.201 — the New object dialog offers every type a person makes
            // objects of, empty or not; hidden, schema, sharing and file types stay out.
            if is_creatable_type(&layout.object_type, hidden) {
                ui_create_types.push(UiObjectType {
                    key: key.clone(),
                    name: layout.singular_name.clone(),
                    plural_name: layout.plural_name.clone(),
                    icon: layout.icon_token.clone(),
                    object_count: *count as i32,
                    is_system: layout.category == db_core::ObjectTypeCategory::SystemType,
                    is_selected,
                    default_template_id: vault
                        .default_template_id(&active_space_id, &key)
                        .ok()
                        .flatten()
                        .unwrap_or_default(),
                });
            }
            if hidden {
                continue;
            }
            type_count_parts.push(format!("{key}:{count}"));
            // Keep the selected type visible even when empty so "New Type" can
            // land on a zero-count row; otherwise honour show-empty. The default
            // types are always listed, as in Figma `left-side-rail/default`, so a fresh
            // vault can create each of them (SHL.RAL.210.102 / SHL.TOP.130.201).
            let always_offered = DEFAULT_RAIL_TYPES.contains(&key.as_str());
            let listed = !rail_off.contains(&key)
                && (rail_on.contains(&key)
                    || *count > 0
                    || show_empty
                    || is_selected
                    || always_offered);
            ui_rail_types.push(UiRailType {
                key: key.clone(),
                plural_name: layout.plural_name.clone(),
                shown: listed,
            });
            if !listed {
                continue;
            }
            if is_selected {
                self.selected_type_name = layout.singular_name.clone();
                self.selected_type_plural = layout.plural_name.clone();
            }
            ui_object_types.push(UiObjectType {
                key,
                name: layout.singular_name.clone(),
                plural_name: layout.plural_name.clone(),
                icon: layout.icon_token.clone(),
                object_count: *count as i32,
                is_system: layout.category == db_core::ObjectTypeCategory::SystemType,
                is_selected,
                default_template_id: String::new(),
            });
            types_tree.push(SidebarTypeTreeNode {
                object_type: layout.object_type.clone(),
                plural_label: layout.plural_name.clone(),
                icon_token: layout.icon_token.clone(),
                object_count: *count,
            });
        }
        type_count_parts.sort();
        self.space_type_counts = type_count_parts.join(",");

        self.ui_spaces = ui_spaces;
        // Figma lists the types by their plural name, A to Z.
        ui_object_types.sort_by_key(|t| (t.plural_name.to_lowercase(), t.key.clone()));
        self.ui_object_types = ui_object_types;
        ui_rail_types.sort_by_key(|t| (t.plural_name.to_lowercase(), t.key.clone()));
        self.ui_rail_types = ui_rail_types;
        self.ui_create_types = ui_create_types;
        self.sidebar.spaces = sidebar_spaces;
        self.sidebar.types_tree = types_tree;
        if let Some(rail) = &mut self.dock {
            rail.pinned_spaces = rail_items;
            rail.community_hubs = vault.list_joined_community_hubs().unwrap_or_default();
            rail.user_profile.username = format!("ed25519:{}…", &vault.public_key_hex()[..8]);
            rail.user_profile.public_key_hex = vault.public_key_hex().to_string();
        }
        self.vault_owner_display_name = vault
            .owner_profile()
            .map(|p| p.display_name)
            .unwrap_or_default();
        self.central_network_vault_id = vault.central_network_vault_id().unwrap_or_default();

        // Populate recently edited, favorites, agents, views, tools, and the bin from the vault.
        let owner = QueryCapability::owner();
        let all_space_objs = vault
            .list_space_objects(&active_space_id, None, Some(&owner))
            .unwrap_or_default();
        self.sync_left_side_rail(vault, &active_space_id, &all_space_objs);
        self.sidebar.recently_edited = all_space_objs
            .iter()
            .take(6)
            .map(|doc| SidebarObjectLinkItem {
                object_id: doc.id.clone(),
                title: doc.title().to_string(),
                object_type: doc.object_type.clone(),
                icon_token: "check_box".to_string(),
                is_completed: vault_is_done(doc),
            })
            .collect();

        // A type or property that was deleted takes its page with it.
        if !self.views_session.page_kind.is_empty() {
            let space = self.views_session.space_id.clone();
            let listed = if self.views_session.page_kind == "type" {
                vault.type_objects(&space)
            } else {
                vault.property_objects(&space)
            };
            let owner_id = &self.views_session.owner_id;
            if listed.is_ok_and(|docs| !docs.iter().any(|doc| &doc.id == owner_id)) {
                self.leave_views();
            }
        }

        // Canonical typed-object query (`ENG.VLT.220.101.COR`) — do not open SQLite here.
        let query_rows: Vec<db_core::ObjectDoc> = if !self.views_session.owner_id.is_empty() {
            let _ = views::refresh_session(vault, &mut self.views_session);
            let ids: Vec<&str> = self
                .views_session
                .row_ids_csv
                .split(',')
                .filter(|id| !id.is_empty())
                .collect();
            let mut rows = Vec::with_capacity(ids.len());
            for id in ids {
                if let Ok(Some(doc)) = vault.get_object(id) {
                    rows.push(doc);
                }
            }
            rows
        } else {
            let target_type =
                vault.resolve_type_from_key(&active_space_id, &self.selected_type_key);
            let mut filters = Vec::new();
            if self.status_filter != "All" && !self.status_filter.trim().is_empty() {
                filters.push(FilterPredicate {
                    property_key: "status".to_string(),
                    operator: FilterOperator::Eq,
                    value: PropertyValue::Select(canonical_task_status_owned(&self.status_filter)),
                });
            }
            let query = db_core::ObjectQuery::in_space(&active_space_id)
                .with_type(target_type)
                .with_filters(filters)
                .with_sort(vec![("updated_at".to_string(), !self.sort_descending)]);
            vault
                .query_page(&query, Some(&owner))
                .map(|page| page.rows)
                .unwrap_or_default()
        };

        self.gallery_thumb_cid.clear();
        self.gallery_thumb_bytes = 0;
        let mut query_cards = Vec::with_capacity(query_rows.len());
        for doc in &query_rows {
            let mut card = doc_to_ui_card(doc);
            if let Some(binding) = vault.gallery_thumbnail_binding(doc) {
                card.thumbnail_cid = binding.cid.to_string();
                card.thumbnail_bytes = i32::try_from(binding.byte_len).unwrap_or(i32::MAX);
                if self.gallery_thumb_cid.is_empty() {
                    self.gallery_thumb_cid = card.thumbnail_cid.clone();
                    self.gallery_thumb_bytes = card.thumbnail_bytes;
                }
            }
            query_cards.push(card);
        }
        self.ui_query_objects = query_cards;

        let lanes = kanban_lane_defs(&self.group_by);
        let mut kanban_cols = Vec::with_capacity(lanes.len());
        for (col_name, color_hex) in lanes {
            let cards: Vec<KanbanCardContract> = self
                .ui_query_objects
                .iter()
                .filter(|card| query_group_key(card, &self.group_by).eq_ignore_ascii_case(col_name))
                .map(|card| KanbanCardContract {
                    object_id: card.id.clone(),
                    title: card.title.clone(),
                    subtitle: card.summary_props.clone(),
                    priority_tag: Some(card.priority.clone()),
                    due_timestamp_ms: None,
                    assignee_name: None,
                    thumbnail_cid: if card.thumbnail_cid.is_empty() {
                        None
                    } else {
                        Some(db_core::Blake3Hash::from_hex(&card.thumbnail_cid))
                    },
                    has_conflict: false,
                })
                .collect();
            kanban_cols.push(KanbanColumnContract {
                column_id: col_name.to_string(),
                header_title: col_name.to_string(),
                accent_color_token: color_hex.to_string(),
                cards,
                wip_limit: None,
            });
        }
        self.kanban = Some(KanbanBoardContract {
            view_id: format!("view-{}", self.selected_type_key),
            group_by_property: self.group_by.clone(),
            columns: kanban_cols,
            total_card_count: self.ui_query_objects.len() as u32,
        });
        self.radial_clock = Some(radial_clock_from_cards(
            &self.ui_query_objects,
            self.clock_minute_24h,
        ));

        // ShareGrant rows, UCAN direction tables, and generic Space groups.
        let grants = vault
            .list_share_grants(&active_space_id)
            .unwrap_or_default();
        self.sidebar.shared_data_badge_count = grants.iter().filter(|g| !g.revoked).count() as u32;
        let share = project_share_dashboard(
            vault,
            &grants,
            &spaces,
            &active_space_id,
            &self.selected_grant_id,
        );
        self.ui_share_grants = share.rows;
        self.ui_share_groups = share.groups;
        self.share_outbound_summary = share.outbound_summary;
        self.share_inbound_summary = share.inbound_summary;
        self.share_group_summary = share.group_summary;
        self.share_revoke_target = share.revoke_target;
        self.share_revoke_title = share.revoke_title;
        self.shared_data = Some(share.contract);

        let (schema_rows, schema_summary) =
            project_type_schema(vault, &active_space_id, &self.selected_type_key);
        self.ui_schema_properties = schema_rows;
        self.schema_property_summary = schema_summary;
        self.ui_templates = project_templates(vault, &active_space_id);
        self.ui_type_templates = project_type_templates(vault, &active_space_id);
        self.template_picker_object_id.clear();
        if !self.selected_template_id.is_empty()
            && !self
                .ui_templates
                .iter()
                .any(|card| card.id == self.selected_template_id)
        {
            self.selected_template_id.clear();
        }

        // Refresh active_object_card, active_object_properties, and active_object_blocks if editing an object
        if let Some(current_card) = &self.active_object_card {
            let obj_id = current_card.id.clone();
            if let Ok(Some(mut doc)) = vault.get_object(&obj_id) {
                // Ensure Automerge block list has at least 1 block
                let mut block_sm =
                    BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes)
                        .unwrap_or_else(|_| BlockTreeStateMachine::new());
                if block_sm.is_empty() {
                    let _ = block_sm.append_block(BlockNode::new(BlockKind::Paragraph {
                        text: String::new(),
                    }));
                    let new_bytes = block_sm.to_automerge_bytes();
                    if let Ok(updated_doc) = vault.save_object_automerge_bytes(&obj_id, new_bytes) {
                        doc = updated_doc;
                    }
                }

                self.active_object_card = Some(editor_card(&doc));
                self.sync_template_editing_flags(vault, &obj_id);
                self.active_object_properties =
                    build_ui_properties_for_doc(vault, &doc, &all_space_objs);
                self.active_object_property_rows =
                    property_rows_key(&self.active_object_properties);
                self.active_object_local_rows = local_rows_key(&self.active_object_properties);
                self.active_object_hidden_properties =
                    build_ui_hidden_properties(vault, &doc, &all_space_objs);
                refresh_active_shared_with(self, vault);
                self.active_object_type_id = vault
                    .type_object_by_key(&doc.space_id, doc.object_type.canonical_name())
                    .ok()
                    .flatten()
                    .map(|t| t.id)
                    .unwrap_or_default();
                self.set_active_header_layout(vault);
                self.active_object_description_visible = vault.type_description_visible_for_key(
                    &doc.space_id,
                    doc.object_type.canonical_name(),
                );
                self.active_object_revisions = build_ui_revisions(vault, &obj_id);
                self.fill_object_links(vault, &obj_id, &all_space_objs);
                self.set_active_blocks_from_sm(&mut block_sm);
                if self.offers_templates(&doc) {
                    self.template_picker_object_id = doc.id.clone();
                }
            } else {
                self.active_object_card = None;
                self.active_object_is_type_template = false;
                self.active_object_template_locked = false;
                self.active_object_properties.clear();
                self.active_object_hidden_properties.clear();
                self.active_object_property_rows.clear();
                self.active_object_local_rows.clear();
                self.active_shared_with_rows.clear();
                self.active_object_type_id.clear();
                self.reset_active_header_layout();
                self.active_object_links.clear();
                self.active_object_backlinks.clear();
                self.active_object_revisions.clear();
                self.clear_active_blocks();
                self.active_view_mode_str = "query_view".to_string();
            }
        }

        // Update TopBar breadcrumbs
        let active_space_name = spaces
            .iter()
            .find(|s| s.space_id == active_space_id)
            .map(|s| s.name.clone())
            .unwrap_or_else(|| "Personal Space".to_string());

        let on_page = self.active_view_mode_str == "query_view";
        let mut crumbs = vec![
            BreadcrumbSegment {
                object_id: active_space_id,
                label: active_space_name,
                icon_token: "home".to_string(),
            },
            if on_page && self.views_session.page_kind == "property" {
                BreadcrumbSegment {
                    object_id: self.views_session.owner_id.clone(),
                    label: self.views_session.page_title.clone(),
                    icon_token: "label".to_string(),
                }
            } else {
                BreadcrumbSegment {
                    object_id: self.selected_type_key.clone(),
                    label: self.selected_type_plural.clone(),
                    icon_token: "check_box".to_string(),
                }
            },
        ];
        if self.active_view_mode_str == "object_editor" {
            if let Some(card) = &self.active_object_card {
                crumbs.push(BreadcrumbSegment {
                    object_id: card.id.clone(),
                    label: card.title.clone(),
                    icon_token: "star".to_string(),
                });
            }
        }
        self.top_bar.breadcrumbs = crumbs;
        self.top_bar.active_view_mode = ViewLayout::from_query_tab(&self.active_view_tab);

        let saved_views = vault
            .query_objects(
                &self.sidebar.active_space_id,
                Some(&ObjectType::View),
                &[],
                Some(&owner),
            )
            .unwrap_or_default();
        self.saved_view_count = i32::try_from(saved_views.len()).unwrap_or(i32::MAX);
        if let Some(latest) = saved_views.first() {
            self.saved_view_name = latest.title().to_string();
        }
        self.sync_sprint19(vault);
        self.sync_sprint24(vault);
    }

    fn fill_object_links(
        &mut self,
        vault: &VaultManager,
        object_id: &str,
        space_docs: &[db_core::ObjectDoc],
    ) {
        let by_id: BTreeMap<&str, &db_core::ObjectDoc> = space_docs
            .iter()
            .map(|doc| (doc.id.as_str(), doc))
            .collect();
        let links = vault.links_of(object_id).unwrap_or_default();
        let backlinks = vault.backlinks_of(object_id).unwrap_or_default();
        let link_docs: Vec<&db_core::ObjectDoc> = links
            .iter()
            .filter_map(|id| by_id.get(id.as_str()).copied())
            .collect();
        let mut back_docs: Vec<&db_core::ObjectDoc> = backlinks
            .iter()
            .filter(|id| id.as_str() != object_id)
            .filter_map(|id| by_id.get(id.as_str()).copied())
            .collect();
        back_docs.sort_by(|left, right| {
            left.title()
                .cmp(&right.title())
                .then(left.id.cmp(&right.id))
        });
        let link_titles = link_docs
            .iter()
            .map(|d| d.title().to_string())
            .collect::<Vec<_>>()
            .join(",");
        let backlink_titles = back_docs
            .iter()
            .map(|d| d.title().to_string())
            .collect::<Vec<_>>()
            .join(",");
        self.links_panel_digest =
            format!("object:{object_id}|links:{link_titles}|backlinks:{backlink_titles}");
        self.active_object_links = link_docs.into_iter().map(doc_to_ui_card).collect();
        self.active_object_backlinks = back_docs.into_iter().map(doc_to_ui_card).collect();
    }

    /// Executes a `UiIntent` against the persistent `VaultManager` (SQLite WAL + Automerge `.am` files)
    /// and immediately refreshes the reactive `UiViewportSnapshot`.
    pub fn apply_intent_with_vault(&mut self, vault: &mut VaultManager, intent: &UiIntent) {
        match intent {
            UiIntent::SwitchSpace { space_id } => {
                self.sidebar.active_space_id = space_id.clone();
                self.active_object_card = None;
                self.active_view_mode_str = "query_view".to_string();
            }
            UiIntent::CreateSpace { name, is_private } => {
                if !name.trim().is_empty() {
                    if let Ok(cfg) = vault.create_space(name, *is_private) {
                        self.sidebar.active_space_id = cfg.space_id;
                        self.active_object_card = None;
                        self.active_view_mode_str = "query_view".to_string();
                    }
                }
            }
            UiIntent::SelectTypeSet { type_key } => {
                self.selected_type_key = type_key.clone();
                self.active_object_card = None;
                self.active_view_mode_str = "query_view".to_string();
                self.leave_views();
                if self.active_view_tab == "shared_data" {
                    self.active_view_tab = "table".to_string();
                }
            }
            UiIntent::CreateCustomType {
                name,
                default_properties_csv,
            } => {
                if !name.trim().is_empty() {
                    let props: Vec<String> = default_properties_csv
                        .split(',')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect();
                    if let Ok(layout) =
                        vault.create_custom_type(&self.sidebar.active_space_id, name, props)
                    {
                        self.selected_type_key = layout.object_type.canonical_name().to_string();
                        self.leave_views();
                        self.active_object_card = None;
                        self.active_view_mode_str = "query_view".to_string();
                    }
                }
            }
            UiIntent::CreateObject {
                type_key,
                title,
                initial_status,
            } => {
                let effective_key = if type_key.trim().is_empty() {
                    self.selected_type_key.clone()
                } else {
                    type_key.clone()
                };
                let obj_type =
                    vault.resolve_type_from_key(&self.sidebar.active_space_id, &effective_key);
                if let Ok(doc) = vault.create_object(
                    &self.sidebar.active_space_id,
                    obj_type,
                    title,
                    initial_status.as_deref(),
                ) {
                    // Seed initial empty paragraph block in Automerge
                    let mut sm = BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes)
                        .unwrap_or_else(|_| BlockTreeStateMachine::new());
                    if sm.is_empty() {
                        let _ = sm.append_block(BlockNode::new(BlockKind::Paragraph {
                            text: String::new(),
                        }));
                        let _ = vault.save_object_automerge_bytes(&doc.id, sm.to_automerge_bytes());
                    }
                    self.selected_type_key = doc.object_type.canonical_name().to_string();
                    self.active_object_card = Some(editor_card(&doc));
                    self.sync_template_editing_flags(vault, &doc.id);
                    if doc.object_type == ObjectType::Query {
                        self.open_query_object(vault, &doc);
                    } else if initial_status.is_none() {
                        // Only switch to object_editor automatically if created via global "+ New Object"
                        self.active_view_mode_str = "object_editor".to_string();
                    }
                }
            }
            UiIntent::OpenObject { object_id } => {
                if let Ok(Some(doc)) = vault.get_object(object_id) {
                    self.selected_type_key = doc.object_type.canonical_name().to_string();
                    self.active_object_card = Some(editor_card(&doc));
                    self.sync_template_editing_flags(vault, &doc.id);
                    if doc.object_type == ObjectType::Query {
                        self.open_query_object(vault, &doc);
                    } else {
                        self.active_view_mode_str = "object_editor".to_string();
                    }
                }
            }
            UiIntent::OpenSchemaPage { object_id } => {
                if let Ok(Some(doc)) = vault.get_object(object_id) {
                    self.open_schema_page(vault, &doc);
                }
            }
            UiIntent::DeleteObject { object_id } => {
                let _ = vault.delete_object(object_id);
                if self
                    .active_object_card
                    .as_ref()
                    .is_some_and(|c| &c.id == object_id)
                {
                    self.active_object_card = None;
                    self.active_view_mode_str = "query_view".to_string();
                }
            }
            UiIntent::UpdateObjectTitle {
                object_id,
                new_title,
            } => {
                let _ = vault.update_object_title(object_id, new_title);
            }
            UiIntent::ChangeObjectType {
                object_id,
                new_type_key,
            } => {
                let new_type =
                    vault.resolve_type_from_key(&self.sidebar.active_space_id, new_type_key);
                if let Ok(doc) = vault.change_object_type(object_id, new_type) {
                    self.selected_type_key = doc.object_type.canonical_name().to_string();
                }
            }
            UiIntent::UpdateObjectProperty {
                object_id,
                prop_key,
                prop_type,
                value,
                is_public,
            } => {
                let _ =
                    vault.set_object_property(object_id, prop_key, prop_type, value, *is_public);
            }
            UiIntent::TogglePropertyVisibility {
                object_id,
                prop_key,
            } => {
                let _ = vault.toggle_property_visibility(object_id, prop_key);
            }
            UiIntent::MovePropertyToType {
                object_id,
                prop_key,
            } => {
                let _ = move_property_to_type(vault, object_id, prop_key);
            }
            UiIntent::AddPropertyToObject {
                object_id,
                prop_name,
                prop_type,
                initial_value,
                is_public,
                save_to_type_schema,
            } => {
                if !prop_name.trim().is_empty() {
                    let _ = vault.add_property_to_object(
                        object_id,
                        prop_name,
                        prop_type,
                        initial_value,
                        *is_public,
                        *save_to_type_schema,
                    );
                }
            }
            UiIntent::UpdateBlockText {
                object_id,
                block_id,
                new_text,
            } => {
                if let Ok(Some(doc)) = vault.get_object(object_id) {
                    if let Ok(mut sm) =
                        BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes)
                    {
                        let _ = sm.update_block_text_or_slash(block_id, new_text);
                        let _ =
                            vault.save_object_automerge_bytes(object_id, sm.to_automerge_bytes());
                    }
                }
            }
            UiIntent::SplitOrInsertBlock {
                object_id,
                after_block_id,
            } => {
                if let Ok(Some(doc)) = vault.get_object(object_id) {
                    if let Ok(mut sm) =
                        BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes)
                    {
                        let _ = sm.split_or_insert_after(after_block_id);
                        let _ =
                            vault.save_object_automerge_bytes(object_id, sm.to_automerge_bytes());
                    }
                }
            }
            UiIntent::DeleteBlock {
                object_id,
                block_id,
            } => {
                if let Ok(Some(doc)) = vault.get_object(object_id) {
                    if let Ok(mut sm) =
                        BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes)
                    {
                        let _ = sm.delete_block_by_id(block_id);
                        if sm.is_empty() {
                            let _ = sm.append_block(BlockNode::new(BlockKind::Paragraph {
                                text: String::new(),
                            }));
                        }
                        let _ =
                            vault.save_object_automerge_bytes(object_id, sm.to_automerge_bytes());
                    }
                }
            }
            // Checklist lines (`BlockKind::TaskItem`) only flip `checked`. They
            // are not Task objects and must not touch Done or Status.
            UiIntent::ToggleBlockTodo {
                object_id,
                block_id,
            } => {
                if let Ok(Some(doc)) = vault.get_object(object_id) {
                    if let Ok(mut sm) =
                        BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes)
                    {
                        if let Ok(blocks) = sm.blocks() {
                            if let Some(idx) = blocks.iter().position(|b| b.id == *block_id) {
                                let updated_kind = match &blocks[idx].kind {
                                    BlockKind::TaskItem { text, checked } => BlockKind::TaskItem {
                                        text: text.clone(),
                                        checked: !checked,
                                    },
                                    other => BlockKind::TaskItem {
                                        text: other.text_content().unwrap_or("").to_string(),
                                        checked: true,
                                    },
                                };
                                let _ = sm.update_block(
                                    idx,
                                    BlockNode::with_id(block_id.clone(), updated_kind),
                                );
                                let _ = vault.save_object_automerge_bytes(
                                    object_id,
                                    sm.to_automerge_bytes(),
                                );
                            }
                        }
                    }
                }
            }
            UiIntent::SetBlockType {
                object_id,
                block_id,
                block_type,
            } => {
                if let Ok(Some(doc)) = vault.get_object(object_id) {
                    if let Ok(mut sm) =
                        BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes)
                    {
                        if let Ok(blocks) = sm.blocks() {
                            if let Some(idx) = blocks.iter().position(|b| b.id == *block_id) {
                                let current_txt =
                                    blocks[idx].kind.text_content().unwrap_or("").to_string();
                                let new_kind = kind_for_type_token(block_type, &current_txt)
                                    .unwrap_or(BlockKind::Paragraph { text: current_txt });
                                let _ = sm.update_block(
                                    idx,
                                    BlockNode::with_id(block_id.clone(), new_kind),
                                );
                                let _ = vault.save_object_automerge_bytes(
                                    object_id,
                                    sm.to_automerge_bytes(),
                                );
                            }
                        }
                    }
                }
            }
            UiIntent::ReorderBlock {
                object_id,
                from_index,
                to_index,
            } => {
                if let Ok(Some(doc)) = vault.get_object(object_id) {
                    if let Ok(mut sm) =
                        BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes)
                    {
                        let _ = sm.reorder_block(*from_index, *to_index);
                        let _ =
                            vault.save_object_automerge_bytes(object_id, sm.to_automerge_bytes());
                    }
                }
            }
            UiIntent::MergeEditorBlock {
                note_id,
                block_index,
            } => {
                if let Ok(Some(doc)) = vault.get_object(note_id) {
                    if let Ok(mut sm) =
                        BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes)
                    {
                        if sm.merge_with_previous(*block_index).is_ok() {
                            let _ =
                                vault.save_object_automerge_bytes(note_id, sm.to_automerge_bytes());
                        }
                    }
                }
            }
            UiIntent::SetViewMode { view_mode } => {
                self.active_view_mode_str = view_mode.clone();
                // Going back to a plain list leaves a type's or a property's own page.
                if view_mode == "query_view" && !self.views_session.page_kind.is_empty() {
                    self.leave_views();
                }
            }
            UiIntent::SetViewTab { view_tab } => {
                self.active_view_tab = view_tab.clone();
                self.active_view_mode_str = "query_view".to_string();
            }
            UiIntent::SetViewFilter {
                status_filter,
                sort_descending,
            } => {
                self.status_filter = status_filter.clone();
                self.sort_descending = *sort_descending;
            }
            UiIntent::SetGroupBy { group_by } => {
                self.group_by = group_by.clone();
            }
            UiIntent::CreateSavedView => {
                let space_id = self.sidebar.active_space_id.clone();
                let target = vault.resolve_type_from_key(&space_id, &self.selected_type_key);
                let mut filters = Vec::new();
                if self.status_filter != "All" && !self.status_filter.trim().is_empty() {
                    filters.push(FilterPredicate {
                        property_key: "status".to_string(),
                        operator: FilterOperator::Eq,
                        value: PropertyValue::Select(canonical_task_status_owned(
                            &self.status_filter,
                        )),
                    });
                }
                let view = ViewProperties {
                    view_id: String::new(),
                    name: format!("{} view", self.selected_type_name),
                    space_id,
                    layout_mode: LegacyViewMode::from_query_tab(&self.active_view_tab),
                    target_type: Some(target),
                    filters,
                    sorts: vec![SortRule {
                        property_key: "updated_at".to_string(),
                        order: if self.sort_descending {
                            SortOrder::Desc
                        } else {
                            SortOrder::Asc
                        },
                    }],
                    group_by: match self.group_by.as_str() {
                        "" | "none" => None,
                        other => Some(other.to_string()),
                    },
                };
                if let Ok(saved) = vault.save_query_view(&view) {
                    self.saved_view_name = saved.name;
                }
            }
            UiIntent::MoveCardStatus {
                object_id,
                new_status,
            }
            | UiIntent::MoveKanbanCard {
                object_id,
                target_column_id: new_status,
            } => {
                let _ = vault.set_object_property(object_id, "status", "select", new_status, true);
            }
            UiIntent::AdjustTimeBlock {
                object_id,
                start_minute_24h,
                duration_minutes,
            } => {
                self.clock_minute_24h = *start_minute_24h;
                let _ = vault.set_object_property(
                    object_id,
                    "start_minute_24h",
                    "number",
                    &start_minute_24h.to_string(),
                    true,
                );
                let _ = vault.set_object_property(
                    object_id,
                    "duration_minutes",
                    "number",
                    &duration_minutes.to_string(),
                    true,
                );
            }
            UiIntent::CreateShareGrant {
                object_id,
                target_space,
            } => {
                let _ = vault.create_share_grant(object_id, target_space);
            }
            UiIntent::RevokeShareGrant { grant_id } => {
                let _ = vault.revoke_share_grant(grant_id);
                self.selected_grant_id.clear();
            }
            UiIntent::ToggleSharedWithGrant {
                object_id,
                grant_id,
            } => {
                let on = vault
                    .shared_with(object_id)
                    .ok()
                    .and_then(|entries| {
                        entries
                            .into_iter()
                            .find(|e| e.grant_id == *grant_id)
                            .map(|e| {
                                matches!(
                                    vault.check_access(&e.grantee_key, object_id, false),
                                    Ok(db_core::AccessDecision::Allow { .. })
                                )
                            })
                    })
                    .unwrap_or(false);
                if on {
                    let _ = vault.exclude_object(grant_id, object_id);
                } else {
                    let _ = vault.restore_object(grant_id, object_id);
                }
            }
            UiIntent::SaveTypeSchema {
                type_key,
                property_name,
                property_format,
            } => {
                let key = if type_key.trim().is_empty() {
                    self.selected_type_key.clone()
                } else {
                    type_key.clone()
                };
                if !property_name.trim().is_empty() {
                    let _ = vault.add_type_schema_property(
                        &self.sidebar.active_space_id,
                        &key,
                        property_name,
                        property_format,
                    );
                }
            }
            UiIntent::SaveTemplate {
                name,
                target_type_key,
                block_lines,
            } => {
                if !name.trim().is_empty() {
                    let bytes = template_block_bytes(block_lines);
                    let reuse_id = self
                        .ui_templates
                        .iter()
                        .find(|card| {
                            card.id == self.selected_template_id
                                && card.name.eq_ignore_ascii_case(name.trim())
                        })
                        .map(|card| card.id.clone());
                    if let Ok(doc) = vault.save_template_bytes(
                        &self.sidebar.active_space_id,
                        reuse_id.as_deref(),
                        name,
                        target_type_key,
                        bytes,
                    ) {
                        self.selected_template_id = doc.id;
                    }
                }
            }
            UiIntent::ApplyTemplate { template_id } => {
                let mut id = template_id.clone();
                if id.trim().is_empty() {
                    id = self.selected_template_id.clone();
                }
                if id.trim().is_empty() {
                    id = self
                        .ui_templates
                        .first()
                        .map(|card| card.id.clone())
                        .unwrap_or_default();
                }
                if !id.trim().is_empty() {
                    if let Ok(doc) = vault.apply_template(&self.sidebar.active_space_id, &id, None)
                    {
                        self.selected_type_key = doc.object_type.canonical_name().to_string();
                        self.active_object_card = Some(editor_card(&doc));
                        self.sync_template_editing_flags(vault, &doc.id);
                        self.active_view_mode_str = "object_editor".to_string();
                        self.selected_template_id = id;
                    }
                }
            }
            UiIntent::SelectTemplate { template_id } => {
                self.selected_template_id = template_id.clone();
            }
            UiIntent::ResetVault => {
                if vault.reset_vault().is_ok() {
                    self.sidebar.active_space_id = "space-personal-vault".to_string();
                    self.selected_type_key = "task".to_string();
                    self.active_object_card = None;
                    self.active_object_properties.clear();
                    self.active_object_hidden_properties.clear();
                    self.active_object_property_rows.clear();
                    self.active_object_local_rows.clear();
                    self.active_object_local_rows.clear();
                    self.active_object_type_id.clear();
                    self.reset_active_header_layout();
                    self.clear_active_blocks();
                    self.active_view_mode_str = "query_view".to_string();
                    self.active_view_tab = "table".to_string();
                    self.status_filter = "All".to_string();
                    self.group_by = "status".to_string();
                    self.saved_view_name.clear();
                    self.saved_view_count = 0;
                    self.gallery_thumb_cid.clear();
                    self.gallery_thumb_bytes = 0;
                    self.clock_minute_24h = 540;
                }
            }
            UiIntent::FilterDock { query } => {
                if let Some(rail) = &mut self.dock {
                    rail.filter_query = query.clone();
                }
            }
            UiIntent::ToggleExtensionLibrary => {
                if let Some(ext) = &mut self.extension_library {
                    ext.is_open = !ext.is_open;
                }
            }
            UiIntent::MoveObjectToBin { object_id } => {
                let _ = vault.move_object_to_bin(object_id);
                if self
                    .active_object_card
                    .as_ref()
                    .is_some_and(|card| &card.id == object_id)
                {
                    self.active_object_card = None;
                    self.active_view_mode_str = "query_view".to_string();
                }
            }
            UiIntent::RestoreObjectFromBin { object_id } => {
                let _ = vault.restore_object_from_bin(object_id);
            }
            UiIntent::RestoreObjectRevision {
                object_id,
                revision_id,
            } => {
                let _ = vault.restore_object_history(object_id, revision_id);
            }
            UiIntent::CreateSelectOption {
                object_id,
                prop_key,
                name,
                is_public,
            } => {
                let _ = create_select_option(vault, object_id, prop_key, name, *is_public);
            }
            UiIntent::PurgeObjectFromBin { object_id } => {
                let _ = vault.purge_object_from_bin(object_id);
            }
            UiIntent::ToggleFavorite { object_id } => {
                let _ = apply_sidebar_intent(
                    vault,
                    &mut self.sidebar_session,
                    &SidebarIntent::ToggleFavorite {
                        object_id: object_id.clone(),
                    },
                    None,
                );
                let favorited = vault
                    .list_favorite_ids(&self.sidebar.active_space_id)
                    .unwrap_or_default()
                    .iter()
                    .any(|id| id == object_id);
                let _ = vault.set_object_property(
                    object_id,
                    "favorite",
                    "checkbox",
                    if favorited { "true" } else { "false" },
                    true,
                );
            }
            UiIntent::OpenSpaceOverview => {
                self.active_object_card = None;
                self.active_view_mode_str = "space_overview".to_string();
            }
            UiIntent::OpenView { view_id } => {
                if let Ok(Some(doc)) = vault.get_object(view_id) {
                    self.active_saved_view_id = view_id.clone();
                    self.active_object_card = None;
                    self.active_view_mode_str = "query_view".to_string();
                    let layout = doc
                        .public_properties
                        .get("layout_mode")
                        .and_then(PropertyValue::as_text)
                        .unwrap_or("table");
                    self.active_view_tab = view_tab_for_layout(layout).to_string();
                    if let Some(target) = doc
                        .public_properties
                        .get("target_type")
                        .and_then(PropertyValue::as_text)
                    {
                        if !target.is_empty() {
                            self.selected_type_key = target.to_string();
                        }
                    }
                }
            }
            UiIntent::OpenToolShortcut { tool_id } => {
                self.active_tool_id = tool_id.clone();
                self.active_view_mode_str = "tool".to_string();
            }
            UiIntent::Sprint18Edit {
                object_id,
                block_id,
                action,
                arg,
            } => {
                if let Ok(Some(doc)) = vault.get_object(object_id) {
                    if let Ok(mut editor) =
                        BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes)
                    {
                        let directory = query_object_directory(
                            vault,
                            &self.sidebar.active_space_id,
                            Some(&QueryCapability::owner()),
                        )
                        .unwrap_or_default();
                        let _ =
                            apply_sprint18_action(&mut editor, block_id, action, arg, &directory);
                        let _ = vault
                            .save_object_automerge_bytes(object_id, editor.to_automerge_bytes());
                    }
                }
            }
            UiIntent::SetSidebarViewMode { mode } => {
                if let Some(parsed) = SidebarViewMode::from_token(mode) {
                    let space_id = self.sidebar.active_space_id.clone();
                    let _ = vault.set_sidebar_view_mode(&space_id, parsed);
                }
            }
            UiIntent::OpenSidebarBento { bento_id } => {
                let space_id = self.sidebar.active_space_id.clone();
                if bento_id.is_empty() {
                    self.sprint19_bento_cursor += 1;
                } else if let Ok(bentos) = vault.list_sidebar_bentos(&space_id) {
                    if let Some(index) = bentos.iter().position(|bento| bento.id == *bento_id) {
                        self.sprint19_bento_cursor = index as i32 + 1;
                    }
                }
            }
            UiIntent::OpenSpaceConversation => {
                let space_id = self.sidebar.active_space_id.clone();
                let _ = vault.ensure_space_conversation(&space_id);
                self.sprint19_conversation_open = true;
            }
            UiIntent::MarkConversationRead => {
                let space_id = self.sidebar.active_space_id.clone();
                let _ = vault.mark_conversation_read(&space_id);
            }
            UiIntent::InstallTypeBundle { bundle_id } => {
                let space_id = self.sidebar.active_space_id.clone();
                let _ = vault.install_type_bundle(&space_id, bundle_id);
            }
            UiIntent::AttachOfflinePaste => {
                let _ = vault.take_staged_attach(db_core::ObjectFileSource::Paste);
            }
            UiIntent::AttachOfflineDrag => {
                let _ = vault.take_staged_attach(db_core::ObjectFileSource::Drag);
            }
            UiIntent::RaiseFileBudget => {
                let _ = vault.apply_staged_storage_budget();
            }
            UiIntent::RetryLimitedFile => {
                let _ = vault.retry_focused_limited();
            }
            UiIntent::ExportLinkGraph => {
                self.sprint24_graph_exported = true;
            }
            UiIntent::ObjectChrome { action, payload } => {
                if let Ok(view) =
                    vault.apply_object_chrome(&self.sidebar.active_space_id, action, payload)
                {
                    if view.editor_focused {
                        let capability = QueryCapability::owner();
                        if let Ok(docs) = vault.query_objects(
                            &self.sidebar.active_space_id,
                            None,
                            &[],
                            Some(&capability),
                        ) {
                            if let Some(doc) = docs.into_iter().find(|doc| doc.id == view.object_id)
                            {
                                self.selected_type_key =
                                    doc.object_type.canonical_name().to_string();
                                self.active_object_card = Some(editor_card(&doc));
                                self.sync_template_editing_flags(vault, &doc.id);
                                self.active_view_mode_str = "object_editor".to_string();
                            }
                        }
                    }
                }
            }
            UiIntent::Views(views_intent) => {
                if let Err(err) =
                    views::apply_views_intent(vault, &mut self.views_session, views_intent)
                {
                    self.views_session.last_error = err.to_string();
                }
                // Keep the query grid cards aligned with the active view page.
                if !self.views_session.row_ids_csv.is_empty() {
                    let capability = QueryCapability::owner();
                    let ids: Vec<&str> = self.views_session.row_ids_csv.split(',').collect();
                    if let Ok(docs) = vault.query_objects(
                        &self.sidebar.active_space_id,
                        None,
                        &[],
                        Some(&capability),
                    ) {
                        let mut cards = Vec::new();
                        for id in ids {
                            if let Some(doc) = docs.iter().find(|d| d.id == id) {
                                cards.push(doc_to_ui_card(doc));
                            }
                        }
                        if !cards.is_empty() {
                            self.ui_query_objects = cards;
                        }
                    }
                } else if self.views_session.empty {
                    self.ui_query_objects.clear();
                }
                // Map layout → legacy tab labels so existing shell chrome stays coherent.
                if self.active_view_tab != "shared_data" {
                    self.active_view_tab = match self.views_session.layout.as_str() {
                        "kanban" => "kanban".into(),
                        "gallery" => "gallery".into(),
                        _ => "table".into(),
                    };
                }
            }
            UiIntent::Schema(schema_intent) => {
                if let Err(err) = apply_schema_intent(vault, schema_intent) {
                    tracing::warn!("schema intent failed: {err}");
                }
            }
            UiIntent::Editor { object_id, op } => {
                // Vault-only ops (no BlockDoc mutation).
                if let EditorIntent::LinkWithoutBlock {
                    source_id,
                    target_id,
                } = op
                {
                    let _ = vault.link_without_block(
                        source_id,
                        target_id,
                        db_core::sprint28::LinkOrigin::Menu,
                        Some(&QueryCapability::owner()),
                    );
                    if let Ok(panel) =
                        vault.object_link_panel(source_id, Some(&QueryCapability::owner()))
                    {
                        let links = panel
                            .links
                            .iter()
                            .map(|d| d.title().to_string())
                            .collect::<Vec<_>>()
                            .join(",");
                        let backlinks = panel
                            .backlinks
                            .iter()
                            .map(|d| d.title().to_string())
                            .collect::<Vec<_>>()
                            .join(",");
                        self.links_panel_digest =
                            format!("object:{source_id}|links:{links}|backlinks:{backlinks}");
                    }
                } else if let Ok(Some(doc)) = vault.get_object(object_id) {
                    if let Ok(mut sm) =
                        BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes)
                    {
                        let mut undo = self.editor_undo.remove(object_id).unwrap_or_default();
                        let apply_result = {
                            let mut body = sm.block_doc();
                            let _ = ensure_editable_body(&mut body);
                            apply_editor_intent(&mut body, &mut undo, op)
                        };
                        self.editor_undo.insert(object_id.clone(), undo);
                        if let Ok(result) = apply_result {
                            if let Some(ref md) = result.clipboard_markdown {
                                self.editor_clipboard = md.clone();
                            }
                            if !result.find_hits.is_empty() {
                                self.editor_find_hits = result
                                    .find_hits
                                    .iter()
                                    .map(|(id, start, end)| format!("{id}:{start}-{end}"))
                                    .collect::<Vec<_>>()
                                    .join(";");
                            }
                            if let Some(ref tsv) = result.table_clipboard {
                                self.table_clipboard = tsv.clone();
                            }
                            if let Some((r, c)) = result.table_focus {
                                self.table_focus = format!("{object_id}:{r}:{c}");
                            }
                            if let Some(ref choice) = result.paste_choice {
                                self.paste_link_choice = choice.clone();
                            }
                            if result.links_panel_open {
                                self.links_panel_open = true;
                                if let Ok(panel) = vault
                                    .object_link_panel(object_id, Some(&QueryCapability::owner()))
                                {
                                    let links = panel
                                        .links
                                        .iter()
                                        .map(|d| d.title().to_string())
                                        .collect::<Vec<_>>()
                                        .join(",");
                                    let backlinks = panel
                                        .backlinks
                                        .iter()
                                        .map(|d| d.title().to_string())
                                        .collect::<Vec<_>>()
                                        .join(",");
                                    self.links_panel_digest = format!(
                                        "object:{object_id}|links:{links}|backlinks:{backlinks}"
                                    );
                                }
                            }
                            if let Some(ref focus) = result.toc_focus_id {
                                self.toc_focus_id = focus.clone();
                            }
                            if let Some(open_id) = result.open_object_id.clone() {
                                // Ensure date/<day> exists when a date mention is inserted.
                                if let Some(day_str) = open_id.strip_prefix("date/") {
                                    if let Ok(day) = db_core::CalendarDay::parse(day_str) {
                                        let space = self
                                            .active_object_card
                                            .as_ref()
                                            .map(|c| c.space_id.clone())
                                            .unwrap_or_else(|| {
                                                self.sidebar.active_space_id.clone()
                                            });
                                        let _ = vault.ensure_date_object(&space, &day);
                                    }
                                }
                            }
                            // Sprint 52 — sealed media / bookmark / inline view side effects.
                            let space = self
                                .active_object_card
                                .as_ref()
                                .map(|c| c.space_id.clone())
                                .unwrap_or_else(|| self.sidebar.active_space_id.clone());
                            {
                                let mut undo =
                                    self.editor_undo.remove(object_id).unwrap_or_default();
                                let fulfill = {
                                    let mut body = sm.block_doc();
                                    fulfill_pending_editor_ops(
                                        vault, &space, object_id, &mut body, &mut undo, &result,
                                    )
                                };
                                self.editor_undo.insert(object_id.clone(), undo);
                                if let Err(err) = fulfill {
                                    tracing::warn!("editor pending fulfill failed: {err}");
                                }
                            }
                            let link_targets = result.link_targets.clone();
                            let _ = vault
                                .save_object_automerge_bytes(object_id, sm.to_automerge_bytes());
                            // Merge mention / link targets into the Objects links property.
                            if !link_targets.is_empty() {
                                if let Ok(Some(fresh)) = vault.get_object(object_id) {
                                    let mut targets = match fresh.public_properties.get("links") {
                                        Some(
                                            db_core::PropertyValue::MultiSelect(ids)
                                            | db_core::PropertyValue::Objects(ids),
                                        ) => ids.clone(),
                                        Some(db_core::PropertyValue::Object(id))
                                            if !id.is_empty() =>
                                        {
                                            vec![id.clone()]
                                        }
                                        _ => Vec::new(),
                                    };
                                    for t in &link_targets {
                                        if !targets.iter().any(|x| x == t) {
                                            targets.push(t.clone());
                                        }
                                    }
                                    let _ = vault.set_object_links(object_id, &targets);
                                }
                            }
                            if let Ok(Some(updated)) = vault.get_object(object_id) {
                                let _ = vault.refill_object_links(&updated);
                            }
                        } else {
                            let _ = vault
                                .save_object_automerge_bytes(object_id, sm.to_automerge_bytes());
                        }
                    }
                }
            }
            UiIntent::Settings(settings_intent) => {
                match settings::apply_settings_intent(
                    Some(vault),
                    &mut self.settings_state,
                    settings_intent,
                ) {
                    Ok(Some(_)) => {
                        // Create/restore produced a vault in `settings_state.data_dir`.
                        // The shell owns swapping the live vault handle.
                        self.settings_state.vault_ready = true;
                    }
                    Ok(None) => {}
                    Err(err) => {
                        self.settings_state.last_error = err.to_string();
                        tracing::warn!("settings intent failed: {err}");
                    }
                }
            }
            UiIntent::Template(template_intent) => {
                if self.templates_session.space_id.is_empty() {
                    self.templates_session.space_id = self.sidebar.active_space_id.clone();
                }
                if let Err(err) =
                    apply_template_intent(vault, &mut self.templates_session, template_intent)
                {
                    self.templates_session.last_error = err.to_string();
                } else {
                    self.templates_session.last_error.clear();
                    // A new template opens in the editor (`CVS.SCM.220.201`).
                    if matches!(template_intent, TemplateIntent::NewForType { .. }) {
                        if let Ok(Some(doc)) =
                            vault.get_object(&self.templates_session.selected_template_id)
                        {
                            self.active_object_card = Some(editor_card(&doc));
                            self.sync_template_editing_flags(vault, &doc.id);
                            self.active_view_mode_str = "object_editor".to_string();
                        }
                    }
                }
                // Keep object chrome view aligned after ApplyChrome.
                self.object_chrome = vault.object_chrome_view(&self.sidebar.active_space_id);
            }
            UiIntent::Sidebar(sidebar_intent) => {
                let active_id = self.active_object_card.as_ref().map(|card| card.id.clone());
                if self.sidebar_session.space_id.is_empty() {
                    self.sidebar_session.space_id = self.sidebar.active_space_id.clone();
                }
                if let Err(err) = apply_sidebar_intent(
                    vault,
                    &mut self.sidebar_session,
                    sidebar_intent,
                    active_id.as_deref(),
                ) {
                    self.sidebar_session.last_error = err.to_string();
                }
                // Keep legacy create / favorite / bin intents aligned when sidebar mutates them.
                if let SidebarIntent::CreateObject { .. } = sidebar_intent {
                    if !self.sidebar_session.create_result_id.is_empty() {
                        if let Ok(Some(doc)) =
                            vault.get_object(&self.sidebar_session.create_result_id)
                        {
                            self.selected_type_key = doc.object_type.canonical_name().to_string();
                            self.active_object_card = Some(editor_card(&doc));
                            self.sync_template_editing_flags(vault, &doc.id);
                            if doc.object_type == ObjectType::Query {
                                self.open_query_object(vault, &doc);
                            } else {
                                self.active_view_mode_str = "object_editor".to_string();
                            }
                        }
                    }
                }
                if let SidebarIntent::SetSidebarMode { mode } = sidebar_intent {
                    self.sprint19_mode = mode.clone();
                }
                if matches!(
                    sidebar_intent,
                    SidebarIntent::OpenBento { .. }
                        | SidebarIntent::BentoFromOpenObject
                        | SidebarIntent::BentoFromDrop { .. }
                        | SidebarIntent::CycleBentoLayout { .. }
                        | SidebarIntent::SetBentoLayout { .. }
                ) {
                    self.sprint19_opened = self.sidebar_session.opened_bento.clone();
                }
                if let SidebarIntent::DropBlocks { .. } = sidebar_intent {
                    self.editor_drop_target = self.sidebar_session.drop_digest.clone();
                }
            }
            _ => {}
        }

        self.sync_with_vault(vault);
        self.object_chrome = vault.object_chrome_view(&self.sidebar.active_space_id);
        self.sidebar_session
            .refresh(vault, &self.sidebar.active_space_id);
    }

    fn open_query_object(&mut self, vault: &mut VaultManager, doc: &db_core::ObjectDoc) {
        self.active_view_mode_str = "query_view".to_string();
        self.views_session.owner_id = doc.id.clone();
        self.views_session.active_view_id.clear();
        self.views_session.offset = 0;
        let _ = vault.ensure_query_default_views(&doc.id);
        if let Err(err) = views::refresh_session(vault, &mut self.views_session) {
            self.views_session.last_error = err.to_string();
        }
    }

    fn leave_views(&mut self) {
        self.views_session.owner_id.clear();
        self.views_session.active_view_id.clear();
        self.views_session.needs_source = false;
        views::clear_page(&mut self.views_session);
    }

    fn open_schema_page(&mut self, vault: &mut VaultManager, doc: &db_core::ObjectDoc) {
        if !matches!(
            doc.object_type,
            ObjectType::TypeObject | ObjectType::PropertyObject
        ) {
            return;
        }
        let type_key = db_core::model::type_object::type_key_of(doc)
            .filter(|_| doc.object_type == ObjectType::TypeObject);
        if let Some(key) = type_key {
            self.selected_type_key = vault
                .resolve_type_from_key(&doc.space_id, &key)
                .canonical_name()
                .to_string();
        }
        self.active_object_card = None;
        self.active_view_mode_str = "query_view".to_string();
        if self.views_session.owner_id != doc.id {
            self.views_session = views::ViewsSession {
                owner_id: doc.id.clone(),
                ..Default::default()
            };
        }
        let opened = vault
            .ensure_schema_default_view(&doc.id)
            .and_then(|()| views::refresh_session(vault, &mut self.views_session));
        if let Err(err) = opened {
            self.views_session.last_error = err.to_string();
        }
    }

    fn sync_left_side_rail(
        &mut self,
        vault: &db_core::VaultManager,
        active_space_id: &str,
        all_space_objs: &[db_core::ObjectDoc],
    ) {
        let favorite_ids = vault.list_favorite_ids(active_space_id).unwrap_or_default();
        let mut favorites: Vec<UiNavLink> = favorite_ids
            .iter()
            .filter_map(|id| {
                all_space_objs
                    .iter()
                    .find(|doc| &doc.id == id)
                    .map(|doc| UiNavLink {
                        done: object_is_done(doc),
                        id: doc.id.clone(),
                        title: doc.title().to_string(),
                        detail: doc.object_type.display_name().to_string(),
                    })
            })
            .collect();
        if favorites.is_empty() {
            favorites = all_space_objs
                .iter()
                .filter(|doc| {
                    matches!(
                        doc.public_properties.get("favorite"),
                        Some(PropertyValue::Boolean(true))
                    )
                })
                .map(|doc| UiNavLink {
                    done: object_is_done(doc),
                    id: doc.id.clone(),
                    title: doc.title().to_string(),
                    detail: doc.object_type.display_name().to_string(),
                })
                .collect();
        }
        self.sidebar.favorites = favorites
            .iter()
            .map(|link| {
                let object_type = all_space_objs
                    .iter()
                    .find(|doc| doc.id == link.id)
                    .map(|doc| doc.object_type.clone())
                    .unwrap_or(ObjectType::Note);
                SidebarObjectLinkItem {
                    object_id: link.id.clone(),
                    title: link.title.clone(),
                    object_type,
                    icon_token: "star".to_string(),
                    is_completed: false,
                }
            })
            .collect();
        self.sidebar.pinned_objects = favorites.iter().map(|link| link.id.clone()).collect();

        let mut pinned: Vec<UiNavLink> = all_space_objs
            .iter()
            .filter(|doc| {
                matches!(
                    doc.public_properties.get("pinned"),
                    Some(PropertyValue::Boolean(true))
                )
            })
            .map(|doc| UiNavLink {
                done: object_is_done(doc),
                id: doc.id.clone(),
                title: doc.title().to_string(),
                detail: doc.object_type.display_name().to_string(),
            })
            .collect();
        pinned.sort_by(|a, b| {
            a.title
                .to_lowercase()
                .cmp(&b.title.to_lowercase())
                .then(a.id.cmp(&b.id))
        });
        self.ui_space_pinned = pinned;

        let saved_views: Vec<UiNavLink> = all_space_objs
            .iter()
            .filter(|doc| doc.object_type == ObjectType::View)
            .map(|doc| {
                let layout = doc
                    .public_properties
                    .get("layout_mode")
                    .and_then(PropertyValue::as_text)
                    .unwrap_or("table");
                UiNavLink {
                    done: false,
                    id: doc.id.clone(),
                    title: doc.title().to_string(),
                    detail: view_tab_for_layout(layout).to_string(),
                }
            })
            .collect();
        self.sidebar.views = all_space_objs
            .iter()
            .filter(|doc| doc.object_type == ObjectType::View)
            .map(|doc| {
                let layout = doc
                    .public_properties
                    .get("layout_mode")
                    .and_then(PropertyValue::as_text)
                    .unwrap_or("table");
                let tab = view_tab_for_layout(layout);
                SidebarViewItem {
                    view_id: doc.id.clone(),
                    title: doc.title().to_string(),
                    layout_mode: layout_mode_from_tab(tab),
                    badge_count: 0,
                    is_pinned: true,
                }
            })
            .collect();

        let tools: Vec<UiNavLink> = vault
            .list_spaces()
            .unwrap_or_default()
            .into_iter()
            .find(|space| space.space_id == active_space_id)
            .map(|space| {
                space
                    .installed_packs
                    .into_iter()
                    .map(|tool_id| UiNavLink {
                        done: false,
                        id: tool_id.clone(),
                        title: tool_id,
                        detail: "installed".to_string(),
                    })
                    .collect()
            })
            .unwrap_or_default();

        let bin_items = vault.list_bin_items(active_space_id).unwrap_or_default();
        let bin_deleted_at: Vec<i64> = bin_items.iter().map(|entry| entry.deleted_at).collect();
        let removals: Vec<UiRemovalRow> = vault
            .list_removal_history(active_space_id)
            .unwrap_or_default()
            .into_iter()
            .map(|entry| UiRemovalRow {
                id: entry.removal_id,
                title: entry.object_title,
                kind: entry.object_type.display_name().to_string(),
                removed_label: bin_deleted_label(entry.removed_at),
                removed_at: entry.removed_at,
                removed_by: entry.removed_by,
                permanent: entry.permanent,
            })
            .collect();
        let bin_deleted: Vec<String> = bin_items
            .iter()
            .map(|entry| bin_deleted_label(entry.deleted_at))
            .collect();
        let bin: Vec<UiNavLink> = bin_items
            .into_iter()
            .map(|entry| UiNavLink {
                done: false,
                id: entry.object_id,
                title: entry.object_title,
                detail: entry.object_type.display_name().to_string(),
            })
            .collect();
        self.sidebar.bin_item_count = bin.len() as u32;

        self.space_favorites_summary = nav_summary(&favorites);
        self.space_saved_views_summary = nav_summary(&saved_views);
        self.space_tools_summary = nav_summary(&tools);
        self.space_bin_summary = nav_summary(&bin);
        self.ui_space_favorites = favorites;
        self.ui_space_saved_views = saved_views;
        self.ui_space_tools = tools;
        self.ui_space_bin = bin;
        self.ui_space_bin_deleted = bin_deleted;
        self.ui_space_bin_deleted_at = bin_deleted_at;
        self.ui_space_removals = removals;
    }
}

/// The Bin's "Deleted" column: "Dec 1" this year, "Dec 1, 2025" before it.
/// Saved versions of one object, newest first, with a day heading on the first row of
/// each day (`CVS.BLK.160.101.DSK`).
pub fn build_ui_revisions(vault: &VaultManager, object_id: &str) -> Vec<UiRevision> {
    use chrono::{Datelike, Duration, Local, TimeZone};
    let Ok(history) = vault.list_object_history(object_id) else {
        return Vec::new();
    };
    let today = Local::now().date_naive();
    let mut rows = Vec::new();
    let mut last_day = String::new();
    for (n, revision) in history.iter().rev().enumerate() {
        let Some(when) = Local.timestamp_millis_opt(revision.created_at).single() else {
            continue;
        };
        let date = when.date_naive();
        let day = if date == today {
            "Today".to_string()
        } else if date + Duration::days(1) == today {
            "Yesterday".to_string()
        } else if date.year() == today.year() {
            when.format("%b %-d").to_string()
        } else {
            when.format("%b %-d, %Y").to_string()
        };
        let day_label = if day == last_day {
            String::new()
        } else {
            last_day = day.clone();
            day
        };
        rows.push(UiRevision {
            id: revision.revision_id.clone(),
            day_label,
            time_label: when.format("%-I:%M %p").to_string(),
            summary: revision.summary.clone(),
            current: n == 0,
        });
    }
    rows
}

fn bin_deleted_label(deleted_at_ms: i64) -> String {
    use chrono::{Datelike, Local, TimeZone};
    match Local.timestamp_millis_opt(deleted_at_ms).single() {
        Some(when) if when.year() == Local::now().year() => when.format("%b %-d").to_string(),
        Some(when) => when.format("%b %-d, %Y").to_string(),
        None => String::new(),
    }
}

impl UiViewportSnapshot {
    pub(crate) fn sync_template_editing_flags(&mut self, vault: &VaultManager, object_id: &str) {
        let legacy_system_template = vault
            .get_object(object_id)
            .ok()
            .flatten()
            .is_some_and(|doc| doc.object_type == db_core::ObjectType::Template);
        self.active_object_is_type_template =
            vault.object_is_filed_type_template(object_id) || legacy_system_template;
        self.active_object_template_locked = if self.active_object_is_type_template {
            vault.template_is_locked(object_id).unwrap_or(false)
        } else {
            false
        };
    }

    fn sync_sprint19(&mut self, vault: &VaultManager) {
        let space_id = self.sidebar.active_space_id.clone();
        let cursor = self.sprint19_bento_cursor;
        let conversation_open = self.sprint19_conversation_open;

        self.sprint19_mode = vault
            .sidebar_view_mode(&space_id)
            .map(|mode| mode.as_token().to_string())
            .unwrap_or_else(|_| "bentos".to_string());
        self.sidebar.sidebar_view_mode =
            SidebarViewMode::from_token(&self.sprint19_mode).unwrap_or(SidebarViewMode::Bentos);

        let bentos = vault.list_sidebar_bentos(&space_id).unwrap_or_default();
        self.sprint19_bentos = bentos
            .iter()
            .map(|bento| UiNavLink {
                done: false,
                id: bento.id.clone(),
                title: bento.title.clone(),
                detail: bento.kind.as_str().to_string(),
            })
            .collect();
        if cursor > 0 && !bentos.is_empty() {
            let index = (cursor as usize - 1) % bentos.len();
            self.sprint19_opened = vault
                .open_sidebar_bento(&space_id, &bentos[index].id)
                .unwrap_or_else(|err| format!("open-error:{err}"));
        } else {
            self.sprint19_opened = vault
                .sidebar_bento_kinds_label(&space_id)
                .unwrap_or_else(|_| "ready:".to_string());
        }

        let favorites = vault.list_account_favorites().unwrap_or_default();
        self.sprint19_favorites = favorites
            .iter()
            .map(|node| UiNavLink {
                done: false,
                id: node.id.clone(),
                title: node.title.clone(),
                detail: if node.is_folder {
                    "folder".to_string()
                } else {
                    "link".to_string()
                },
            })
            .collect();
        let pin_titles = self
            .ui_space_favorites
            .iter()
            .map(|link| link.title.clone())
            .collect::<Vec<_>>();
        self.sprint19_favorites_value = vault
            .account_favorites_label(&pin_titles)
            .unwrap_or_else(|_| format!("space-pins:{}", pin_titles.join(",")));

        self.sprint19_conversation_id = vault
            .space_conversation_label(&space_id)
            .unwrap_or_else(|_| "count:0".to_string());
        let messages = vault
            .list_conversation_messages(&space_id)
            .unwrap_or_default();
        self.sprint19_messages = messages
            .iter()
            .map(|message| UiNavLink {
                done: false,
                id: message.id.clone(),
                title: message.author.clone(),
                detail: message.body.clone(),
            })
            .collect();
        self.sprint19_messages_value = vault
            .conversation_layout_label(&space_id)
            .unwrap_or_else(|_| "unread:0".to_string());
        self.sprint19_unread = vault.conversation_unread_count(&space_id).unwrap_or(0);

        self.sprint19_bundle_value = vault.bundle_status_label(&space_id).unwrap_or_default();
        self.sprint19_bundle_installed = self.sprint19_bundle_value.contains("installed:");

        self.sprint19_bento_cursor = cursor;
        self.sprint19_conversation_open = conversation_open;
    }

    fn sync_sprint24(&mut self, vault: &VaultManager) {
        let space_id = self.sidebar.active_space_id.clone();
        let owner = QueryCapability::owner();
        let focus = vault.focused_object_id().unwrap_or_default();
        let files = if focus.is_empty() {
            Vec::new()
        } else {
            vault.list_object_files(&focus).unwrap_or_default()
        };
        self.sprint24_files = files
            .iter()
            .map(|file| UiNavLink {
                done: false,
                id: file.file_id.clone(),
                title: file.name.clone(),
                detail: file.status.as_str().to_string(),
            })
            .collect();
        self.sprint24_file_list = vault
            .focused_file_list_label()
            .unwrap_or_else(|_| "count:0".to_string());
        self.sprint24_attach = vault
            .focused_attach_label()
            .unwrap_or_else(|_| "offline|stored:0|sending:0|limited:0|retry:waiting".to_string());
        let graph = vault
            .export_link_graph_label(&space_id, Some(&owner))
            .unwrap_or_else(|_| "nodes:0|edges:0".to_string());
        self.sprint24_graph = if self.sprint24_graph_exported {
            format!("{graph}|exported")
        } else {
            graph
        };
    }
}

/// Types the left rail always lists, even with no objects (Figma `left-side-rail/default`).
const DEFAULT_RAIL_TYPES: [&str; 11] = [
    "bookmark",
    "book",
    "collection",
    "file",
    "image",
    "items",
    "movie",
    "note",
    "profile",
    "query",
    "task",
];

fn nav_summary(links: &[UiNavLink]) -> String {
    if links.is_empty() {
        "0".to_string()
    } else {
        let titles = links
            .iter()
            .map(|link| link.title.as_str())
            .collect::<Vec<_>>()
            .join("|");
        format!("{}:{titles}", links.len())
    }
}

fn view_tab_for_layout(layout: &str) -> &'static str {
    match layout {
        "kanban" => "kanban",
        "timeline" | "timeline24h" => "timeline",
        "gallery" => "gallery",
        _ => "table",
    }
}

fn layout_mode_from_tab(tab: &str) -> LegacyViewMode {
    match tab {
        "kanban" => LegacyViewMode::Kanban,
        "timeline" => LegacyViewMode::Timeline24h,
        "double_entry_ledger" => LegacyViewMode::DoubleEntryLedger,
        "receipt_inspector" => LegacyViewMode::ReceiptInspector,
        "invoice_preview" => LegacyViewMode::InvoicePreview,
        "roadmap_voting" => LegacyViewMode::RoadmapVoting,
        _ => LegacyViewMode::Table,
    }
}

struct ShareProjection {
    rows: Vec<UiShareGrantRow>,
    groups: Vec<UiShareSpaceGroup>,
    outbound_summary: String,
    inbound_summary: String,
    group_summary: String,
    revoke_target: String,
    revoke_title: String,
    contract: SharedDataDashboardContract,
}

fn project_share_dashboard(
    vault: &VaultManager,
    grants: &[db_core::ShareGrant],
    spaces: &[db_core::SpaceConfig],
    active_space_id: &str,
    selected_grant_id: &str,
) -> ShareProjection {
    let mut rows = Vec::with_capacity(grants.len());
    let mut outbound_contract = Vec::new();
    let mut inbound_contract = Vec::new();
    let mut revoked_contract = Vec::new();
    let mut grouped: BTreeMap<String, (String, Vec<String>)> = BTreeMap::new();

    for grant in grants {
        let doc = vault.get_object(&grant.object_id).ok().flatten();
        let object_title = doc
            .as_ref()
            .map(|object| object.title().to_string())
            .unwrap_or_else(|| grant.object_id.clone());
        let object_type = doc
            .as_ref()
            .map(|object| object.object_type.clone())
            .unwrap_or(ObjectType::Note);
        let outbound = grant.source_space == active_space_id;
        let direction = if outbound {
            ShareDirection::OutboundFromVault
        } else {
            ShareDirection::InboundToVault
        };
        let contract_row = SharedGrantRowContract {
            grant_id: grant.grant_id.clone(),
            object_id: grant.object_id.clone(),
            object_title: object_title.clone(),
            object_type,
            direction,
            source_space: grant.source_space.clone(),
            target_space: grant.target_space.clone(),
            exported_public_properties: grant.shared_properties.clone(),
            redacted_private_count: doc
                .as_ref()
                .map(|object| object.private_properties.len() as u32)
                .unwrap_or(0),
            ucan_token_cid: grant.ucan_token_cid.clone(),
            revoked: grant.revoked,
            created_at_ms: grant.created_at,
        };
        if grant.revoked {
            revoked_contract.push(contract_row);
        } else if outbound {
            outbound_contract.push(contract_row);
        } else {
            inbound_contract.push(contract_row);
        }

        rows.push(UiShareGrantRow {
            grant_id: grant.grant_id.clone(),
            object_id: grant.object_id.clone(),
            object_title: object_title.clone(),
            source_space: grant.source_space.clone(),
            target_space: grant.target_space.clone(),
            visibility_label: "UCAN share".to_string(),
            ucan_cid: grant.ucan_token_cid.clone(),
            revoked: grant.revoked,
        });

        let counterparty = if outbound {
            grant.target_space.as_str()
        } else {
            grant.source_space.as_str()
        };
        let label = generic_space_label(counterparty, spaces);
        grouped
            .entry(counterparty.to_string())
            .or_insert_with(|| (label, Vec::new()))
            .1
            .push(object_title);
    }

    let outbound_summary = share_direction_summary(&rows, active_space_id, true);
    let inbound_summary = share_direction_summary(&rows, active_space_id, false);
    let mut groups: Vec<UiShareSpaceGroup> = grouped
        .into_iter()
        .map(|(space_id, (label, titles))| UiShareSpaceGroup {
            space_id,
            grant_count: titles.len() as i32,
            object_titles: titles.join(", "),
            label,
        })
        .collect();
    groups.sort_by(|left, right| {
        left.label
            .cmp(&right.label)
            .then(left.space_id.cmp(&right.space_id))
    });
    let group_summary = if groups.is_empty() {
        "none".to_string()
    } else {
        groups
            .iter()
            .map(|group| format!("{} · {}", group.label, group.object_titles))
            .collect::<Vec<_>>()
            .join(" | ")
    };
    let revoke_target = revoke_target_id(&rows, active_space_id, selected_grant_id);
    let revoke_title = rows
        .iter()
        .find(|row| row.grant_id == revoke_target)
        .map(|row| row.object_title.clone())
        .unwrap_or_default();

    ShareProjection {
        rows,
        groups,
        outbound_summary,
        inbound_summary,
        group_summary,
        revoke_target,
        revoke_title,
        contract: SharedDataDashboardContract {
            active_outbound_grants: outbound_contract,
            active_inbound_grants: inbound_contract,
            revoked_audit_log: revoked_contract,
        },
    }
}

fn generic_space_label(space_id: &str, spaces: &[db_core::SpaceConfig]) -> String {
    match spaces.iter().find(|space| space.space_id == space_id) {
        Some(space) => format!("Space · {}", space.name),
        None => "Space".to_string(),
    }
}

fn share_direction_summary(
    rows: &[UiShareGrantRow],
    active_space_id: &str,
    outbound: bool,
) -> String {
    let titles: Vec<String> = rows
        .iter()
        .filter(|row| {
            if outbound {
                row.source_space == active_space_id
            } else {
                row.target_space == active_space_id && row.source_space != active_space_id
            }
        })
        .map(|row| format!("{} · UCAN {}", row.object_title, row.ucan_cid))
        .collect();
    if titles.is_empty() {
        "none".to_string()
    } else {
        titles.join(" | ")
    }
}

fn revoke_target_id(
    rows: &[UiShareGrantRow],
    active_space_id: &str,
    selected_grant_id: &str,
) -> String {
    if let Some(row) = rows
        .iter()
        .find(|row| row.grant_id == selected_grant_id && !row.revoked)
    {
        return row.grant_id.clone();
    }
    if let Some(row) = rows
        .iter()
        .find(|row| !row.revoked && row.source_space == active_space_id)
    {
        return row.grant_id.clone();
    }
    rows.iter()
        .find(|row| !row.revoked)
        .map(|row| row.grant_id.clone())
        .unwrap_or_default()
}

fn project_type_schema(
    vault: &VaultManager,
    space_id: &str,
    type_key: &str,
) -> (Vec<UiSchemaProperty>, String) {
    let layouts = vault.list_types_with_counts(space_id).unwrap_or_default();
    let Some((layout, _)) = layouts
        .iter()
        .find(|(layout, _)| layout.object_type.canonical_name() == type_key)
    else {
        return (Vec::new(), "none".to_string());
    };
    let registered = vault
        .indexer()
        .list_registered_properties(space_id)
        .unwrap_or_default();
    let rows = layout
        .panel_properties
        .iter()
        .map(|key| {
            let registered = registered.iter().find(|property| &property.key == key);
            UiSchemaProperty {
                key: key.clone(),
                name: registered
                    .map(|property| property.name.clone())
                    .unwrap_or_else(|| key.clone()),
                format: registered
                    .map(|property| property_format_token(&property.format).to_string())
                    .unwrap_or_else(|| "text".to_string()),
                required: false,
                is_public: true,
            }
        })
        .collect::<Vec<_>>();
    let summary = if rows.is_empty() {
        "none".to_string()
    } else {
        rows.iter()
            .map(|row| format!("{}:{}", row.key, row.format))
            .collect::<Vec<_>>()
            .join("|")
    };
    (rows, summary)
}

fn property_format_token(format: &PropertyFormat) -> &'static str {
    match format {
        PropertyFormat::Text => "text",
        PropertyFormat::Number => "number",
        PropertyFormat::Select | PropertyFormat::MultiSelect => "select",
        PropertyFormat::Date => "date",
        PropertyFormat::FilesMedia
        | PropertyFormat::Url
        | PropertyFormat::Email
        | PropertyFormat::Phone => "text",
        PropertyFormat::Checkbox => "checkbox",
        PropertyFormat::Objects => "object",
        PropertyFormat::ShortText => "short_text",
        PropertyFormat::LongText => "long_text",
        PropertyFormat::Markdown => "markdown",
    }
}

/// Types a person creates objects of from the New object dialog (CVS.BLK.400.201).
fn is_creatable_type(object_type: &ObjectType, hidden: bool) -> bool {
    if hidden {
        return false;
    }
    !matches!(
        object_type,
        ObjectType::Template
            | ObjectType::TypeObject
            | ObjectType::PropertyObject
            | ObjectType::OptionObject
            | ObjectType::MemberObject
            | ObjectType::ShareGrant
            | ObjectType::View
            | ObjectType::Connector
            | ObjectType::Pack
            | ObjectType::Agent
            | ObjectType::MediaFile
            | ObjectType::File
            | ObjectType::Image
            | ObjectType::Audio
            | ObjectType::Video
    )
}

fn project_templates(vault: &VaultManager, space_id: &str) -> Vec<UiTemplateCard> {
    let owner = QueryCapability::owner();
    let mut cards = vault
        .query_objects(space_id, Some(&ObjectType::Template), &[], Some(&owner))
        .unwrap_or_default()
        .into_iter()
        .map(|doc| UiTemplateCard {
            target_type: doc
                .public_properties
                .get("target_type")
                .and_then(db_core::PropertyValue::as_text)
                .unwrap_or("note")
                .to_string(),
            block_preview: template_block_preview(&doc.automerge_bytes),
            name: doc.title().to_string(),
            id: doc.id,
        })
        .collect::<Vec<_>>();
    cards.sort_by(|left, right| left.name.cmp(&right.name).then(left.id.cmp(&right.id)));
    cards
}

fn project_type_templates(vault: &VaultManager, space_id: &str) -> Vec<UiTemplateCard> {
    vault
        .list_space_templates(space_id)
        .unwrap_or_default()
        .iter()
        .map(|doc| UiTemplateCard {
            id: doc.id.clone(),
            name: templates::template_name(doc),
            target_type: doc.object_type.canonical_name().to_string(),
            block_preview: template_card_preview(doc),
        })
        .collect()
}

fn template_lines(raw: &str) -> Vec<&str> {
    raw.split(['\n', '|'])
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect()
}

fn kind_from_template_line(line: &str) -> BlockKind {
    let trimmed = line.trim();
    if let Some(kind) = kind_from_slash(trimmed) {
        return kind;
    }
    if let Some(rest) = trimmed.strip_prefix("/h1") {
        BlockKind::Heading {
            level: 1,
            text: rest.trim().to_string(),
        }
    } else if let Some(rest) = trimmed.strip_prefix("/h2") {
        BlockKind::Heading {
            level: 2,
            text: rest.trim().to_string(),
        }
    } else if let Some(rest) = trimmed.strip_prefix("/todo") {
        BlockKind::TaskItem {
            text: rest.trim().to_string(),
            checked: false,
        }
    } else if let Some(rest) = trimmed.strip_prefix("/code") {
        BlockKind::Code {
            language: "text".to_string(),
            code: rest.trim().to_string(),
        }
    } else if let Some(rest) = trimmed.strip_prefix("/embed") {
        BlockKind::ObjectEmbed {
            target_object_id: rest.trim().to_string(),
            display_mode: "card".to_string(),
        }
    } else if let Some(rest) = trimmed.strip_prefix("/text") {
        BlockKind::Paragraph {
            text: rest.trim().to_string(),
        }
    } else {
        BlockKind::Paragraph {
            text: trimmed.to_string(),
        }
    }
}

fn line_from_block(kind: &BlockKind) -> String {
    template_line(kind)
}

fn template_block_bytes(raw: &str) -> Vec<u8> {
    let mut machine = BlockTreeStateMachine::new();
    for line in template_lines(raw) {
        let _ = machine.append_block(BlockNode::new(kind_from_template_line(line)));
    }
    if machine.is_empty() {
        let _ = machine.append_block(BlockNode::new(BlockKind::Paragraph {
            text: String::new(),
        }));
    }
    machine.to_automerge_bytes()
}

/// SHL.RAL.330.101 — the start of a template's body for its card: the `body` property
/// when it has one, otherwise its blocks. At most three non-empty lines.
pub fn template_card_preview(doc: &db_core::ObjectDoc) -> String {
    let text = doc
        .public_properties
        .get("body")
        .and_then(db_core::PropertyValue::as_text)
        .map(str::to_string)
        .filter(|body| !body.trim().is_empty())
        .unwrap_or_else(|| template_block_preview(&doc.automerge_bytes));
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .take(3)
        .collect();
    let mut out = lines.join("\n");
    if out.chars().count() > 140 {
        out = out.chars().take(139).collect::<String>() + "…";
    }
    out
}

fn template_block_preview(bytes: &[u8]) -> String {
    let Ok(machine) = BlockTreeStateMachine::from_automerge_bytes(bytes) else {
        return String::new();
    };
    machine
        .blocks()
        .unwrap_or_default()
        .iter()
        .map(|block| line_from_block(&block.kind))
        .filter(|line| !line.trim().is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

/// The card for the object open in the editor. The editor shows "Untitled" as a
/// placeholder only, so the title field holds the stored name, which stays empty
/// until the person types one (CNTRL-F-008).
fn editor_card(doc: &db_core::ObjectDoc) -> UiObjectCard {
    let mut card = doc_to_ui_card(doc);
    card.title = doc.stored_title().to_string();
    card
}

pub fn doc_to_ui_card(doc: &db_core::ObjectDoc) -> UiObjectCard {
    let title = doc.title().to_string();
    // A note or page has no Status / Priority (CNTRL-F-008), so its card shows none
    // instead of the task defaults, unless one was set on the object itself.
    let has_property = |key: &str| {
        doc.public_properties.contains_key(key) || doc.private_properties.contains_key(key)
    };
    let status = if has_property("status") || doc.object_type.property_applies("status") {
        db_core::doc_status(doc)
    } else {
        String::new()
    };
    let priority = match doc.public_properties.get("priority") {
        Some(PropertyValue::Select(s)) | Some(PropertyValue::Text(s)) => s.clone(),
        _ if doc.object_type.property_applies("priority") => "Medium".to_string(),
        _ => String::new(),
    };
    let start_minute_24h = match doc.public_properties.get("start_minute_24h") {
        Some(PropertyValue::Number(n)) => *n as i32,
        _ => 540,
    };
    let duration_minutes = match doc.public_properties.get("duration_minutes") {
        Some(PropertyValue::Number(n)) => *n as i32,
        _ => 60,
    };

    let mut summary_parts = Vec::new();
    for (k, v) in &doc.public_properties {
        if k == "title" || k == "status" || k == "priority" {
            continue;
        }
        summary_parts.push(format!("{k}: {}", format_prop_value(v)));
    }
    for k in doc.private_properties.keys() {
        summary_parts.push(format!("🔒 {k}"));
    }
    let summary_props = if summary_parts.is_empty() {
        format!("Type: {}", doc.object_type.display_name())
    } else {
        summary_parts.join(" · ")
    };

    let updated_dt = chrono::DateTime::from_timestamp_millis(doc.updated_at)
        .map(|dt| dt.format("%Y-%m-%d %H:%M").to_string())
        .unwrap_or_else(|| "just now".to_string());

    UiObjectCard {
        id: doc.id.clone(),
        space_id: doc.space_id.clone(),
        title,
        type_key: doc.object_type.canonical_name().to_string(),
        type_name: doc.object_type.display_name().to_string(),
        status,
        priority,
        updated_at_label: updated_dt,
        summary_props,
        is_private: doc.visibility == Visibility::Private || !doc.private_properties.is_empty(),
        start_minute_24h,
        duration_minutes,
        thumbnail_cid: String::new(),
        thumbnail_bytes: 0,
        is_done: vault_is_done(doc),
    }
}

/// CVS.BLK.140.006 — true when the object's Done checkbox is ticked, whether the
/// `done` property is kept public or private.
pub fn object_is_done(doc: &db_core::ObjectDoc) -> bool {
    vault_is_done(doc)
}

fn kanban_lane_defs(group_by: &str) -> Vec<(&'static str, &'static str)> {
    match group_by {
        "priority" => vec![
            ("Low", "#3B82F6"),
            ("Medium", "#8B5CF6"),
            ("High", "#F59E0B"),
        ],
        "none" => vec![("All", "#14B8A6")],
        _ => vec![
            (TASK_STATUS_BACKLOG, "#3B82F6"),
            (TASK_STATUS_DESIGN, "#A855F7"),
            (TASK_STATUS_TODO, "#8B5CF6"),
            (TASK_STATUS_IN_PROGRESS, "#F59E0B"),
            (TASK_STATUS_DONE, "#22C55E"),
        ],
    }
}

fn query_group_key<'a>(card: &'a UiObjectCard, group_by: &str) -> &'a str {
    match group_by {
        "priority" => card.priority.as_str(),
        "none" => "All",
        _ => card.status.as_str(),
    }
}

fn radial_clock_from_cards(
    cards: &[UiObjectCard],
    clock_minute_24h: i32,
) -> RadialClockPickerContract {
    let mut scheduled: u32 = 0;
    let slices = cards
        .iter()
        .map(|card| {
            let start = card.start_minute_24h.clamp(0, 1439) as u16;
            let duration = card.duration_minutes.clamp(0, 1440) as u16;
            scheduled = scheduled.saturating_add(u32::from(duration));
            contracts::ClockArcSliceContract {
                time_block_id: card.id.clone(),
                label: card.title.clone(),
                start_minute_24h: start,
                duration_minutes: duration,
                start_angle_deg: RadialClockPickerContract::minute_to_angle_deg(start),
                sweep_angle_deg: RadialClockPickerContract::minute_to_angle_deg(duration),
                color_token: "#3B82F6".to_string(),
                billable: false,
                linked_task_id: None,
            }
        })
        .collect();
    RadialClockPickerContract {
        date_iso: chrono::Utc::now().format("%Y-%m-%d").to_string(),
        current_minute_24h: clock_minute_24h.clamp(0, 1439) as u16,
        slices,
        selected_slice_id: cards.first().map(|card| card.id.clone()),
        total_scheduled_minutes: u16::try_from(scheduled).unwrap_or(u16::MAX),
        total_billable_minutes: 0,
    }
}

/// Properties set by the app, read-only to the user (`docs/types-and-properties/properties.md`,
/// "Set by" App). They show in the sidebar only where the type lists them.
const APP_SET_PROPERTY_KEYS: &[&str] = &[
    "created_by",
    "created_date",
    "creation_date",
    "last_modified_by",
    "last_modified_date",
    "last_opened_date",
];

fn is_app_set_property(key: &str) -> bool {
    APP_SET_PROPERTY_KEYS.contains(&key)
}

/// Keys that are never their own sidebar row (title and type show elsewhere).
fn is_non_row_key(key: &str) -> bool {
    matches!(key, "name" | "title" | "type")
}

/// Properties sidebar rows (`SHL.RAL.270.001.DSK`): the type's Header section,
/// then its Properties panel, each in the type's order; Hidden never shows.
/// Values the type doesn't list follow as `"object"` rows.
fn build_ui_properties_for_doc(
    vault: &VaultManager,
    doc: &db_core::ObjectDoc,
    space_objects: &[db_core::ObjectDoc],
) -> Vec<UiProperty> {
    let mut out = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    let layout = vault
        .get_type_layout_config(&doc.space_id, &doc.object_type)
        .ok()
        .flatten();

    if let Some(layout) = &layout {
        for key in &layout.hidden_properties {
            seen.insert(key.clone());
        }
        for (section, keys) in [
            ("header", &layout.header_properties),
            ("panel", &layout.panel_properties),
        ] {
            for key in keys {
                if !seen.insert(key.clone()) || key == "type" || key == "title" {
                    continue;
                }
                let mut row = type_property_row(vault, doc, key, space_objects);
                row.section = section.to_string();
                out.push(row);
            }
        }
    }

    if layout.is_some() {
        // Local (#202): values this object has that its type doesn't list.
        for key in vault.local_property_keys(doc).unwrap_or_default() {
            if !seen.insert(key.clone()) {
                continue;
            }
            if let Some(value) = doc_property(doc, &key) {
                let is_public = doc.public_properties.contains_key(&key);
                let mut row = make_ui_property(vault, doc, &key, value, is_public, space_objects);
                row.section = "local".to_string();
                out.push(row);
            }
        }
        // Editor fields (description and the like) stay on the model for the
        // page, but aren't sidebar rows.
        let key = "description";
        if seen.insert(key.to_string()) {
            if let Some(value) = doc_property(doc, key) {
                let is_public = doc.public_properties.contains_key(key);
                let mut row = make_ui_property(vault, doc, key, value, is_public, space_objects);
                row.section = "editor".to_string();
                out.push(row);
            }
        }
    } else {
        let values = doc
            .public_properties
            .iter()
            .map(|(k, v)| (k, v, true))
            .chain(doc.private_properties.iter().map(|(k, v)| (k, v, false)));
        for (k, v, is_public) in values {
            let Some(display_key) = display_property_key(doc, k) else {
                continue;
            };
            if is_app_set_property(display_key)
                || is_non_row_key(display_key)
                || !seen.insert(display_key.to_string())
            {
                continue;
            }
            let mut row = make_ui_property(vault, doc, display_key, v, is_public, space_objects);
            row.section = "object".to_string();
            out.push(row);
        }
    }

    if layout.is_none() && !seen.contains(DUE_DATE_KEY) && doc.object_type == ObjectType::Task {
        let mut row = empty_date_property(DUE_DATE_KEY);
        row.section = "object".to_string();
        out.push(row);
    }
    if !seen.contains(SHARED_WITH_KEY) {
        append_shared_with_sidebar_row(vault, &doc.id, &mut out);
    }
    fill_date_times(vault, doc, &mut out);
    out
}

/// Rows for the type's Hidden properties (`SHL.RAL.270.003.DSK`).
fn build_ui_hidden_properties(
    vault: &VaultManager,
    doc: &db_core::ObjectDoc,
    space_objects: &[db_core::ObjectDoc],
) -> Vec<UiProperty> {
    let Some(layout) = vault
        .get_type_layout_config(&doc.space_id, &doc.object_type)
        .ok()
        .flatten()
    else {
        return Vec::new();
    };
    let mut seen = std::collections::BTreeSet::new();
    let mut out = Vec::new();
    for key in &layout.hidden_properties {
        // The object's icon is editor chrome, not a row.
        if is_non_row_key(key) || key.starts_with("icon") || !seen.insert(key.clone()) {
            continue;
        }
        let mut row = type_property_row(vault, doc, key, space_objects);
        row.section = "hidden".to_string();
        out.push(row);
    }
    fill_date_times(vault, doc, &mut out);
    out
}

/// Say which date rows carry a time, and show the local time of those that have one.
fn fill_date_times(vault: &VaultManager, doc: &db_core::ObjectDoc, rows: &mut [UiProperty]) {
    for row in rows.iter_mut().filter(|row| row.prop_type == "date") {
        let timed = vault
            .library_property(&doc.space_id, &row.key)
            .ok()
            .flatten()
            .is_some_and(|p| p.date_includes_time);
        if !timed {
            continue;
        }
        row.includes_time = true;
        let Some(PropertyValue::DateTime(ms)) = doc_property(doc, &row.key) else {
            continue;
        };
        let Some(at) = chrono::DateTime::from_timestamp_millis(*ms) else {
            continue;
        };
        if db_core::is_day_value(*ms) {
            row.day = at.format("%Y-%m-%d").to_string();
            continue;
        }
        let at = at.with_timezone(&chrono::Local);
        row.value = at.format("%b %-d, %Y %H:%M").to_string();
        row.day = at.format("%Y-%m-%d").to_string();
        row.hour = at.format("%H").to_string();
        row.minute = at.format("%M").to_string();
    }
}

/// One row for a property the type lists: the object's value, or an empty
/// row shaped by the property's format.
fn type_property_row(
    vault: &VaultManager,
    doc: &db_core::ObjectDoc,
    key: &str,
    space_objects: &[db_core::ObjectDoc],
) -> UiProperty {
    let read_only = is_app_set_property(key);
    let format = vault
        .property_object_by_key(&doc.space_id, key)
        .ok()
        .flatten()
        .map(|p| db_core::model::property_format_of(&p));
    let placeholder =
        format
            .as_ref()
            .map(empty_prompt_for_format)
            .unwrap_or(if key == DUE_DATE_KEY {
                "Select date"
            } else {
                "Add text"
            });
    if let Some(value) = doc_property(doc, key) {
        let is_public = doc.public_properties.contains_key(key)
            || (key == DUE_DATE_KEY
                && doc
                    .public_properties
                    .contains_key(db_core::model::DUE_DATE_LEGACY_KEY));
        let mut row = make_ui_property(vault, doc, key, value, is_public, space_objects);
        row.read_only = read_only;
        row.placeholder = placeholder.to_string();
        // A blank seeded value keeps the property's own control.
        if row.value.is_empty() && row.prop_type == "text" {
            if let Some(format) = &format {
                row.prop_type = ui_prop_type_for_format(format).to_string();
            }
        }
        return row;
    }
    // CVS.SCM.230.201 — an empty object property still gets its chips row and picker.
    if matches!(format, Some(db_core::PropertyFormat::Objects)) {
        let mut row = empty_object_property(vault, doc, key, space_objects);
        row.placeholder = placeholder.to_string();
        row.read_only = read_only;
        return row;
    }
    let format = format.unwrap_or(if key == DUE_DATE_KEY {
        db_core::PropertyFormat::Date
    } else {
        db_core::PropertyFormat::Text
    });
    let mut row = empty_date_property(key);
    row.prop_type = ui_prop_type_for_format(&format).to_string();
    row.placeholder = placeholder.to_string();
    row.read_only = read_only;
    if row.prop_type == "select" {
        let (property_id, value_color, options, names_key) =
            select_options(vault, &doc.space_id, key, "");
        row.property_id = property_id;
        row.value_color = value_color;
        row.options = options;
        row.option_names_key = names_key;
    }
    row
}

fn ui_prop_type_for_format(format: &db_core::PropertyFormat) -> &'static str {
    use db_core::PropertyFormat as F;
    match format {
        F::Number => "number",
        F::Select | F::MultiSelect => "select",
        F::Date => "date",
        F::Checkbox => "checkbox",
        F::Objects => "object",
        _ => "text",
    }
}

/// Empty-row prompt by format (#201, design decision 2).
fn empty_prompt_for_format(format: &db_core::PropertyFormat) -> &'static str {
    use db_core::PropertyFormat as F;
    match format {
        F::Objects => "Select object",
        F::Select | F::MultiSelect => "Select options",
        F::Url => "Add URL",
        F::Number => "Add number",
        F::Date => "Select date",
        F::Email => "Add email",
        F::Phone => "Add phone",
        F::FilesMedia => "Add files",
        F::Checkbox => "",
        _ => "Add text",
    }
}

/// `type,<key>,<key>,…`: the sidebar's rows, Type first; icon keys are editor chrome.
fn local_rows_key(rows: &[UiProperty]) -> String {
    rows.iter()
        .filter(|r| r.section == "local")
        .map(|r| r.key.as_str())
        .collect::<Vec<_>>()
        .join(",")
}

/// Attach an object's Local property to the end of its type's Properties panel.
fn move_property_to_type(
    vault: &VaultManager,
    object_id: &str,
    prop_key: &str,
) -> Result<(), db_core::VaultError> {
    let Some(doc) = vault.get_object(object_id)? else {
        return Ok(());
    };
    let Some(ty) = vault.type_object_by_key(&doc.space_id, doc.object_type.canonical_name())?
    else {
        return Ok(());
    };
    let property = match vault.property_object_by_key(&doc.space_id, prop_key)? {
        Some(p) => p,
        None => {
            let format = doc_property(&doc, prop_key)
                .map(format_for_value)
                .unwrap_or(db_core::PropertyFormat::Text);
            let name = vault
                .library_property(&doc.space_id, prop_key)
                .ok()
                .flatten()
                .map(|r| r.name)
                .filter(|n| !n.is_empty())
                .unwrap_or_else(|| prop_key.to_string());
            vault.create_property_object(&doc.space_id, prop_key, &name, format)?
        }
    };
    vault.attach_property_to_type_section(
        &ty.id,
        &property.id,
        db_core::PropertySection::Panel,
        None,
    )
}

fn format_for_value(value: &db_core::PropertyValue) -> db_core::PropertyFormat {
    use db_core::{PropertyFormat as F, PropertyValue as V};
    match value {
        V::Number(_) => F::Number,
        V::Boolean(_) => F::Checkbox,
        V::Select(_) => F::Select,
        V::MultiSelect(_) => F::MultiSelect,
        V::DateTime(_) => F::Date,
        V::Objects(_) => F::Objects,
        _ => F::Text,
    }
}

fn property_rows_key(rows: &[UiProperty]) -> String {
    std::iter::once("type")
        .chain(
            rows.iter()
                .filter(|p| p.section != "local")
                .map(|p| p.key.as_str())
                .filter(|k| *k != "icon" && *k != "icon_color"),
        )
        .collect::<Vec<_>>()
        .join(",")
}

fn empty_date_property(key: &str) -> UiProperty {
    let name = key
        .split('_')
        .map(|w| {
            let mut chars = w.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    UiProperty {
        key: key.to_string(),
        name,
        prop_type: "date".to_string(),
        value: String::new(),
        includes_time: false,
        day: String::new(),
        hour: String::new(),
        minute: String::new(),
        is_public: true,
        target_object_id: String::new(),
        target_object_title: String::new(),
        property_id: String::new(),
        value_color: String::new(),
        options: Vec::new(),
        option_names_key: String::new(),
        section: String::new(),
        read_only: false,
        placeholder: "Select date".to_string(),
        linked_objects: Vec::new(),
        picker_candidates: Vec::new(),
        allowed_types_csv: String::new(),
        hover_tip: String::new(),
    }
}

fn empty_object_property(
    vault: &VaultManager,
    source: &db_core::ObjectDoc,
    key: &str,
    space_objects: &[db_core::ObjectDoc],
) -> UiProperty {
    make_ui_property(
        vault,
        source,
        key,
        &PropertyValue::Objects(Vec::new()),
        true,
        space_objects,
    )
}

/// Colours given to new options in turn, as Anytype does.
const OPTION_COLORS: &[&str] = &[
    "blue", "green", "amber", "red", "violet", "teal", "pink", "orange", "cyan", "lime",
];

/// Add `name` as an option of the object's select property (or reuse the
/// option with that name, ignoring case) and set it as the object's value.
fn create_select_option(
    vault: &VaultManager,
    object_id: &str,
    prop_key: &str,
    name: &str,
    is_public: bool,
) -> Result<(), db_core::VaultError> {
    let name = name.trim();
    if name.is_empty() {
        return Ok(());
    }
    let doc = vault
        .get_object(object_id)?
        .ok_or_else(|| db_core::VaultError::ObjectNotFound(object_id.to_string()))?;
    let property = vault
        .property_object_by_key(&doc.space_id, prop_key)?
        .ok_or_else(|| db_core::VaultError::InvalidInput(format!("no property {prop_key}")))?;
    let options = vault.option_objects(&property.id)?;
    let value = match options
        .iter()
        .find(|opt| db_core::model::option_name(opt).eq_ignore_ascii_case(name))
    {
        Some(existing) => db_core::model::option_name(existing),
        None => {
            let color = OPTION_COLORS[options.len() % OPTION_COLORS.len()];
            let created = vault.create_option_object(&property.id, name, color)?;
            db_core::model::option_name(&created)
        }
    };
    vault.set_object_property(object_id, prop_key, "select", &value, is_public)?;
    Ok(())
}

/// The select property's options and the chosen value's colour.
fn select_options(
    vault: &VaultManager,
    space_id: &str,
    key: &str,
    value: &str,
) -> (String, String, Vec<UiPropertyOption>, String) {
    let Some(property) = vault.property_object_by_key(space_id, key).ok().flatten() else {
        return (
            String::new(),
            "gray".to_string(),
            Vec::new(),
            "|".to_string(),
        );
    };
    let options: Vec<UiPropertyOption> = vault
        .option_objects(&property.id)
        .unwrap_or_default()
        .iter()
        .map(|opt| UiPropertyOption {
            id: opt.id.clone(),
            name: db_core::model::option_name(opt),
            color: db_core::model::option_color(opt),
        })
        .collect();
    let value_color = options
        .iter()
        .find(|opt| opt.name == value)
        .map(|opt| opt.color.clone())
        .unwrap_or_else(|| "gray".to_string());
    let mut names_key = String::from("|");
    for opt in &options {
        names_key.push_str(&opt.name.to_lowercase());
        names_key.push('|');
    }
    (property.id, value_color, options, names_key)
}

fn make_ui_property(
    vault: &VaultManager,
    source: &db_core::ObjectDoc,
    key: &str,
    val: &PropertyValue,
    is_public: bool,
    space_objects: &[db_core::ObjectDoc],
) -> UiProperty {
    let space_id = source.space_id.as_str();
    let mut linked_objects = Vec::new();
    let mut picker_candidates = Vec::new();
    let mut allowed_types_csv = String::new();
    let (prop_type, value_str, rel_id, rel_title) = match val {
        PropertyValue::Text(s) => ("text", s.clone(), String::new(), String::new()),
        PropertyValue::Number(n) => ("number", format!("{n}"), String::new(), String::new()),
        PropertyValue::Boolean(b) => (
            "checkbox",
            if *b { "true" } else { "false" }.to_string(),
            String::new(),
            String::new(),
        ),
        PropertyValue::DateTime(ts) => (
            "date",
            db_core::format_date_ms(*ts),
            String::new(),
            String::new(),
        ),
        PropertyValue::Select(s) => (
            "select",
            if key == "status" {
                canonical_task_status_owned(s)
            } else {
                s.clone()
            },
            String::new(),
            String::new(),
        ),
        PropertyValue::MultiSelect(items) => {
            ("select", items.join(", "), String::new(), String::new())
        }
        PropertyValue::Object(_) | PropertyValue::Objects(_) => {
            let ids = db_core::library::linked_object_ids(val);
            linked_objects = ids
                .iter()
                .map(|id| object_chip_for(vault, space_objects, id))
                .collect();
            let (allowed, candidates) = object_picker_for(vault, source, key, space_objects, &ids);
            allowed_types_csv = allowed;
            picker_candidates = candidates;
            let first_id = ids.first().cloned().unwrap_or_default();
            let first_title = linked_objects
                .first()
                .map(|chip| chip.title.clone())
                .unwrap_or_default();
            ("object", ids.join(", "), first_id, first_title)
        }
        other => (
            "text",
            format_prop_value(other),
            String::new(),
            String::new(),
        ),
    };

    let display_name = library_property_name(vault, space_id, key).unwrap_or_else(|| {
        key.split('_')
            .map(|w| {
                let mut chars = w.chars();
                match chars.next() {
                    Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                    None => String::new(),
                }
            })
            .collect::<Vec<_>>()
            .join(" ")
    });

    let (property_id, value_color, options, option_names_key) = if prop_type == "select" {
        select_options(vault, space_id, key, &value_str)
    } else {
        (String::new(), String::new(), Vec::new(), String::new())
    };

    UiProperty {
        key: key.to_string(),
        name: display_name,
        prop_type: prop_type.to_string(),
        value: value_str,
        includes_time: false,
        day: String::new(),
        hour: String::new(),
        minute: String::new(),
        is_public,
        target_object_id: rel_id,
        target_object_title: rel_title,
        property_id,
        value_color,
        options,
        option_names_key,
        section: String::new(),
        read_only: false,
        placeholder: String::new(),
        linked_objects,
        picker_candidates,
        allowed_types_csv,
        hover_tip: header_property_hover_tip(key)
            .unwrap_or_default()
            .to_string(),
    }
}

/// Zettelkasten header chips (#198, `CVS.BLK.120.301.DSK`).
fn header_property_hover_tip(key: &str) -> Option<&'static str> {
    match key {
        "parent" => Some("The note one level up, such as a map of content"),
        "across" => Some("A related note outside the Up line"),
        _ => None,
    }
}

fn library_property_name(vault: &VaultManager, space_id: &str, key: &str) -> Option<String> {
    vault
        .library_property(space_id, key)
        .ok()
        .flatten()
        .map(|record| record.name)
        .filter(|name| !name.trim().is_empty())
}

fn object_chip_for(
    vault: &VaultManager,
    space_objects: &[db_core::ObjectDoc],
    id: &str,
) -> UiObjectChip {
    if let Some(doc) = space_objects.iter().find(|doc| doc.id == id) {
        return chip_from_doc(doc);
    }
    vault
        .get_object(id)
        .ok()
        .flatten()
        .map(|doc| chip_from_doc(&doc))
        .unwrap_or_else(|| UiObjectChip {
            id: id.to_string(),
            title: "Untitled".to_string(),
            type_key: String::new(),
        })
}

fn chip_from_doc(doc: &db_core::ObjectDoc) -> UiObjectChip {
    let title = doc.title().to_string();
    UiObjectChip {
        id: doc.id.clone(),
        title: if title.trim().is_empty() {
            "Untitled".to_string()
        } else {
            title
        },
        type_key: doc.object_type.canonical_name().to_string(),
    }
}

fn allowed_type_token(allowed: &str) -> &str {
    allowed.rsplit("-type-").next().unwrap_or(allowed)
}

fn object_picker_for(
    vault: &VaultManager,
    source: &db_core::ObjectDoc,
    key: &str,
    space_objects: &[db_core::ObjectDoc],
    linked_ids: &[String],
) -> (String, Vec<UiObjectChip>) {
    let allowed = vault
        .library_property(&source.space_id, key)
        .ok()
        .flatten()
        .map(|record| record.allowed_type_keys)
        .unwrap_or_default();
    let allowed_csv = allowed
        .iter()
        .map(|key| allowed_type_token(key).to_string())
        .collect::<Vec<_>>()
        .join(",");
    let mut candidates: Vec<UiObjectChip> = space_objects
        .iter()
        .filter(|doc| doc.id != source.id)
        .filter(|doc| !linked_ids.iter().any(|id| id == &doc.id))
        .filter(|doc| {
            allowed.is_empty()
                || allowed
                    .iter()
                    .any(|key| allowed_type_token(key) == doc.object_type.canonical_name())
        })
        .map(chip_from_doc)
        .collect();
    candidates.sort_by(|left, right| {
        left.title
            .to_lowercase()
            .cmp(&right.title.to_lowercase())
            .then(left.id.cmp(&right.id))
    });
    (allowed_csv, candidates)
}

fn format_prop_value(val: &PropertyValue) -> String {
    match val {
        PropertyValue::Text(s) | PropertyValue::Select(s) | PropertyValue::Object(s) => s.clone(),
        PropertyValue::Number(n) => format!("{n}"),
        PropertyValue::Boolean(b) => if *b { "true" } else { "false" }.to_string(),
        PropertyValue::DateTime(ts) => db_core::format_date_ms(*ts),
        PropertyValue::MultiSelect(v) => v.join(", "),
        PropertyValue::CidAttachment(cid) => cid.to_string(),
        PropertyValue::Objects(ids) => ids.join(", "),
        PropertyValue::Url(s) | PropertyValue::Email(s) | PropertyValue::Phone(s) => s.clone(),
        PropertyValue::Files(ids) => ids.join(", "),
        PropertyValue::MultiValueConflict(branches) => {
            format!("Conflict ({} branches)", branches.len())
        }
    }
}

fn projected_to_ui_block(block: ProjectedBlock) -> UiBlock {
    UiBlock {
        id: block.id,
        index: block.index,
        block_type: block.block_type,
        text: block.text,
        checked: block.checked,
        meta: block.meta,
        depth: 1,
    }
}

impl UiViewportSnapshot {
    fn clear_active_blocks(&mut self) {
        self.active_object_blocks.clear();
        self.sprint18_prose.clear();
        self.sprint18_table.clear();
        self.sprint18_links.clear();
        self.sprint18_structure.clear();
        self.sprint18_mentions.clear();
    }

    /// A new object offers its type's templates until something is written in it or a
    /// start is picked. A template never offers itself.
    fn offers_templates(&self, doc: &db_core::ObjectDoc) -> bool {
        let type_key = doc.object_type.canonical_name();
        self.ui_type_templates
            .iter()
            .any(|card| card.target_type == type_key)
            && !self.ui_type_templates.iter().any(|card| card.id == doc.id)
            && self.active_object_blocks.len() <= 1
            && templates::starts_blank(doc)
    }

    fn set_active_blocks_from_sm(&mut self, editor: &mut BlockTreeStateMachine) {
        let nodes = editor.blocks().unwrap_or_default();
        let surface = Sprint18Surface::from_nodes(&nodes);
        self.sprint18_prose = surface.prose;
        self.sprint18_table = surface.table;
        self.sprint18_links = surface.links;
        self.sprint18_structure = surface.structure;
        self.sprint18_mentions = surface.mentions;
        {
            let mut body = editor.block_doc();
            if body.has_body().unwrap_or(false) {
                if let Ok(outline) = body.outline() {
                    if !outline.is_empty() {
                        self.active_object_blocks = outline_to_ui_blocks(&outline);
                        return;
                    }
                }
            }
        }
        self.active_object_blocks = surface
            .blocks
            .into_iter()
            .map(projected_to_ui_block)
            .collect();
    }
}

/// Loads objects and members through [`VaultManager::query_objects`] only.
///
/// Members are `Person` and `User` rows from that same API. A missing capability
/// returns an empty directory.
pub fn query_object_directory(
    vault: &VaultManager,
    space_id: &str,
    capability: Option<&QueryCapability>,
) -> Result<ObjectDirectory, db_core::VaultError> {
    let docs = vault.query_objects(space_id, None, &[], capability)?;
    let mut member_ids = std::collections::BTreeSet::new();
    for object_type in [ObjectType::Profile, ObjectType::User] {
        for doc in vault.query_objects(space_id, Some(&object_type), &[], capability)? {
            member_ids.insert(doc.id);
        }
    }
    let entries = docs
        .into_iter()
        .map(|doc| {
            let mut properties = BTreeMap::new();
            for (key, value) in doc
                .public_properties
                .iter()
                .chain(doc.private_properties.iter())
            {
                properties.insert(key.clone(), format_prop_value(value));
            }
            let title = doc.title().to_string();
            let type_name = doc.object_type.display_name().to_string();
            let member = member_ids.contains(&doc.id);
            ResolvedObject {
                id: doc.id,
                title,
                type_name,
                member,
                properties,
            }
        })
        .collect();
    Ok(ObjectDirectory { entries })
}

pub struct UiBridgeHandle {
    pub intent_tx: mpsc::Sender<UiIntent>,
    pub snapshot_rx: mpsc::Receiver<UiViewportSnapshot>,
}

pub struct BackendBridgeHandle {
    pub intent_rx: mpsc::Receiver<UiIntent>,
    pub snapshot_tx: mpsc::Sender<UiViewportSnapshot>,
}

pub fn create_ui_bridge_channels(buffer: usize) -> (UiBridgeHandle, BackendBridgeHandle) {
    let (intent_tx, intent_rx) = mpsc::channel(buffer);
    let (snapshot_tx, snapshot_rx) = mpsc::channel(buffer);
    (
        UiBridgeHandle {
            intent_tx,
            snapshot_rx,
        },
        BackendBridgeHandle {
            intent_rx,
            snapshot_tx,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use db_core::ObjectType;
    use tempfile::tempdir;

    /// Properties sidebar rows follow the type: Header then Properties panel,
    /// Hidden never, app-set dates only where listed (#201).
    #[test]
    fn ui_properties_follow_type_sections() {
        use db_core::{ObjectLayout, PropertyFormat, PropertySection, PropertyValue};
        let dir = tempdir().unwrap();
        let vault = VaultManager::init_or_load(dir.path()).unwrap();
        let space = "space-personal-vault";
        let ty = vault
            .create_type_object(space, "fixture", "Fixture", "", ObjectLayout::Basic)
            .unwrap();
        let mut prop_id = |key: &str, name: &str, format: PropertyFormat| match vault
            .property_object_by_key(space, key)
            .unwrap()
        {
            Some(doc) => doc.id,
            None => {
                vault
                    .create_property_object(space, key, name, format)
                    .unwrap()
                    .id
            }
        };
        let sections = [
            (
                "tag",
                "Tag",
                PropertyFormat::MultiSelect,
                PropertySection::Header,
            ),
            (
                "status",
                "Status",
                PropertyFormat::Select,
                PropertySection::Header,
            ),
            (
                "assignee",
                "Assignee",
                PropertyFormat::Objects,
                PropertySection::Panel,
            ),
            ("url", "URL", PropertyFormat::Url, PropertySection::Panel),
            (
                "due_date",
                "Due date",
                PropertyFormat::Date,
                PropertySection::Panel,
            ),
            (
                "done",
                "Done",
                PropertyFormat::Checkbox,
                PropertySection::Hidden,
            ),
        ];
        let ids: Vec<(String, PropertySection)> = sections
            .into_iter()
            .map(|(key, name, format, section)| (prop_id(key, name, format), section))
            .collect();
        for (id, section) in ids {
            vault
                .attach_property_to_type_section(&ty.id, &id, section, None)
                .unwrap();
        }
        let obj = vault
            .create_object(
                space,
                ObjectType::Custom("fixture".into()),
                "Fixture one",
                None,
            )
            .unwrap();
        vault
            .set_property_value(
                &obj.id,
                "tag",
                PropertyValue::MultiSelect(vec!["Home".into()]),
                true,
            )
            .unwrap();
        let doc = vault
            .set_property_value(&obj.id, "done", PropertyValue::Boolean(true), true)
            .unwrap();

        let rows = build_ui_properties_for_doc(&vault, &doc, &[]);
        // `shared_with` is appended for every object (access ledger; CNTRL-F-046), not a type
        // schema property — see `append_shared_with_sidebar_row`.
        assert_eq!(
            property_rows_key(&rows),
            "type,tag,status,assignee,url,due_date,shared_with"
        );
        let sections: Vec<&str> = rows.iter().map(|r| r.section.as_str()).collect();
        assert_eq!(
            sections,
            ["header", "header", "panel", "panel", "panel", "panel"]
        );
        assert_eq!(rows[0].value, "Home");
        let prompts: Vec<&str> = rows.iter().map(|r| r.placeholder.as_str()).collect();
        assert_eq!(
            prompts[1..],
            [
                "Select options",
                "Select object",
                "Add URL",
                "Select date",
                ""
            ]
        );
        assert!(rows
            .iter()
            .filter(|r| r.key != "shared_with")
            .all(|r| !r.read_only));

        // An app-set date shows read-only once the type lists it.
        let created = prop_id("created_date", "Created date", PropertyFormat::Date);
        vault
            .attach_property_to_type_section(&ty.id, &created, PropertySection::Panel, None)
            .unwrap();
        let rows = build_ui_properties_for_doc(&vault, &doc, &[]);
        let row = rows
            .iter()
            .find(|r| r.key == "created_date")
            .expect("created date row");
        assert!(row.read_only);
        assert!(!row.value.is_empty());
    }

    #[tokio::test]
    async fn test_clean_vault_snapshot_has_personal_vault_and_seven_system_types() {
        let dir = tempdir().unwrap();
        let vault = VaultManager::init_or_load(dir.path()).unwrap();
        let snapshot = UiViewportSnapshot::from_vault(&vault, "space-personal-vault");

        assert_eq!(snapshot.ui_spaces.len(), 1);
        assert_eq!(snapshot.ui_spaces[0].name, "Personal Space");
        assert!(snapshot.ui_spaces[0].is_private);

        // Empty types are hidden by default (sprint 51). The auto-selected type
        // stays visible so the rail has a landing row; the count digest lists
        // every seeded system type (Page is its own type, next to Note).
        assert!(
            !snapshot.sidebar_session.show_empty_types,
            "show_empty defaults off"
        );
        // The default rail types are always offered for creation, even when empty
        // (Figma `left-side-rail/default`). A new vault seeds all of them.
        let mut visible: Vec<&str> = snapshot
            .ui_object_types
            .iter()
            .map(|t| t.key.as_str())
            .collect();
        visible.sort();
        let seeded_defaults = [
            "book",
            "bookmark",
            "collection",
            "file",
            "image",
            "items",
            "movie",
            "note",
            "profile",
            "query",
            "task",
        ];
        let mut expected = seeded_defaults.to_vec();
        expected.push(snapshot.selected_type_key.as_str());
        expected.sort();
        expected.dedup();
        assert_eq!(
            visible, expected,
            "selected type plus the seeded default types"
        );
        let plurals: Vec<String> = snapshot
            .ui_object_types
            .iter()
            .map(|t| t.plural_name.to_lowercase())
            .collect();
        let mut sorted = plurals.clone();
        sorted.sort();
        assert_eq!(plurals, sorted, "types are listed A to Z by plural name");
        assert!(snapshot.ui_object_types.iter().all(|t| t.object_count == 0));
        let count_keys = snapshot
            .space_type_counts
            .split(',')
            .filter(|s| !s.is_empty())
            .count();
        assert_eq!(count_keys, 18, "{}", snapshot.space_type_counts);
        assert!(snapshot.ui_query_objects.is_empty());
    }

    #[tokio::test]
    async fn test_live_vault_intents_end_to_end() {
        let dir = tempdir().unwrap();
        let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
        let mut snapshot = UiViewportSnapshot::from_vault(&vault, "space-personal-vault");

        // 1. Create a Task object -> opens in object_editor & increments Tasks count to 1
        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::CreateObject {
                type_key: "task".to_string(),
                title: "Verify QUIC Sync".to_string(),
                initial_status: None,
            },
        );
        assert_eq!(snapshot.active_view_mode_str, "object_editor");
        let created_id = snapshot.active_object_card.as_ref().unwrap().id.clone();
        assert_eq!(
            snapshot.active_object_card.as_ref().unwrap().title,
            "Verify QUIC Sync"
        );
        let task_type = snapshot
            .ui_object_types
            .iter()
            .find(|t| t.key == "task")
            .unwrap();
        assert_eq!(task_type.object_count, 1);

        // 2. Toggle property visibility from Public (🌐) to Private (🔒)
        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::TogglePropertyVisibility {
                object_id: created_id.clone(),
                prop_key: "priority".to_string(),
            },
        );
        let prio_prop = snapshot
            .active_object_properties
            .iter()
            .find(|p| p.key == "priority")
            .unwrap();
        assert!(!prio_prop.is_public);

        // 3. Block editor: type `/h1 Architecture Heading` and split block
        let first_block_id = snapshot.active_object_blocks[0].id.clone();
        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::UpdateBlockText {
                object_id: created_id.clone(),
                block_id: first_block_id.clone(),
                new_text: "/h1 Architecture Heading".to_string(),
            },
        );
        assert_eq!(snapshot.active_object_blocks[0].block_type, "h1");
        assert_eq!(
            snapshot.active_object_blocks[0].text,
            "Architecture Heading"
        );

        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::SplitOrInsertBlock {
                object_id: created_id.clone(),
                after_block_id: first_block_id,
            },
        );
        assert_eq!(snapshot.active_object_blocks.len(), 2);

        // 4. Move card status to "In Progress" and filter query view
        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::MoveCardStatus {
                object_id: created_id.clone(),
                new_status: "In Progress".to_string(),
            },
        );
        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::SetViewFilter {
                status_filter: "In Progress".to_string(),
                sort_descending: true,
            },
        );
        assert_eq!(snapshot.ui_query_objects.len(), 1);
        assert_eq!(snapshot.ui_query_objects[0].status, "In progress");
    }

    fn seed_two_tasks() -> (tempfile::TempDir, VaultManager, UiViewportSnapshot) {
        let dir = tempdir().unwrap();
        let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
        let mut snapshot = UiViewportSnapshot::from_vault(&vault, "space-personal-vault");
        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::CreateObject {
                type_key: "task".to_string(),
                title: "Alpha".to_string(),
                initial_status: Some("Backlog".to_string()),
            },
        );
        std::thread::sleep(std::time::Duration::from_millis(30));
        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::CreateObject {
                type_key: "task".to_string(),
                title: "Bravo".to_string(),
                initial_status: Some("Todo".to_string()),
            },
        );
        (dir, vault, snapshot)
    }

    /// A new type with one select property, and two objects: one of the type, one note
    /// that only carries the property itself.
    fn seed_schema_pages() -> (
        tempfile::TempDir,
        VaultManager,
        UiViewportSnapshot,
        String,
        String,
    ) {
        let (dir, vault, mut snapshot) = seed_two_tasks();
        let space = "space-personal-vault";
        let kind = vault
            .create_type_object(space, "errand", "Errand", "Errands", ObjectLayout::Task)
            .unwrap();
        let mood = vault
            .create_property_object(space, "mood", "Mood", PropertyFormat::Select)
            .unwrap();
        vault
            .create_option_object(&mood.id, "Calm", "blue")
            .unwrap();
        vault
            .attach_property_to_type_object(space, "errand", &mood.id)
            .unwrap();
        let errand = vault.resolve_type_from_key(space, "errand");
        vault.create_object(space, errand, "Bank", None).unwrap();
        let note = vault
            .create_object(space, ObjectType::Note, "Diary", None)
            .unwrap();
        vault
            .set_object_property(&note.id, "mood", "select", "Calm", true)
            .unwrap();
        snapshot.sync_with_vault(&vault);
        (dir, vault, snapshot, kind.id, mood.id)
    }

    /// CVS.SCM.010.003 (Type page): one grid row per object, the type's properties as
    /// columns, New makes the type, and a plain list leaves the page.
    #[tokio::test]
    async fn cvs_scm_010_003_type_page_session() {
        let (_dir, mut vault, mut snapshot, type_id, _) = seed_schema_pages();
        let open = UiIntent::OpenSchemaPage {
            object_id: type_id.clone(),
        };
        snapshot.apply_intent_with_vault(&mut vault, &open);
        let session = snapshot.views_session.clone();
        assert_eq!(snapshot.active_view_mode_str, "query_view");
        assert_eq!(session.page_kind, "type");
        assert_eq!(session.page_title, "Errands");
        assert!(
            session.page_subtitle.starts_with("1 object · "),
            "{}",
            session.page_subtitle
        );
        assert_eq!(session.row_titles_csv, "Bank");
        assert!(
            session.columns_json.contains("mood"),
            "{}",
            session.columns_json
        );
        assert_eq!(snapshot.top_bar.breadcrumbs[1].label, "Errands");

        // CVS.QRY.410.203 (Properties menu): hiding a column sticks; clearing the view's
        // columns follows the type again.
        let mut columns: Vec<db_core::ViewColumn> =
            serde_json::from_str(&session.columns_json).unwrap();
        columns
            .iter_mut()
            .find(|c| c.property_key == "mood")
            .unwrap()
            .visible = false;
        let set = |columns| {
            UiIntent::Views(views::ViewsIntent::SetColumns {
                owner_id: type_id.clone(),
                view_id: session.active_view_id.clone(),
                columns,
            })
        };
        let shows_mood = |snapshot: &UiViewportSnapshot| {
            let grid: views::grid::GridTable =
                serde_json::from_str(&snapshot.views_session.grid_json).unwrap();
            grid.columns.iter().any(|c| c.key == "mood")
        };
        snapshot.apply_intent_with_vault(&mut vault, &set(columns));
        snapshot.apply_intent_with_vault(&mut vault, &open);
        assert!(!shows_mood(&snapshot));
        snapshot.apply_intent_with_vault(&mut vault, &set(Vec::new()));
        assert!(shows_mood(&snapshot));

        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::Views(views::ViewsIntent::CreateRow {
                owner_id: type_id.clone(),
                view_id: session.active_view_id.clone(),
            }),
        );
        assert_eq!(snapshot.views_session.total, 2);
        assert!(snapshot
            .views_session
            .page_subtitle
            .starts_with("2 objects · "));

        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::SetViewMode {
                view_mode: "query_view".into(),
            },
        );
        assert!(snapshot.views_session.owner_id.is_empty());
        assert!(snapshot.views_session.page_kind.is_empty());
    }

    /// SHL.RAL.230.002 (Property options): the page lists every holder with the property
    /// as its first column, and goes away with the property.
    #[tokio::test]
    async fn shl_ral_230_002_property_page_session() {
        let (_dir, mut vault, mut snapshot, _, property_id) = seed_schema_pages();
        let open = |id: &str| UiIntent::OpenSchemaPage {
            object_id: id.to_string(),
        };
        snapshot.apply_intent_with_vault(&mut vault, &open(&property_id));
        let session = &snapshot.views_session;
        assert_eq!(session.page_kind, "property");
        assert_eq!(session.page_title, "Mood");
        assert_eq!(session.page_icon, "select");
        assert!(session.page_can_create);
        let mut titles: Vec<&str> = session.row_titles_csv.split(',').collect();
        titles.sort_unstable();
        assert_eq!(titles, ["Bank", "Diary"]);
        let columns: Vec<db_core::ViewColumn> =
            serde_json::from_str(&session.columns_json).unwrap();
        assert_eq!(columns[0].property_key, "mood");
        assert_eq!(snapshot.top_bar.breadcrumbs[1].label, "Mood");

        // SHL.RAL.260.204 (Duplicate): a copy with the same options, on no type yet.
        let copy = duplicate_property(&vault, &property_id).unwrap();
        let second = duplicate_property(&vault, &property_id).unwrap();
        assert_ne!(copy, second);
        assert_eq!(vault.option_objects(&copy).unwrap().len(), 1);
        snapshot.apply_intent_with_vault(&mut vault, &open(&copy));
        assert_eq!(snapshot.views_session.page_title, "Mood copy");
        assert!(!snapshot.views_session.page_can_create);
        assert!(snapshot.views_session.empty);

        apply_schema_intent(
            &vault,
            &SchemaIntent::BinProperty {
                property_id: copy.clone(),
            },
        )
        .unwrap();
        snapshot.sync_with_vault(&vault);
        assert!(snapshot.views_session.page_kind.is_empty());

        // An ordinary object has no such page.
        let note = vault
            .create_object("space-personal-vault", ObjectType::Note, "Plain", None)
            .unwrap();
        snapshot.apply_intent_with_vault(&mut vault, &open(&note.id));
        assert!(snapshot.views_session.page_kind.is_empty());
    }

    #[tokio::test]
    async fn cvs_qry_110_201_status_filter_uses_vault_query() {
        let (_dir, mut vault, mut snapshot) = seed_two_tasks();
        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::SetViewFilter {
                status_filter: "Todo".to_string(),
                sort_descending: true,
            },
        );
        assert_eq!(snapshot.ui_query_objects.len(), 1);
        assert_eq!(snapshot.ui_query_objects[0].title, "Bravo");
        assert_eq!(snapshot.ui_query_objects[0].status, "To do");
        assert_eq!(snapshot.status_filter, "Todo");

        let space = "space-personal-vault";
        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::SetViewFilter {
                status_filter: "All".to_string(),
                sort_descending: true,
            },
        );
        let alpha_id = snapshot
            .ui_query_objects
            .iter()
            .find(|c| c.title == "Alpha")
            .expect("Alpha")
            .id
            .clone();
        let query = vault
            .create_query_object(
                space,
                "Work",
                &db_core::QuerySource {
                    types: vec![ObjectType::Task],
                    properties: Vec::new(),
                },
            )
            .unwrap();
        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::OpenObject {
                object_id: query.id.clone(),
            },
        );
        assert_eq!(snapshot.views_session.owner_id, query.id);
        assert_eq!(snapshot.active_view_mode_str, "query_view");
        assert!(!snapshot.views_session.needs_source);
        assert!(snapshot.views_session.source_types_csv.contains("task"));

        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::Views(views::ViewsIntent::SetQuerySource {
                owner_id: query.id.clone(),
                type_keys: vec!["note".into(), "task".into()],
            }),
        );
        assert!(snapshot.views_session.source_types_csv.contains("note"));
        assert!(snapshot.views_session.source_types_csv.contains("task"));

        let view_id = snapshot.views_session.active_view_id.clone();
        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::Views(views::ViewsIntent::SetFilter {
                owner_id: query.id.clone(),
                view_id: view_id.clone(),
                filter: db_core::FilterTree::all(vec![db_core::FilterTree::Rule {
                    property_key: "done".into(),
                    condition: db_core::Condition::Equal,
                    value: db_core::FilterValue::Bool(false),
                }]),
            }),
        );
        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::Views(views::ViewsIntent::SetSorts {
                owner_id: query.id.clone(),
                view_id: view_id.clone(),
                sorts: vec![db_core::ViewSortRule {
                    property_key: "due_date".into(),
                    descending: false,
                    empty_last: true,
                }],
            }),
        );

        vault
            .set_typed_property(
                &alpha_id,
                "done",
                db_core::PropertyValue::Boolean(true),
                true,
            )
            .unwrap();
        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::SetViewTab {
                view_tab: "table".to_string(),
            },
        );
        assert!(
            snapshot.ui_query_objects.iter().all(|c| c.title != "Alpha"),
            "editing a matching object updates the Query list without reopening it"
        );
    }

    #[tokio::test]
    async fn cvs_qry_110_202_sort_direction_uses_vault_query() {
        let (_dir, mut vault, mut snapshot) = seed_two_tasks();
        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::SetViewFilter {
                status_filter: "All".to_string(),
                sort_descending: false,
            },
        );
        let titles: Vec<_> = snapshot
            .ui_query_objects
            .iter()
            .map(|card| card.title.as_str())
            .collect();
        assert_eq!(titles, ["Alpha", "Bravo"]);
        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::SetViewFilter {
                status_filter: "All".to_string(),
                sort_descending: true,
            },
        );
        let titles: Vec<_> = snapshot
            .ui_query_objects
            .iter()
            .map(|card| card.title.as_str())
            .collect();
        assert_eq!(titles, ["Bravo", "Alpha"]);
    }

    /// CVS.BLK.140.002 / CVS.BLK.140.005 — a picked due date is stored as a real
    /// date and shown like Anytype ("Dec 10, 2026"); ticking Done reads back true.
    #[tokio::test]
    async fn cvs_blk_140_task_due_date_and_done_round_trip() {
        let (_dir, mut vault, mut snapshot) = seed_two_tasks();
        let id = snapshot
            .ui_query_objects
            .iter()
            .find(|card| card.title == "Alpha")
            .expect("Alpha")
            .id
            .clone();
        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::OpenObject {
                object_id: id.clone(),
            },
        );
        let created = vault.get_object(&id).unwrap().expect("task");
        assert!(
            !matches!(
                created.public_properties.get("due_date"),
                Some(db_core::PropertyValue::Text(_))
            ),
            "new due_date must not be Text(\"\")"
        );
        let empty_due = snapshot
            .active_object_properties
            .iter()
            .find(|p| p.key == "due_date")
            .expect("empty due_date row");
        assert_eq!(empty_due.prop_type, "date");
        assert_eq!(empty_due.value, "");

        for (key, prop_type, value, public) in [
            ("due_date", "date", "2026-12-10", true),
            ("done", "checkbox", "true", false),
        ] {
            snapshot.apply_intent_with_vault(
                &mut vault,
                &UiIntent::UpdateObjectProperty {
                    object_id: id.clone(),
                    prop_key: key.to_string(),
                    prop_type: prop_type.to_string(),
                    value: value.to_string(),
                    is_public: public,
                },
            );
        }
        let prop = |snapshot: &UiViewportSnapshot, key: &str| {
            snapshot
                .active_object_properties
                .iter()
                .find(|p| p.key == key)
                .unwrap_or_else(|| panic!("no {key} property"))
                .clone()
        };
        let due = prop(&snapshot, "due_date");
        assert_eq!(due.prop_type, "date");
        assert_eq!(due.value, "Dec 10, 2026");
        let stored = vault.get_object(&id).unwrap().expect("task");
        assert!(
            matches!(
                stored.public_properties.get("due_date"),
                Some(db_core::PropertyValue::DateTime(_))
            ),
            "stored due_date format must be Date, got {:?}",
            stored.public_properties.get("due_date")
        );
        let done = prop(&snapshot, "done");
        assert_eq!(done.prop_type, "checkbox");
        assert_eq!(done.value, "true");
        assert_eq!(prop(&snapshot, "status").value, "Done");
        assert!(snapshot.active_object_card.as_ref().unwrap().is_done);
        assert!(
            snapshot
                .sidebar
                .recently_edited
                .iter()
                .find(|row| row.object_id == id)
                .expect("sidebar row")
                .is_completed
        );

        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::UpdateObjectProperty {
                object_id: id.clone(),
                prop_key: "done".to_string(),
                prop_type: "checkbox".to_string(),
                value: "false".to_string(),
                is_public: false,
            },
        );
        assert_eq!(prop(&snapshot, "status").value, "Backlog");
        assert!(!snapshot.active_object_card.as_ref().unwrap().is_done);

        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::UpdateObjectProperty {
                object_id: id.clone(),
                prop_key: "status".to_string(),
                prop_type: "select".to_string(),
                value: "Done".to_string(),
                is_public: true,
            },
        );
        assert_eq!(prop(&snapshot, "done").value, "true");
        assert!(snapshot.active_object_card.as_ref().unwrap().is_done);

        // A vault that still stores the old `due` key must show it as due_date.
        let other = snapshot
            .ui_query_objects
            .iter()
            .find(|card| card.id != id)
            .expect("second task")
            .id
            .clone();
        vault
            .set_typed_property(
                &other,
                "due",
                db_core::PropertyValue::DateTime(1_796_860_800_000),
                true,
            )
            .unwrap();
        snapshot.apply_intent_with_vault(&mut vault, &UiIntent::OpenObject { object_id: other });
        let legacy = prop(&snapshot, "due_date");
        assert_eq!(legacy.prop_type, "date");
        assert_eq!(legacy.value, "Dec 10, 2026");
    }

    /// CVS.BLK.140.006 — ticking Done marks the task done on every card the
    /// app shows it on, and unticking clears it again.
    #[tokio::test]
    async fn done_reaches_every_card() {
        let (_dir, mut vault, mut snapshot) = seed_two_tasks();
        let id = snapshot.ui_query_objects[0].id.clone();
        let other = snapshot.ui_query_objects[1].id.clone();
        assert!(snapshot.ui_query_objects.iter().all(|c| !c.is_done));
        let mut tick = |snapshot: &mut UiViewportSnapshot, value: &str| {
            snapshot.apply_intent_with_vault(
                &mut vault,
                &UiIntent::UpdateObjectProperty {
                    object_id: id.clone(),
                    prop_key: "done".to_string(),
                    prop_type: "checkbox".to_string(),
                    value: value.to_string(),
                    is_public: false,
                },
            );
        };
        tick(&mut snapshot, "true");
        let card = |snapshot: &UiViewportSnapshot, which: &str| {
            snapshot
                .ui_query_objects
                .iter()
                .find(|c| c.id == which)
                .unwrap_or_else(|| panic!("{which} missing"))
                .is_done
        };
        assert!(card(&snapshot, &id));
        assert!(!card(&snapshot, &other));
        // The board's cards are drawn from these same cards, so it strikes too.
        let board = snapshot.kanban.as_ref().expect("kanban");
        assert!(board
            .columns
            .iter()
            .any(|col| col.cards.iter().any(|c| c.object_id == id)));
        tick(&mut snapshot, "false");
        assert!(!card(&snapshot, &id));
    }

    #[tokio::test]
    async fn cvs_qry_110_203_group_by_rebuilds_columns_from_query() {
        let (_dir, mut vault, mut snapshot) = seed_two_tasks();
        let high_id = snapshot.ui_query_objects[0].id.clone();
        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::UpdateObjectProperty {
                object_id: high_id,
                prop_key: "priority".to_string(),
                prop_type: "select".to_string(),
                value: "High".to_string(),
                is_public: true,
            },
        );
        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::SetGroupBy {
                group_by: "priority".to_string(),
            },
        );
        let board = snapshot.kanban.expect("kanban");
        assert_eq!(board.group_by_property, "priority");
        let names: Vec<_> = board
            .columns
            .iter()
            .map(|column| column.column_id.as_str())
            .collect();
        assert_eq!(names, ["Low", "Medium", "High"]);
        let high = board
            .columns
            .iter()
            .find(|column| column.column_id == "High")
            .unwrap();
        assert_eq!(high.cards.len(), 1);
    }

    #[tokio::test]
    async fn cvs_qry_220_202_move_card_status_updates_query() {
        let (_dir, mut vault, mut snapshot) = seed_two_tasks();
        let id = snapshot
            .ui_query_objects
            .iter()
            .find(|card| card.title == "Alpha")
            .unwrap()
            .id
            .clone();
        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::MoveCardStatus {
                object_id: id,
                new_status: "Done".to_string(),
            },
        );
        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::SetViewFilter {
                status_filter: "Done".to_string(),
                sort_descending: true,
            },
        );
        assert_eq!(snapshot.ui_query_objects.len(), 1);
        assert_eq!(snapshot.ui_query_objects[0].status, "Done");
        assert!(snapshot.ui_query_objects[0].is_done);
    }

    #[tokio::test]
    async fn cvs_qry_010_201_saved_view_is_queried_from_vault() {
        let (_dir, mut vault, mut snapshot) = seed_two_tasks();
        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::SetViewTab {
                view_tab: "gallery".to_string(),
            },
        );
        snapshot.apply_intent_with_vault(&mut vault, &UiIntent::CreateSavedView);
        assert_eq!(snapshot.top_bar.active_view_mode, ViewLayout::Gallery);
        assert!(snapshot.saved_view_count >= 1);
        let owner = QueryCapability::owner();
        let views = vault
            .query_objects(
                "space-personal-vault",
                Some(&ObjectType::View),
                &[],
                Some(&owner),
            )
            .unwrap();
        assert!(views.iter().any(|doc| {
            doc.public_properties
                .get("layout_mode")
                .and_then(|value| value.as_text())
                == Some("gallery")
        }));
        let view_id = views[0].id.clone();
        assert_eq!(
            vault.saved_view_layout(&view_id).unwrap(),
            Some(ViewLayout::Gallery)
        );
    }

    #[test]
    fn sprint7_share_schema_and_template_projection() {
        let dir = tempdir().unwrap();
        let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
        let studio = vault.create_space("Studio", false).unwrap();
        let field = vault.create_space("Field", true).unwrap();
        let outbound = vault
            .create_object(
                "space-personal-vault",
                ObjectType::Task,
                "Outbound Brief",
                None,
            )
            .unwrap();
        vault
            .create_share_grant(&outbound.id, &studio.space_id)
            .unwrap();
        let inbound = vault
            .create_object(&field.space_id, ObjectType::Note, "Inbound Note", None)
            .unwrap();
        vault
            .create_share_grant(&inbound.id, "space-personal-vault")
            .unwrap();

        let mut snapshot = UiViewportSnapshot::from_vault(&vault, "space-personal-vault");
        assert!(snapshot.share_outbound_summary.contains("Outbound Brief"));
        assert!(snapshot.share_outbound_summary.contains("UCAN"));
        assert!(!snapshot.share_outbound_summary.contains("Inbound Note"));
        assert!(snapshot.share_inbound_summary.contains("Inbound Note"));
        assert!(!snapshot.share_inbound_summary.contains("Outbound Brief"));
        assert!(snapshot.share_group_summary.contains("Space · Studio"));
        assert!(snapshot.share_group_summary.contains("Space · Field"));
        let grouped = snapshot.share_group_summary.to_lowercase();
        assert!(!grouped.contains("owner"));
        assert!(!grouped.contains("editor"));
        assert!(!grouped.contains("viewer"));
        assert!(!grouped.contains("invite"));
        assert!(!snapshot.share_revoke_target.is_empty());
        assert_eq!(
            snapshot
                .shared_data
                .as_ref()
                .unwrap()
                .active_outbound_grants
                .len(),
            1
        );
        assert_eq!(
            snapshot
                .shared_data
                .as_ref()
                .unwrap()
                .active_inbound_grants
                .len(),
            1
        );

        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::SaveTypeSchema {
                type_key: "task".to_string(),
                property_name: "Lane".to_string(),
                property_format: "number".to_string(),
            },
        );
        assert!(snapshot.schema_property_summary.contains("lane:number"));

        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::CreateCustomType {
                name: "Vendor".to_string(),
                default_properties_csv: "Region, Notes".to_string(),
            },
        );
        assert_eq!(snapshot.selected_type_key, "vendor");
        assert!(snapshot.schema_property_summary.contains("region:text"));
        assert!(snapshot.schema_property_summary.contains("notes:text"));

        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::SaveTemplate {
                name: "Standup".to_string(),
                target_type_key: "task".to_string(),
                block_lines: "/h1 Agenda | /todo Bring notes".to_string(),
            },
        );
        assert_eq!(snapshot.ui_templates.len(), 1);
        assert!(snapshot.ui_templates[0]
            .block_preview
            .contains("/h1 Agenda"));
        assert!(snapshot.ui_templates[0]
            .block_preview
            .contains("/todo Bring notes"));
        let template_id = snapshot.selected_template_id.clone();
        assert_eq!(template_id, snapshot.ui_templates[0].id);

        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::ApplyTemplate {
                template_id: template_id.clone(),
            },
        );
        assert_eq!(
            snapshot.active_object_card.as_ref().unwrap().title,
            "Standup"
        );
        assert!(snapshot
            .active_object_blocks
            .iter()
            .any(|block| block.block_type == "h1" && block.text == "Agenda"));
        assert!(snapshot
            .active_object_blocks
            .iter()
            .any(|block| block.block_type == "todo" && block.text == "Bring notes"));

        let target = snapshot.share_revoke_target.clone();
        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::RevokeShareGrant {
                grant_id: target.clone(),
            },
        );
        let revoked = snapshot
            .ui_share_grants
            .iter()
            .find(|row| row.grant_id == target)
            .unwrap();
        assert!(revoked.revoked);
        assert!(!revoked.ucan_cid.is_empty());
        assert_eq!(revoked.visibility_label, "UCAN share");
    }

    /// Dewey: `CVS.BLK.210.302.DSK` — backspace merge is applied through the shell intent.
    #[tokio::test]
    async fn cvs_blk_210_302_merge_editor_block_intent() {
        let dir = tempdir().unwrap();
        let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
        let mut snapshot = UiViewportSnapshot::from_vault(&vault, "space-personal-vault");
        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::CreateObject {
                type_key: "task".to_string(),
                title: "Merge".to_string(),
                initial_status: None,
            },
        );
        let object_id = snapshot.active_object_card.as_ref().unwrap().id.clone();
        let first_id = snapshot.active_object_blocks[0].id.clone();
        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::UpdateBlockText {
                object_id: object_id.clone(),
                block_id: first_id.clone(),
                new_text: "Hello ".to_string(),
            },
        );
        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::SplitOrInsertBlock {
                object_id: object_id.clone(),
                after_block_id: first_id,
            },
        );
        let second_id = snapshot.active_object_blocks[1].id.clone();
        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::UpdateBlockText {
                object_id: object_id.clone(),
                block_id: second_id,
                new_text: "world".to_string(),
            },
        );
        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::MergeEditorBlock {
                note_id: object_id,
                block_index: 1,
            },
        );
        assert_eq!(snapshot.active_object_blocks.len(), 1);
        assert_eq!(snapshot.active_object_blocks[0].text, "Hello world");
    }
}
