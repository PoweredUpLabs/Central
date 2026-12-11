use db_core::model::view::ViewLayout;
pub use db_core::types::{
    AgentProperties, BinEntry, Blake3Hash, ChannelPreferences, ExtensionCapabilityManifest,
    FilterOperator, FilterPredicate, HeaderPosition, InferenceRoutePreference, JoinedCommunityHub,
    LegacyViewMode, ObjectDoc, ObjectId, ObjectLayout, ObjectType, ObjectTypeCategory,
    ObjectTypeLayoutConfig, PackManifest, PropertiesViewMode, PropertyDefinition, PropertyFormat,
    PropertyKind, PropertyUsageRow, PropertyValue, RegisteredProperty, RemovalHistoryEntry,
    SelectOptionPill, ShareGrant, SidebarViewMode, SortOrder, SortRule, SpaceConfig, SpaceId,
    TemplateSchema, TypeSchema, ViewProperties, Visibility,
};
use editor_block::{BlockKind, BlockNode};
use serde::{Deserialize, Serialize};

// ============================================================================
// 0. Outer Channels Rail Contract (`ChannelsRailContract` — Screenshots 01–04)
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChannelSpaceRailItem {
    pub space_id: SpaceId,
    pub name: String,
    pub subtitle: String,
    pub icon_token: String,
    pub is_pinned: bool,
    pub is_selected: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChannelUserProfileFooter {
    pub username: String,
    /// Full Ed25519 public key hex for the vault inspector (`SHL.SET.220.101.DSK`).
    pub public_key_hex: String,
    pub avatar_cid: Option<Blake3Hash>,
    pub sync_paused: bool,
    pub unread_notifications: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChannelsRailContract {
    pub filter_query: String,
    pub pinned_spaces: Vec<ChannelSpaceRailItem>,
    pub unpinned_spaces: Vec<ChannelSpaceRailItem>,
    pub community_hubs: Vec<JoinedCommunityHub>,
    pub user_profile: ChannelUserProfileFooter,
}

// ============================================================================
// 1. Sidebar Component Contract (`Sidebar` — Inner Space Sidebar)
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SidebarSpaceItem {
    pub space_id: SpaceId,
    pub display_name: String,
    pub icon_token: String,
    pub visibility: Visibility,
    pub unread_conflict_count: u32,
    pub is_active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SidebarViewItem {
    pub view_id: ObjectId,
    pub title: String,
    pub layout_mode: LegacyViewMode,
    pub badge_count: u32,
    pub is_pinned: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SidebarAgentItem {
    pub agent_id: ObjectId,
    pub name: String,
    pub status_label: String,
    pub routing_badge: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SidebarPinnedWidgetCard {
    pub widget_id: String,
    pub target_object_id: ObjectId,
    pub title: String,
    pub icon_token: String,
    pub accent_color_token: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SidebarObjectLinkItem {
    pub object_id: ObjectId,
    pub title: String,
    pub object_type: ObjectType,
    pub icon_token: String,
    pub is_completed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SidebarTypeTreeNode {
    pub object_type: ObjectType,
    pub plural_label: String,
    pub icon_token: String,
    pub object_count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SidebarContract {
    pub active_space_id: SpaceId,
    pub banner_cid: Option<Blake3Hash>,
    pub sidebar_view_mode: SidebarViewMode,
    pub spaces: Vec<SidebarSpaceItem>,
    pub pinned_widgets: Vec<SidebarPinnedWidgetCard>,
    pub favorites: Vec<SidebarObjectLinkItem>,
    pub recently_edited: Vec<SidebarObjectLinkItem>,
    pub types_tree: Vec<SidebarTypeTreeNode>,
    pub views: Vec<SidebarViewItem>,
    pub pinned_objects: Vec<ObjectId>,
    pub agents: Vec<SidebarAgentItem>,
    pub bin_item_count: u32,
    pub shared_data_badge_count: u32,
    pub marketplace_updates_count: u32,
}

// ============================================================================
// 2. TopBar Component Contract (`TopBar`)
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SyncHealthState {
    OfflineLocal,
    SyncingPeers { connected_peers: u32 },
    SyncedUpToDate { connected_peers: u32 },
    ConflictAttentionRequired { conflict_count: u32 },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BreadcrumbSegment {
    pub object_id: ObjectId,
    pub label: String,
    pub icon_token: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConflictBannerModel {
    pub object_id: ObjectId,
    pub property_key: String,
    pub branch_summaries: Vec<String>,
    pub pepper_suggestion: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TopBarContract {
    pub breadcrumbs: Vec<BreadcrumbSegment>,
    pub active_view_mode: ViewLayout,
    pub sync_health: SyncHealthState,
    pub active_conflicts: Vec<ConflictBannerModel>,
    pub search_query: String,
    pub pepper_drawer_open: bool,
}

// ============================================================================
// 3. KanbanBoard Component Contract (`KanbanBoard`)
// ============================================================================

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KanbanCardContract {
    pub object_id: ObjectId,
    pub title: String,
    pub subtitle: String,
    pub priority_tag: Option<String>,
    pub due_timestamp_ms: Option<i64>,
    pub assignee_name: Option<String>,
    pub thumbnail_cid: Option<Blake3Hash>,
    pub has_conflict: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KanbanColumnContract {
    pub column_id: String,
    pub header_title: String,
    pub accent_color_token: String,
    pub cards: Vec<KanbanCardContract>,
    pub wip_limit: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KanbanBoardContract {
    pub view_id: ObjectId,
    pub group_by_property: String,
    pub columns: Vec<KanbanColumnContract>,
    pub total_card_count: u32,
}

// ============================================================================
// 4. RadialClockPicker Component Contract (`RadialClockPicker`)
// ============================================================================

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClockArcSliceContract {
    pub time_block_id: ObjectId,
    pub label: String,
    pub start_minute_24h: u16,
    pub duration_minutes: u16,
    pub start_angle_deg: f32,
    pub sweep_angle_deg: f32,
    pub color_token: String,
    pub billable: bool,
    pub linked_task_id: Option<ObjectId>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RadialClockPickerContract {
    pub date_iso: String,
    pub current_minute_24h: u16,
    pub slices: Vec<ClockArcSliceContract>,
    pub selected_slice_id: Option<ObjectId>,
    pub total_scheduled_minutes: u16,
    pub total_billable_minutes: u16,
}

impl RadialClockPickerContract {
    /// Converts `(start_minute_24h, duration_minutes)` into deterministic 24-hour dial angles (`0..360` degrees).
    pub fn minute_to_angle_deg(minute_24h: u16) -> f32 {
        ((minute_24h % 1440) as f32 / 1440.0) * 360.0
    }
}

// ============================================================================
// 5. DoubleEntryLedger Component Contract (`DoubleEntryLedger`)
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountBalancePillContract {
    pub account_path: String,
    pub balance_cents: i64,
    pub formatted_balance: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LedgerEntryRowContract {
    pub transaction_id: ObjectId,
    pub posted_at_ms: i64,
    pub description: String,
    pub debit_account: String,
    pub credit_account: String,
    pub amount_cents: i64,
    pub tax_deductible_1099: bool,
    pub receipt_cid: Option<Blake3Hash>,
    pub reconciled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DoubleEntryLedgerContract {
    pub view_id: ObjectId,
    pub space_id: SpaceId,
    pub account_balances: Vec<AccountBalancePillContract>,
    pub rows: Vec<LedgerEntryRowContract>,
    pub total_debits_cents: i64,
    pub total_credits_cents: i64,
    pub is_balanced: bool,
    pub deductible_1099_total_cents: i64,
}

// ============================================================================
// 6. SharedDataDashboard Component Contract (`SharedDataDashboard`)
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShareDirection {
    OutboundFromVault,
    InboundToVault,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SharedGrantRowContract {
    pub grant_id: String,
    pub object_id: ObjectId,
    pub object_title: String,
    pub object_type: ObjectType,
    pub direction: ShareDirection,
    pub source_space: SpaceId,
    pub target_space: SpaceId,
    pub exported_public_properties: Vec<String>,
    pub redacted_private_count: u32,
    pub ucan_token_cid: String,
    pub revoked: bool,
    pub created_at_ms: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SharedDataDashboardContract {
    pub active_outbound_grants: Vec<SharedGrantRowContract>,
    pub active_inbound_grants: Vec<SharedGrantRowContract>,
    pub revoked_audit_log: Vec<SharedGrantRowContract>,
}

// ============================================================================
// 7. BlockEditorCanvas Component Contract (`BlockEditorCanvas`)
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlockKindTag {
    Heading1,
    Heading2,
    Heading3,
    Paragraph,
    Code,
    TaskItem,
    ObjectEmbed,
    MediaAttachment,
    BulletedItem,
    NumberedItem,
    Quote,
    Toggle,
    Callout,
    Divider,
    Table,
    LinkCard,
    InlineProperty,
    TableOfContents,
    Columns,
    MentionText,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockItemContract {
    pub block_id: String,
    pub block_index: u32,
    pub kind_tag: BlockKindTag,
    pub primary_text: String,
    pub secondary_meta: String,
    pub checked: bool,
    pub thumbnail_cid: Option<Blake3Hash>,
    pub embedded_object_id: Option<ObjectId>,
}

impl BlockItemContract {
    pub fn from_block_node(index: usize, node: &BlockNode) -> Self {
        match &node.kind {
            BlockKind::Heading { level, text } => Self {
                block_id: node.id.clone(),
                block_index: index as u32,
                kind_tag: match level {
                    1 => BlockKindTag::Heading1,
                    2 => BlockKindTag::Heading2,
                    _ => BlockKindTag::Heading3,
                },
                primary_text: text.clone(),
                secondary_meta: format!("H{level}"),
                checked: false,
                thumbnail_cid: None,
                embedded_object_id: None,
            },
            BlockKind::Paragraph { text } => Self {
                block_id: node.id.clone(),
                block_index: index as u32,
                kind_tag: BlockKindTag::Paragraph,
                primary_text: text.clone(),
                secondary_meta: String::new(),
                checked: false,
                thumbnail_cid: None,
                embedded_object_id: None,
            },
            BlockKind::Code { language, code } => Self {
                block_id: node.id.clone(),
                block_index: index as u32,
                kind_tag: BlockKindTag::Code,
                primary_text: code.clone(),
                secondary_meta: language.clone(),
                checked: false,
                thumbnail_cid: None,
                embedded_object_id: None,
            },
            BlockKind::TaskItem { text, checked } => Self {
                block_id: node.id.clone(),
                block_index: index as u32,
                kind_tag: BlockKindTag::TaskItem,
                primary_text: text.clone(),
                secondary_meta: String::new(),
                checked: *checked,
                thumbnail_cid: None,
                embedded_object_id: None,
            },
            BlockKind::ObjectEmbed {
                target_object_id,
                display_mode,
            } => Self {
                block_id: node.id.clone(),
                block_index: index as u32,
                kind_tag: BlockKindTag::ObjectEmbed,
                primary_text: target_object_id.clone(),
                secondary_meta: display_mode.clone(),
                checked: false,
                thumbnail_cid: None,
                embedded_object_id: Some(target_object_id.clone()),
            },
            BlockKind::MediaAttachment {
                blob_cid,
                thumbnail_cid,
                caption,
                mime_type,
            } => Self {
                block_id: node.id.clone(),
                block_index: index as u32,
                kind_tag: BlockKindTag::MediaAttachment,
                primary_text: caption.clone(),
                secondary_meta: format!("{mime_type} ({blob_cid})"),
                checked: false,
                thumbnail_cid: thumbnail_cid.clone(),
                embedded_object_id: None,
            },
            BlockKind::BulletedItem { text } => Self {
                block_id: node.id.clone(),
                block_index: index as u32,
                kind_tag: BlockKindTag::BulletedItem,
                primary_text: text.clone(),
                secondary_meta: "bullet".to_string(),
                checked: false,
                thumbnail_cid: None,
                embedded_object_id: None,
            },
            BlockKind::NumberedItem { text } => Self {
                block_id: node.id.clone(),
                block_index: index as u32,
                kind_tag: BlockKindTag::NumberedItem,
                primary_text: text.clone(),
                secondary_meta: "numbered".to_string(),
                checked: false,
                thumbnail_cid: None,
                embedded_object_id: None,
            },
            BlockKind::Quote { text } => Self {
                block_id: node.id.clone(),
                block_index: index as u32,
                kind_tag: BlockKindTag::Quote,
                primary_text: text.clone(),
                secondary_meta: "quote".to_string(),
                checked: false,
                thumbnail_cid: None,
                embedded_object_id: None,
            },
            BlockKind::Toggle {
                summary,
                body,
                open,
            } => Self {
                block_id: node.id.clone(),
                block_index: index as u32,
                kind_tag: BlockKindTag::Toggle,
                primary_text: summary.clone(),
                secondary_meta: body.clone(),
                checked: *open,
                thumbnail_cid: None,
                embedded_object_id: None,
            },
            BlockKind::Callout { text, tone } => Self {
                block_id: node.id.clone(),
                block_index: index as u32,
                kind_tag: BlockKindTag::Callout,
                primary_text: text.clone(),
                secondary_meta: tone.clone(),
                checked: false,
                thumbnail_cid: None,
                embedded_object_id: None,
            },
            BlockKind::Divider { rule } => Self {
                block_id: node.id.clone(),
                block_index: index as u32,
                kind_tag: BlockKindTag::Divider,
                primary_text: String::new(),
                secondary_meta: rule.clone(),
                checked: false,
                thumbnail_cid: None,
                embedded_object_id: None,
            },
            BlockKind::Table { headers, rows } => Self {
                block_id: node.id.clone(),
                block_index: index as u32,
                kind_tag: BlockKindTag::Table,
                primary_text: rows
                    .iter()
                    .map(|row| row.join("\t"))
                    .collect::<Vec<_>>()
                    .join("\n"),
                secondary_meta: headers.join("\t"),
                checked: false,
                thumbnail_cid: None,
                embedded_object_id: None,
            },
            BlockKind::LinkCard {
                target_object_id,
                title,
                style,
            } => Self {
                block_id: node.id.clone(),
                block_index: index as u32,
                kind_tag: BlockKindTag::LinkCard,
                primary_text: title.clone(),
                secondary_meta: style.as_block_type().to_string(),
                checked: false,
                thumbnail_cid: None,
                embedded_object_id: Some(target_object_id.clone()),
            },
            BlockKind::InlineProperty {
                source_object_id,
                property_key,
                label,
                value,
            } => Self {
                block_id: node.id.clone(),
                block_index: index as u32,
                kind_tag: BlockKindTag::InlineProperty,
                primary_text: value.clone(),
                secondary_meta: format!("{property_key}\t{label}"),
                checked: false,
                thumbnail_cid: None,
                embedded_object_id: Some(source_object_id.clone()),
            },
            BlockKind::TableOfContents { depth } => Self {
                block_id: node.id.clone(),
                block_index: index as u32,
                kind_tag: BlockKindTag::TableOfContents,
                primary_text: format!("depth:{depth}"),
                secondary_meta: "toc".to_string(),
                checked: false,
                thumbnail_cid: None,
                embedded_object_id: None,
            },
            BlockKind::Columns { left, right } => Self {
                block_id: node.id.clone(),
                block_index: index as u32,
                kind_tag: BlockKindTag::Columns,
                primary_text: left.clone(),
                secondary_meta: right.clone(),
                checked: false,
                thumbnail_cid: None,
                embedded_object_id: None,
            },
            BlockKind::MentionText { text, mentions } => Self {
                block_id: node.id.clone(),
                block_index: index as u32,
                kind_tag: BlockKindTag::MentionText,
                primary_text: text.clone(),
                secondary_meta: mentions
                    .iter()
                    .map(|mention| {
                        format!(
                            "{}:{}:{}",
                            mention.kind.as_str(),
                            mention.target_id,
                            mention.label
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(";"),
                checked: false,
                thumbnail_cid: None,
                embedded_object_id: None,
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditorCursorSelection {
    pub block_index: u32,
    pub cursor_byte_offset: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockEditorCanvasContract {
    pub note_object_id: ObjectId,
    pub note_title: String,
    pub blocks: Vec<BlockItemContract>,
    pub selection: Option<EditorCursorSelection>,
    pub pending_compaction_ops: u32,
    pub read_only: bool,
}

// ============================================================================
// 8. Anytype Channel Settings & Preferences (`ChannelPreferencesContract` — Screenshot 01)
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChannelSettingsSection {
    // Preferences
    General,
    Notifications,
    RemoteStorage,
    Bin,
    RemovalHistory,
    // Content Model
    ObjectTypes,
    Properties,
    // Integrations
    Import,
    Export,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChannelPreferencesContract {
    pub active_section: ChannelSettingsSection,
    pub preferences: ChannelPreferences,
    pub bin_entries: Vec<BinEntry>,
    pub removal_history: Vec<RemovalHistoryEntry>,
}

// ============================================================================
// 9. Anytype Bento Home Dashboard (`HomeDashboardContract` — Screenshot 02)
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BentoWidgetCardContract {
    pub card_id: String,
    pub target_object_id: ObjectId,
    pub title: String,
    pub icon_token: String,
    pub accent_color_token: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BentoRowContract {
    pub row_index: u32,
    /// Number of columns in this bento row (`1..=3`).
    pub columns: u8,
    pub cards: Vec<BentoWidgetCardContract>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HomeDashboardContract {
    pub home_object_id: ObjectId,
    pub title: String,
    pub icon_token: String,
    /// Subtitle metadata bar items (`["Page", "Atlas", "Spaces +1", "Library", "Tag"]`).
    pub subtitle_pills: Vec<String>,
    pub bento_rows: Vec<BentoRowContract>,
    pub discussion_thread_id: Option<ObjectId>,
    pub discussion_prompt_label: String,
}

// ============================================================================
// 10. Anytype Object Types & Right-Hand Type Editor (`ObjectTypeEditorContract` — Screenshot 03)
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypeSidebarEntryContract {
    pub object_type: ObjectType,
    pub display_name: String,
    pub icon_token: String,
    pub category: ObjectTypeCategory,
    pub is_selected: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypeTemplateCardContract {
    pub template_id: ObjectId,
    pub title: String,
    pub icon_token: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ObjectTypeEditorContract {
    pub space_id: SpaceId,
    pub search_query: String,
    pub my_types: Vec<TypeSidebarEntryContract>,
    pub system_types: Vec<TypeSidebarEntryContract>,
    pub selected_type_config: ObjectTypeLayoutConfig,
    pub templates: Vec<TypeTemplateCardContract>,
    pub has_unsaved_changes: bool,
}

// ============================================================================
// 11. Anytype Properties Registry & Usage Table (`PropertyRegistryContract` — Screenshot 04)
// ============================================================================

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PropertyInspectorContract {
    pub property: RegisteredProperty,
    pub total_objects_count: u32,
    pub usage_rows: Vec<PropertyUsageRow>,
    pub selected_object_ids: Vec<ObjectId>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PropertyRegistryContract {
    pub space_id: SpaceId,
    pub search_query: String,
    pub properties: Vec<RegisteredProperty>,
    pub active_inspector: Option<PropertyInspectorContract>,
}

// ============================================================================
// 12. 3-Tab Extension Library / Marketplace Overlay (`ExtensionLibraryContract` — Nodes 8:79 & 13:1197)
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarketplaceHubItemContract {
    pub hub_id: String,
    pub display_name: String,
    pub relay_url: String,
    pub iroh_node_pubkey: String,
    pub joined: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarketplacePackItemContract {
    pub pack_id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub blake3_cid: String,
    pub installed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarketplaceExtensionItemContract {
    pub extension_id: String,
    pub name: String,
    pub version: String,
    pub runtime_kind: String,
    pub capability_summary: String,
    pub installed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtensionLibraryContract {
    pub is_open: bool,
    pub active_tab: u8,
    pub trigger_icon_token: String,
    pub community_hubs: Vec<MarketplaceHubItemContract>,
    pub workspace_packs: Vec<MarketplacePackItemContract>,
    pub extensions: Vec<MarketplaceExtensionItemContract>,
}
