pub mod contracts;

use contracts::{
    BentoRowContract, BentoWidgetCardContract, BlockEditorCanvasContract, BreadcrumbSegment,
    ChannelPreferencesContract, ChannelSpaceRailItem, ChannelUserProfileFooter,
    ChannelsRailContract, ConflictBannerModel, DoubleEntryLedgerContract,
    ExtensionLibraryContract, HeaderPosition, HomeDashboardContract, KanbanBoardContract,
    KanbanCardContract, KanbanColumnContract, LayoutType, MarketplaceExtensionItemContract,
    MarketplaceHubItemContract, MarketplacePackItemContract, ObjectId, ObjectType,
    ObjectTypeEditorContract, PropertiesViewMode, PropertyFormat, PropertyRegistryContract,
    PropertyValue, RadialClockPickerContract, SelectOptionPill, SharedDataDashboardContract,
    SidebarAgentItem, SidebarContract, SidebarObjectLinkItem, SidebarPinnedWidgetCard,
    SidebarSpaceItem, SidebarTypeTreeNode, SidebarViewItem, SidebarViewMode, SpaceId,
    SyncHealthState, TopBarContract, ViewLayoutMode, Visibility,
};
use serde::{Deserialize, Serialize};
use tokio::sync::mpsc;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "intent", rename_all = "snake_case")]
pub enum UiIntent {
    SwitchSpace {
        space_id: SpaceId,
    },
    FilterChannels {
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
        layout_type: LayoutType,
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
    OpenView {
        view_id: ObjectId,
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
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UiViewportSnapshot {
    pub channels_rail: Option<ChannelsRailContract>,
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
}

impl UiViewportSnapshot {
    /// Seeds the initial Windows 11 4-Zone M3 viewport snapshot directly from real contract types
    /// (`Powerline` ChannelsRail, Widgets SpaceSidebar, `TopBar`, 6-column `Tasks` KanbanBoard,
    /// `Home` Bento dashboard, and 3-Tab `ExtensionLibraryContract`).
    pub fn seed_powerline_win11_shell() -> Self {
        let pinned_spaces = vec![
            ChannelSpaceRailItem {
                space_id: "space-powerline".to_string(),
                name: "Powerline".to_string(),
                subtitle: "Personal Space".to_string(),
                icon_token: "P".to_string(),
                is_pinned: true,
                is_selected: true,
            },
            ChannelSpaceRailItem {
                space_id: "space-bobrik".to_string(),
                name: "bobrik".to_string(),
                subtitle: "Personal Space".to_string(),
                icon_token: "b".to_string(),
                is_pinned: true,
                is_selected: false,
            },
            ChannelSpaceRailItem {
                space_id: "space-field-st".to_string(),
                name: "Field St".to_string(),
                subtitle: "Shared Space".to_string(),
                icon_token: "F".to_string(),
                is_pinned: true,
                is_selected: false,
            },
            ChannelSpaceRailItem {
                space_id: "space-axiom".to_string(),
                name: "Axiom: The Sovernity Party".to_string(),
                subtitle: "Community Space".to_string(),
                icon_token: "A".to_string(),
                is_pinned: true,
                is_selected: false,
            },
            ChannelSpaceRailItem {
                space_id: "space-badger".to_string(),
                name: "Badger".to_string(),
                subtitle: "Event Space".to_string(),
                icon_token: "B".to_string(),
                is_pinned: true,
                is_selected: false,
            },
            ChannelSpaceRailItem {
                space_id: "space-eaccess".to_string(),
                name: "eACCESS Template".to_string(),
                subtitle: "Template Space".to_string(),
                icon_token: "E".to_string(),
                is_pinned: true,
                is_selected: false,
            },
        ];

        let channels_rail = ChannelsRailContract {
            filter_query: String::new(),
            pinned_spaces,
            unpinned_spaces: Vec::new(),
            user_profile: ChannelUserProfileFooter {
                username: "Joshua".to_string(),
                avatar_cid: None,
                sync_paused: false,
                unread_notifications: 1,
            },
        };

        let sidebar = SidebarContract {
            active_space_id: "space-powerline".to_string(),
            banner_cid: None,
            sidebar_view_mode: SidebarViewMode::Widgets,
            spaces: vec![
                SidebarSpaceItem {
                    space_id: "space-powerline".to_string(),
                    display_name: "Powerline".to_string(),
                    icon_token: "P".to_string(),
                    visibility: Visibility::Private,
                    unread_conflict_count: 1,
                    is_active: true,
                },
                SidebarSpaceItem {
                    space_id: "space-bobrik".to_string(),
                    display_name: "bobrik".to_string(),
                    icon_token: "b".to_string(),
                    visibility: Visibility::Private,
                    unread_conflict_count: 0,
                    is_active: false,
                },
                SidebarSpaceItem {
                    space_id: "space-field-st".to_string(),
                    display_name: "Field St".to_string(),
                    icon_token: "F".to_string(),
                    visibility: Visibility::SharedSpace,
                    unread_conflict_count: 0,
                    is_active: false,
                },
                SidebarSpaceItem {
                    space_id: "space-axiom".to_string(),
                    display_name: "Axiom: The Sovernity Party".to_string(),
                    icon_token: "A".to_string(),
                    visibility: Visibility::Public,
                    unread_conflict_count: 0,
                    is_active: false,
                },
                SidebarSpaceItem {
                    space_id: "space-badger".to_string(),
                    display_name: "Badger".to_string(),
                    icon_token: "B".to_string(),
                    visibility: Visibility::SharedSpace,
                    unread_conflict_count: 0,
                    is_active: false,
                },
                SidebarSpaceItem {
                    space_id: "space-eaccess".to_string(),
                    display_name: "eACCESS Template".to_string(),
                    icon_token: "E".to_string(),
                    visibility: Visibility::Private,
                    unread_conflict_count: 0,
                    is_active: false,
                },
            ],
            pinned_widgets: vec![
                SidebarPinnedWidgetCard {
                    widget_id: "view-home".to_string(),
                    target_object_id: "obj-home".to_string(),
                    title: "Home".to_string(),
                    icon_token: "home".to_string(),
                    accent_color_token: "#F43F5E".to_string(),
                },
                SidebarPinnedWidgetCard {
                    widget_id: "view-encounters".to_string(),
                    target_object_id: "obj-encounters".to_string(),
                    title: "Encounters".to_string(),
                    icon_token: "hub".to_string(),
                    accent_color_token: "#3B82F6".to_string(),
                },
                SidebarPinnedWidgetCard {
                    widget_id: "view-access".to_string(),
                    target_object_id: "prop-access".to_string(),
                    title: "ACCESS".to_string(),
                    icon_token: "check_box_outline_blank".to_string(),
                    accent_color_token: "#2C2C35".to_string(),
                },
                SidebarPinnedWidgetCard {
                    widget_id: "view-tasks".to_string(),
                    target_object_id: "view-tasks".to_string(),
                    title: "Tasks".to_string(),
                    icon_token: "check_box".to_string(),
                    accent_color_token: "#F43F5E".to_string(),
                },
                SidebarPinnedWidgetCard {
                    widget_id: "view-items".to_string(),
                    target_object_id: "obj-items".to_string(),
                    title: "Items".to_string(),
                    icon_token: "extension".to_string(),
                    accent_color_token: "#A855F7".to_string(),
                },
            ],
            favorites: vec![SidebarObjectLinkItem {
                object_id: "obj-names-of-things".to_string(),
                title: "Names of Things".to_string(),
                object_type: ObjectType::Page,
                icon_token: "star".to_string(),
                is_completed: false,
            }],
            recently_edited: vec![
                SidebarObjectLinkItem {
                    object_id: "obj-toothpaste".to_string(),
                    title: "Toothpaste".to_string(),
                    object_type: ObjectType::Note,
                    icon_token: "check_box_outline_blank".to_string(),
                    is_completed: false,
                },
                SidebarObjectLinkItem {
                    object_id: "obj-stream-setup-3".to_string(),
                    title: "Stream Setup Level 3".to_string(),
                    object_type: ObjectType::Note,
                    icon_token: "check_box_outline_blank".to_string(),
                    is_completed: false,
                },
                SidebarObjectLinkItem {
                    object_id: "obj-monetization".to_string(),
                    title: "Monetization Options".to_string(),
                    object_type: ObjectType::Note,
                    icon_token: "check_box_outline_blank".to_string(),
                    is_completed: false,
                },
                SidebarObjectLinkItem {
                    object_id: "obj-sony-mic".to_string(),
                    title: "Check out Sony ECM-NW2 Mic".to_string(),
                    object_type: ObjectType::Task,
                    icon_token: "check_box".to_string(),
                    is_completed: true,
                },
                SidebarObjectLinkItem {
                    object_id: "obj-obs-diag".to_string(),
                    title: "Twitch Chat OBS Diag...".to_string(),
                    object_type: ObjectType::Task,
                    icon_token: "check_box".to_string(),
                    is_completed: true,
                },
            ],
            types_tree: vec![
                SidebarTypeTreeNode {
                    object_type: ObjectType::Page,
                    plural_label: "Pages".to_string(),
                    icon_token: "home".to_string(),
                    object_count: 14,
                },
                SidebarTypeTreeNode {
                    object_type: ObjectType::Note,
                    plural_label: "Notes".to_string(),
                    icon_token: "check_box_outline_blank".to_string(),
                    object_count: 42,
                },
                SidebarTypeTreeNode {
                    object_type: ObjectType::Task,
                    plural_label: "Tasks".to_string(),
                    icon_token: "check_box".to_string(),
                    object_count: 24,
                },
                SidebarTypeTreeNode {
                    object_type: ObjectType::Query,
                    plural_label: "Queries".to_string(),
                    icon_token: "search".to_string(),
                    object_count: 6,
                },
                SidebarTypeTreeNode {
                    object_type: ObjectType::TimeBlock,
                    plural_label: "TimeBlocks".to_string(),
                    icon_token: "settings".to_string(),
                    object_count: 8,
                },
                SidebarTypeTreeNode {
                    object_type: ObjectType::Transaction,
                    plural_label: "Transactions".to_string(),
                    icon_token: "star".to_string(),
                    object_count: 31,
                },
            ],
            views: vec![
                SidebarViewItem {
                    view_id: "view-home".to_string(),
                    title: "Home".to_string(),
                    layout_mode: ViewLayoutMode::Table,
                    badge_count: 0,
                    is_pinned: true,
                },
                SidebarViewItem {
                    view_id: "view-encounters".to_string(),
                    title: "Encounters".to_string(),
                    layout_mode: ViewLayoutMode::Table,
                    badge_count: 12,
                    is_pinned: true,
                },
                SidebarViewItem {
                    view_id: "view-access".to_string(),
                    title: "ACCESS".to_string(),
                    layout_mode: ViewLayoutMode::Table,
                    badge_count: 68,
                    is_pinned: true,
                },
                SidebarViewItem {
                    view_id: "view-tasks".to_string(),
                    title: "Tasks".to_string(),
                    layout_mode: ViewLayoutMode::Kanban,
                    badge_count: 24,
                    is_pinned: true,
                },
                SidebarViewItem {
                    view_id: "view-items".to_string(),
                    title: "Items".to_string(),
                    layout_mode: ViewLayoutMode::Table,
                    badge_count: 19,
                    is_pinned: true,
                },
            ],
            pinned_objects: vec!["obj-names-of-things".to_string()],
            agents: vec![SidebarAgentItem {
                agent_id: "agent-pepper-core".to_string(),
                name: "Pepper Sovereign".to_string(),
                status_label: "Ready".to_string(),
                routing_badge: "Local GGUF".to_string(),
            }],
            bin_item_count: 3,
            shared_data_badge_count: 4,
            marketplace_updates_count: 2,
        };

        let top_bar = TopBarContract {
            breadcrumbs: vec![
                BreadcrumbSegment {
                    object_id: "space-powerline".to_string(),
                    label: "Powerline".to_string(),
                    icon_token: "home".to_string(),
                },
                BreadcrumbSegment {
                    object_id: "view-tasks".to_string(),
                    label: "Tasks (M3 Kanban)".to_string(),
                    icon_token: "check_box".to_string(),
                },
            ],
            active_view_mode: ViewLayoutMode::Kanban,
            sync_health: SyncHealthState::SyncedUpToDate { connected_peers: 3 },
            active_conflicts: vec![ConflictBannerModel {
                object_id: "person-contractor-01".to_string(),
                property_key: "phone".to_string(),
                branch_summaries: vec![
                    "+1-303-555-0100".to_string(),
                    "+1-720-555-0199".to_string(),
                ],
                pepper_suggestion: "Mediate CRDT conflict via Pepper AI".to_string(),
            }],
            search_query: String::new(),
            pepper_drawer_open: false,
        };

        let kanban = KanbanBoardContract {
            view_id: "view-tasks".to_string(),
            group_by_property: "status".to_string(),
            total_card_count: 24,
            columns: vec![
                KanbanColumnContract {
                    column_id: "Backlog".to_string(),
                    header_title: "Backlog".to_string(),
                    accent_color_token: "#3B82F6".to_string(),
                    wip_limit: None,
                    cards: vec![
                        KanbanCardContract {
                            object_id: "task-backlog-1".to_string(),
                            title: "Lockly warranty?".to_string(),
                            subtitle: "Priority 3 · Backlog · 15".to_string(),
                            priority_tag: Some("Backlog".to_string()),
                            due_timestamp_ms: None,
                            assignee_name: Some("Joshua".to_string()),
                            thumbnail_cid: None,
                            has_conflict: false,
                        },
                        KanbanCardContract {
                            object_id: "task-backlog-2".to_string(),
                            title: "Take all the above to create a singular mantra".to_string(),
                            subtitle: "Priority 3 · Backlog".to_string(),
                            priority_tag: Some("Backlog".to_string()),
                            due_timestamp_ms: None,
                            assignee_name: Some("Joshua".to_string()),
                            thumbnail_cid: None,
                            has_conflict: false,
                        },
                        KanbanCardContract {
                            object_id: "task-backlog-3".to_string(),
                            title: "Call Daffin".to_string(),
                            subtitle: "Priority 3 · Backlog".to_string(),
                            priority_tag: Some("Phone".to_string()),
                            due_timestamp_ms: None,
                            assignee_name: None,
                            thumbnail_cid: None,
                            has_conflict: false,
                        },
                        KanbanCardContract {
                            object_id: "task-backlog-4".to_string(),
                            title: "Apply to Brown Note".to_string(),
                            subtitle: "Priority 5 · Backlog".to_string(),
                            priority_tag: Some("Computer".to_string()),
                            due_timestamp_ms: None,
                            assignee_name: None,
                            thumbnail_cid: None,
                            has_conflict: false,
                        },
                    ],
                },
                KanbanColumnContract {
                    column_id: "Design".to_string(),
                    header_title: "Design".to_string(),
                    accent_color_token: "#A855F7".to_string(),
                    wip_limit: None,
                    cards: vec![
                        KanbanCardContract {
                            object_id: "task-design-1".to_string(),
                            title: "Pest Control".to_string(),
                            subtitle: "Feb 20, 2025 · Phone · 1 Hour".to_string(),
                            priority_tag: Some("Phone · 1 Hour".to_string()),
                            due_timestamp_ms: None,
                            assignee_name: None,
                            thumbnail_cid: None,
                            has_conflict: false,
                        },
                        KanbanCardContract {
                            object_id: "task-design-2".to_string(),
                            title: "Schedule Family Time".to_string(),
                            subtitle: "Priority 4 · Design · 30".to_string(),
                            priority_tag: Some("Home".to_string()),
                            due_timestamp_ms: None,
                            assignee_name: None,
                            thumbnail_cid: None,
                            has_conflict: false,
                        },
                        KanbanCardContract {
                            object_id: "task-design-3".to_string(),
                            title: "Create Jotform API for Anytype".to_string(),
                            subtitle: "Priority 5 · Design · 1".to_string(),
                            priority_tag: Some("Computer".to_string()),
                            due_timestamp_ms: None,
                            assignee_name: None,
                            thumbnail_cid: None,
                            has_conflict: false,
                        },
                        KanbanCardContract {
                            object_id: "task-design-4".to_string(),
                            title: "Setup 3D Printer".to_string(),
                            subtitle: "Priority 3 · Design".to_string(),
                            priority_tag: Some("Home".to_string()),
                            due_timestamp_ms: None,
                            assignee_name: None,
                            thumbnail_cid: None,
                            has_conflict: false,
                        },
                    ],
                },
                KanbanColumnContract {
                    column_id: "To-Do".to_string(),
                    header_title: "To-Do".to_string(),
                    accent_color_token: "#F43F5E".to_string(),
                    wip_limit: None,
                    cards: vec![
                        KanbanCardContract {
                            object_id: "task-todo-1".to_string(),
                            title: "Update QR Tiger".to_string(),
                            subtitle: "Priority 5 · To-Do".to_string(),
                            priority_tag: Some("Computer".to_string()),
                            due_timestamp_ms: None,
                            assignee_name: None,
                            thumbnail_cid: None,
                            has_conflict: false,
                        },
                        KanbanCardContract {
                            object_id: "task-todo-2".to_string(),
                            title: "Anvil".to_string(),
                            subtitle: "May 29, 2025 · Computer · 1 Hour".to_string(),
                            priority_tag: Some("Computer · 1 Hour".to_string()),
                            due_timestamp_ms: None,
                            assignee_name: None,
                            thumbnail_cid: None,
                            has_conflict: false,
                        },
                        KanbanCardContract {
                            object_id: "task-todo-3".to_string(),
                            title: "Moonpay Crypto Money back".to_string(),
                            subtitle: "Jan 27, 2025 · Computer · 10 Min".to_string(),
                            priority_tag: Some("Computer · 10 Min".to_string()),
                            due_timestamp_ms: None,
                            assignee_name: None,
                            thumbnail_cid: None,
                            has_conflict: false,
                        },
                        KanbanCardContract {
                            object_id: "task-todo-4".to_string(),
                            title: "Vacuum Room floor".to_string(),
                            subtitle: "Feb 16, 2025 · Home · 30 Min".to_string(),
                            priority_tag: Some("Home · 30 Min".to_string()),
                            due_timestamp_ms: None,
                            assignee_name: None,
                            thumbnail_cid: None,
                            has_conflict: false,
                        },
                    ],
                },
                KanbanColumnContract {
                    column_id: "Doing".to_string(),
                    header_title: "Doing".to_string(),
                    accent_color_token: "#EF4444".to_string(),
                    wip_limit: Some(5),
                    cards: vec![
                        KanbanCardContract {
                            object_id: "task-doing-1".to_string(),
                            title: "Delete Gmail accounts".to_string(),
                            subtitle: "Priority 5 · 15 Min".to_string(),
                            priority_tag: Some("15 Min".to_string()),
                            due_timestamp_ms: None,
                            assignee_name: None,
                            thumbnail_cid: None,
                            has_conflict: false,
                        },
                        KanbanCardContract {
                            object_id: "task-doing-2".to_string(),
                            title: "Brendan Fi Billing".to_string(),
                            subtitle: "Jun 11, 2025 · Computer · 1 Day".to_string(),
                            priority_tag: Some("Computer · 1 Day".to_string()),
                            due_timestamp_ms: None,
                            assignee_name: None,
                            thumbnail_cid: None,
                            has_conflict: false,
                        },
                        KanbanCardContract {
                            object_id: "task-doing-3".to_string(),
                            title: "Name Devices".to_string(),
                            subtitle: "Jun 9, 2025 · Computer · 1 Hour".to_string(),
                            priority_tag: Some("Computer · 1 Hour".to_string()),
                            due_timestamp_ms: None,
                            assignee_name: None,
                            thumbnail_cid: None,
                            has_conflict: false,
                        },
                        KanbanCardContract {
                            object_id: "task-doing-4".to_string(),
                            title: "Tidy up Room".to_string(),
                            subtitle: "Jun 9, 2025 · Home · 1 Hour".to_string(),
                            priority_tag: Some("Home · 1 Hour".to_string()),
                            due_timestamp_ms: None,
                            assignee_name: None,
                            thumbnail_cid: None,
                            has_conflict: false,
                        },
                    ],
                },
                KanbanColumnContract {
                    column_id: "Review".to_string(),
                    header_title: "Review".to_string(),
                    accent_color_token: "#F59E0B".to_string(),
                    wip_limit: None,
                    cards: vec![
                        KanbanCardContract {
                            object_id: "task-review-1".to_string(),
                            title: "Change Canva Email To Labs".to_string(),
                            subtitle: "Sep 14, 2025 · Computer · 10 Min".to_string(),
                            priority_tag: Some("Computer · 10 Min".to_string()),
                            due_timestamp_ms: None,
                            assignee_name: None,
                            thumbnail_cid: None,
                            has_conflict: false,
                        },
                        KanbanCardContract {
                            object_id: "task-review-2".to_string(),
                            title: "Fire Extinguishers".to_string(),
                            subtitle: "Sep 17, 2025 · Errand".to_string(),
                            priority_tag: Some("Errand".to_string()),
                            due_timestamp_ms: None,
                            assignee_name: None,
                            thumbnail_cid: None,
                            has_conflict: false,
                        },
                        KanbanCardContract {
                            object_id: "task-review-3".to_string(),
                            title: "Goodwill".to_string(),
                            subtitle: "Sep 16, 2025 · Errand".to_string(),
                            priority_tag: Some("Errand".to_string()),
                            due_timestamp_ms: None,
                            assignee_name: None,
                            thumbnail_cid: None,
                            has_conflict: false,
                        },
                        KanbanCardContract {
                            object_id: "task-review-4".to_string(),
                            title: "Finish Resume".to_string(),
                            subtitle: "Priority 1 · Review".to_string(),
                            priority_tag: Some("Computer".to_string()),
                            due_timestamp_ms: None,
                            assignee_name: None,
                            thumbnail_cid: None,
                            has_conflict: false,
                        },
                    ],
                },
                KanbanColumnContract {
                    column_id: "Done".to_string(),
                    header_title: "Done".to_string(),
                    accent_color_token: "#22C55E".to_string(),
                    wip_limit: None,
                    cards: vec![
                        KanbanCardContract {
                            object_id: "task-done-1".to_string(),
                            title: "25-01-11 Karma House".to_string(),
                            subtitle: "Jan 11, 2025 · Done".to_string(),
                            priority_tag: Some("Done".to_string()),
                            due_timestamp_ms: None,
                            assignee_name: None,
                            thumbnail_cid: None,
                            has_conflict: false,
                        },
                        KanbanCardContract {
                            object_id: "task-done-2".to_string(),
                            title: "Plaster Closet Door".to_string(),
                            subtitle: "Jan 21, 2025 · Done · 15".to_string(),
                            priority_tag: Some("Home".to_string()),
                            due_timestamp_ms: None,
                            assignee_name: None,
                            thumbnail_cid: None,
                            has_conflict: false,
                        },
                        KanbanCardContract {
                            object_id: "task-done-3".to_string(),
                            title: "26th Badger Bass Camp Permits".to_string(),
                            subtitle: "Feb 20, 2025 · Computer · 1 Hour".to_string(),
                            priority_tag: Some("Computer · 1 Hour".to_string()),
                            due_timestamp_ms: None,
                            assignee_name: None,
                            thumbnail_cid: None,
                            has_conflict: false,
                        },
                        KanbanCardContract {
                            object_id: "task-done-4".to_string(),
                            title: "Pay Rent".to_string(),
                            subtitle: "Priority 1 · Done".to_string(),
                            priority_tag: Some("Done".to_string()),
                            due_timestamp_ms: None,
                            assignee_name: None,
                            thumbnail_cid: None,
                            has_conflict: false,
                        },
                    ],
                },
            ],
        };

        let home_dashboard = HomeDashboardContract {
            home_object_id: "obj-home".to_string(),
            title: "Home".to_string(),
            icon_token: "home".to_string(),
            subtitle_pills: vec![
                "Page".to_string(),
                "Atlas".to_string(),
                "Spaces +1".to_string(),
                "Library".to_string(),
                "Tag".to_string(),
            ],
            bento_rows: vec![
                BentoRowContract {
                    row_index: 0,
                    columns: 1,
                    cards: vec![BentoWidgetCardContract {
                        card_id: "bento-getting-started".to_string(),
                        target_object_id: "obj-getting-started".to_string(),
                        title: "Getting Started".to_string(),
                        icon_token: "star".to_string(),
                        accent_color_token: "#3B82F6".to_string(),
                    }],
                },
                BentoRowContract {
                    row_index: 1,
                    columns: 2,
                    cards: vec![
                        BentoWidgetCardContract {
                            card_id: "bento-encounters".to_string(),
                            target_object_id: "obj-encounters".to_string(),
                            title: "Encounters".to_string(),
                            icon_token: "hub".to_string(),
                            accent_color_token: "#3B82F6".to_string(),
                        },
                        BentoWidgetCardContract {
                            card_id: "bento-tasks".to_string(),
                            target_object_id: "view-tasks".to_string(),
                            title: "Tasks".to_string(),
                            icon_token: "check_box".to_string(),
                            accent_color_token: "#F43F5E".to_string(),
                        },
                    ],
                },
                BentoRowContract {
                    row_index: 2,
                    columns: 3,
                    cards: vec![
                        BentoWidgetCardContract {
                            card_id: "bento-debts".to_string(),
                            target_object_id: "obj-debts".to_string(),
                            title: "Debts".to_string(),
                            icon_token: "settings".to_string(),
                            accent_color_token: "#EF4444".to_string(),
                        },
                        BentoWidgetCardContract {
                            card_id: "bento-clients".to_string(),
                            target_object_id: "obj-clients".to_string(),
                            title: "Clients".to_string(),
                            icon_token: "person".to_string(),
                            accent_color_token: "#10B981".to_string(),
                        },
                        BentoWidgetCardContract {
                            card_id: "bento-pricing".to_string(),
                            target_object_id: "obj-pricing".to_string(),
                            title: "Pricing".to_string(),
                            icon_token: "star".to_string(),
                            accent_color_token: "#F59E0B".to_string(),
                        },
                    ],
                },
                BentoRowContract {
                    row_index: 3,
                    columns: 3,
                    cards: vec![
                        BentoWidgetCardContract {
                            card_id: "bento-priorities".to_string(),
                            target_object_id: "obj-priorities".to_string(),
                            title: "Priorities".to_string(),
                            icon_token: "stars_filled".to_string(),
                            accent_color_token: "#A855F7".to_string(),
                        },
                        BentoWidgetCardContract {
                            card_id: "bento-journey".to_string(),
                            target_object_id: "obj-journey".to_string(),
                            title: "The Journey".to_string(),
                            icon_token: "hub".to_string(),
                            accent_color_token: "#06B6D4".to_string(),
                        },
                        BentoWidgetCardContract {
                            card_id: "bento-master-plan".to_string(),
                            target_object_id: "obj-master-plan".to_string(),
                            title: "Master Plan".to_string(),
                            icon_token: "check_box".to_string(),
                            accent_color_token: "#22C55E".to_string(),
                        },
                    ],
                },
            ],
            discussion_thread_id: Some("thread-home-discussion".to_string()),
            discussion_prompt_label: "Start a discussion".to_string(),
        };

        let extension_library = ExtensionLibraryContract {
            is_open: false,
            active_tab: 0,
            trigger_icon_token: "extension".to_string(),
            community_hubs: vec![
                MarketplaceHubItemContract {
                    hub_id: "hub-subterra-metro".to_string(),
                    display_name: "SubTerra Metro Hub".to_string(),
                    relay_url: "https://relay.subterra.metro".to_string(),
                    iroh_node_pubkey: "iroh-subterra-ed25519-root".to_string(),
                    joined: true,
                },
                MarketplaceHubItemContract {
                    hub_id: "hub-axiom-policy".to_string(),
                    display_name: "Axiom Public Policy Relay".to_string(),
                    relay_url: "https://relay.axiom.org".to_string(),
                    iroh_node_pubkey: "iroh-axiom-ed25519-root".to_string(),
                    joined: false,
                },
            ],
            workspace_packs: vec![
                MarketplacePackItemContract {
                    pack_id: "pack-freelance-ops".to_string(),
                    name: "pack-freelance-ops (24h Clock + 1099 Ledger)".to_string(),
                    version: "1.0.0".to_string(),
                    description: "Double-entry ledger, 24h radial time-blocking, and BillBot 1099 invoicing.".to_string(),
                    blake3_cid: "f1e2d3c4b5a697887766554433221100".to_string(),
                    installed: true,
                },
                MarketplacePackItemContract {
                    pack_id: "pack-subterra-metro".to_string(),
                    name: "pack-subterra-metro (cNFT + NTAG424)".to_string(),
                    version: "1.0.0".to_string(),
                    description: "Solana cNFT event ticketing and NTAG424 NFC gate verification.".to_string(),
                    blake3_cid: "a1b2c3d4e5f60718293a4b5c6d7e8f90".to_string(),
                    installed: true,
                },
                MarketplacePackItemContract {
                    pack_id: "pack-axiom-policy".to_string(),
                    name: "pack-axiom-policy (VotingTopic Graph)".to_string(),
                    version: "1.0.0".to_string(),
                    description: "Open logic graphs and decentralized community roadmap voting.".to_string(),
                    blake3_cid: "99887766554433221100ffeeddccbbaa".to_string(),
                    installed: false,
                },
            ],
            extensions: vec![
                MarketplaceExtensionItemContract {
                    extension_id: "tool-ledger-finance".to_string(),
                    name: "tool-ledger-finance.wasm".to_string(),
                    version: "0.1.0".to_string(),
                    runtime_kind: "Wasmtime Sandbox".to_string(),
                    capability_summary: "Read: [Transaction, Receipt] · Emit: [Transaction]".to_string(),
                    installed: true,
                },
                MarketplaceExtensionItemContract {
                    extension_id: "tool-billbot".to_string(),
                    name: "tool-billbot.wasm".to_string(),
                    version: "0.1.0".to_string(),
                    runtime_kind: "Wasmtime Sandbox".to_string(),
                    capability_summary: "Read: [TimeBlock, Person] · Emit: [Invoice]".to_string(),
                    installed: true,
                },
                MarketplaceExtensionItemContract {
                    extension_id: "tool-time-engine".to_string(),
                    name: "tool-time-engine.wasm".to_string(),
                    version: "0.1.0".to_string(),
                    runtime_kind: "Wasmtime Sandbox".to_string(),
                    capability_summary: "Read: [Task, TimeBlock] · Emit: [TimeBlock]".to_string(),
                    installed: true,
                },
                MarketplaceExtensionItemContract {
                    extension_id: "conn-anytype-mcp".to_string(),
                    name: "conn-anytype-mcp / conn-banking-sync".to_string(),
                    version: "0.1.0".to_string(),
                    runtime_kind: "Local API & MCP Bridge".to_string(),
                    capability_summary: "127.0.0.1:31009/v1 · SimpleFIN / Teller / Plaid".to_string(),
                    installed: true,
                },
                MarketplaceExtensionItemContract {
                    extension_id: "hw-solana-nfc".to_string(),
                    name: "hw-solana-nfc / hw-media-automation".to_string(),
                    version: "0.1.0".to_string(),
                    runtime_kind: "Native IPC Daemon".to_string(),
                    capability_summary: "NTAG424 Ed25519 Tap + OBS / DaVinci Resolve IPC".to_string(),
                    installed: true,
                },
            ],
        };

        Self {
            channels_rail: Some(channels_rail),
            sidebar,
            top_bar,
            channel_preferences: None,
            home_dashboard: Some(home_dashboard),
            object_type_editor: None,
            property_registry: None,
            kanban: Some(kanban),
            radial_clock: None,
            ledger: None,
            shared_data: None,
            block_editor: None,
            extension_library: Some(extension_library),
        }
    }

    /// Deterministic state transition reducer applying a `UiIntent` directly to `UiViewportSnapshot`.
    pub fn apply_intent(&mut self, intent: &UiIntent) {
        match intent {
            UiIntent::ToggleExtensionLibrary => {
                if let Some(ext) = &mut self.extension_library {
                    ext.is_open = !ext.is_open;
                }
            }
            UiIntent::SwitchSpace { space_id } => {
                self.sidebar.active_space_id = space_id.clone();
                let mut selected_name = space_id.clone();
                for sp in &mut self.sidebar.spaces {
                    sp.is_active = &sp.space_id == space_id;
                    if sp.is_active {
                        selected_name = sp.display_name.clone();
                    }
                }
                if let Some(rail) = &mut self.channels_rail {
                    for item in &mut rail.pinned_spaces {
                        item.is_selected = &item.space_id == space_id;
                    }
                    for item in &mut rail.unpinned_spaces {
                        item.is_selected = &item.space_id == space_id;
                    }
                }
                if let Some(first_crumb) = self.top_bar.breadcrumbs.first_mut() {
                    first_crumb.object_id = space_id.clone();
                    first_crumb.label = selected_name;
                }
            }
            UiIntent::FilterChannels { query } => {
                if let Some(rail) = &mut self.channels_rail {
                    rail.filter_query = query.clone();
                }
            }
            UiIntent::OpenView { view_id } => {
                if view_id == "view-home" || view_id == "obj-home" {
                    self.top_bar.active_view_mode = ViewLayoutMode::Table;
                    if let Some(last_crumb) = self.top_bar.breadcrumbs.last_mut() {
                        last_crumb.object_id = "obj-home".to_string();
                        last_crumb.label = "Home (Bento)".to_string();
                        last_crumb.icon_token = "home".to_string();
                    }
                } else {
                    self.top_bar.active_view_mode = ViewLayoutMode::Kanban;
                    let view_title = self
                        .sidebar
                        .views
                        .iter()
                        .find(|v| &v.view_id == view_id)
                        .map(|v| format!("{} (M3 Kanban)", v.title))
                        .unwrap_or_else(|| "Tasks (M3 Kanban)".to_string());
                    if let Some(last_crumb) = self.top_bar.breadcrumbs.last_mut() {
                        last_crumb.object_id = view_id.clone();
                        last_crumb.label = view_title;
                        last_crumb.icon_token = "check_box".to_string();
                    }
                }
            }
            UiIntent::MoveKanbanCard {
                object_id,
                target_column_id,
            } => {
                if let Some(board) = &mut self.kanban {
                    let mut moved_card: Option<KanbanCardContract> = None;
                    for col in &mut board.columns {
                        if let Some(pos) = col.cards.iter().position(|c| &c.object_id == object_id)
                        {
                            moved_card = Some(col.cards.remove(pos));
                            break;
                        }
                    }
                    if let Some(card) = moved_card {
                        if let Some(target_col) = board
                            .columns
                            .iter_mut()
                            .find(|c| &c.column_id == target_column_id)
                        {
                            target_col.cards.push(card);
                        }
                    }
                }
            }
            _ => {}
        }
    }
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

    #[tokio::test]
    async fn test_win11_shell_seed_and_toggle_extension_library_intent_roundtrip() {
        let (mut ui_handle, mut backend_handle) = create_ui_bridge_channels(16);

        let mut snapshot = UiViewportSnapshot::seed_powerline_win11_shell();
        assert_eq!(snapshot.sidebar.active_space_id, "space-powerline");
        assert!(
            !snapshot
                .extension_library
                .as_ref()
                .expect("extension_library seeded")
                .is_open
        );

        // Spawn backend loop processing UiIntent over ui-bridge channels
        tokio::spawn(async move {
            let _ = backend_handle.snapshot_tx.send(snapshot.clone()).await;
            while let Some(intent) = backend_handle.intent_rx.recv().await {
                snapshot.apply_intent(&intent);
                let _ = backend_handle.snapshot_tx.send(snapshot.clone()).await;
            }
        });

        let initial = ui_handle.snapshot_rx.recv().await.unwrap();
        assert!(!initial.extension_library.unwrap().is_open);

        // Emit UiIntent::ToggleExtensionLibrary from the bottom-left ExtensionLibraryBtn
        ui_handle
            .intent_tx
            .send(UiIntent::ToggleExtensionLibrary)
            .await
            .unwrap();
        let after_toggle = ui_handle.snapshot_rx.recv().await.unwrap();
        assert!(after_toggle.extension_library.unwrap().is_open);

        // Emit UiIntent::SwitchSpace
        ui_handle
            .intent_tx
            .send(UiIntent::SwitchSpace {
                space_id: "space-axiom".to_string(),
            })
            .await
            .unwrap();
        let after_switch = ui_handle.snapshot_rx.recv().await.unwrap();
        assert_eq!(after_switch.sidebar.active_space_id, "space-axiom");
        assert_eq!(
            after_switch.top_bar.breadcrumbs[0].label,
            "Axiom: The Sovernity Party"
        );
    }
}
