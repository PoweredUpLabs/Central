pub mod contracts;

use contracts::{
    BlockEditorCanvasContract, ChannelPreferencesContract, ChannelsRailContract,
    DoubleEntryLedgerContract, HeaderPosition, HomeDashboardContract, KanbanBoardContract,
    LayoutType, ObjectId, ObjectType, ObjectTypeEditorContract, PropertiesViewMode,
    PropertyFormat, PropertyRegistryContract, PropertyValue, RadialClockPickerContract,
    SelectOptionPill, SharedDataDashboardContract, SidebarContract, SidebarViewMode, SpaceId,
    TopBarContract,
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
