pub mod contracts;

use contracts::{
    BlockEditorCanvasContract, DoubleEntryLedgerContract, KanbanBoardContract, ObjectId,
    PropertyValue, RadialClockPickerContract, SharedDataDashboardContract, SidebarContract,
    SpaceId, TopBarContract,
};
use serde::{Deserialize, Serialize};
use tokio::sync::mpsc;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "intent", rename_all = "snake_case")]
pub enum UiIntent {
    SwitchSpace {
        space_id: SpaceId,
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
    pub sidebar: SidebarContract,
    pub top_bar: TopBarContract,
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
