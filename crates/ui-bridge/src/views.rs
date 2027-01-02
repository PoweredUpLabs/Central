//! Sprint 43 — Views UI bridge intents (`CVS.QRY.*.DSK`).
//!
//! Each intent calls a sprint-39 vault API and republishes a paged view model
//! (`query_view` with page size 100).

use db_core::{
    CalendarDay, CalendarSpan, Condition, FilterTree, FilterValue, ObjectDoc, ObjectType,
    PropertyFormat, PropertyValue, QueryCapability, RelativeDate, Summary, TimelineScale,
    VaultError, VaultManager, ViewColumn, ViewContext, ViewDef, ViewLayout, ViewResult,
    ViewSortRule, DUE_DATE_KEY, TASK_STATUS_BACKLOG, TASK_STATUS_DESIGN, TASK_STATUS_DONE,
    TASK_STATUS_IN_PROGRESS, TASK_STATUS_TODO,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[path = "views_grid.rs"]
pub mod grid;

/// How `SetOnSelected` applies a value across the current selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BatchMode {
    Set,
    Add,
    Remove,
}

/// List row density (`CVS.QRY.250.*.DSK`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ListStyle {
    Compact,
    Regular,
}

impl ListStyle {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Compact => "compact",
            Self::Regular => "regular",
        }
    }

    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "regular" | "title_and_description" | "titleanddescription" => Self::Regular,
            _ => Self::Compact,
        }
    }
}

/// Gallery cover image fit (`CVS.QRY.240.*.DSK`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CoverFit {
    Fit,
    Fill,
}

impl CoverFit {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Fit => "fit",
            Self::Fill => "fill",
        }
    }

    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "fill" => Self::Fill,
            _ => Self::Fit,
        }
    }
}

/// Gallery card size (`CVS.QRY.240.*.DSK`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CardSize {
    S,
    M,
    L,
}

impl CardSize {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::S => "S",
            Self::M => "M",
            Self::L => "L",
        }
    }

    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_ascii_uppercase().as_str() {
            "S" | "SMALL" => Self::S,
            "L" | "LARGE" => Self::L,
            _ => Self::M,
        }
    }

    pub fn to_core(self) -> db_core::CardSize {
        match self {
            Self::S => db_core::CardSize::S,
            Self::M => db_core::CardSize::M,
            Self::L => db_core::CardSize::L,
        }
    }

    pub fn from_core(size: db_core::CardSize) -> Self {
        match size {
            db_core::CardSize::S => Self::S,
            db_core::CardSize::M => Self::M,
            db_core::CardSize::L => Self::L,
        }
    }
}

const VIEW_OPTS_PREFIX: &str = "__view_ui_opts__";
const LABEL_COLORS: &[&str] = &[
    "red", "orange", "amber", "yellow", "lime", "green", "teal", "cyan", "blue", "violet",
];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
struct ViewUiOpts {
    #[serde(default)]
    list_style: String,
    #[serde(default)]
    cover_fit: String,
    #[serde(default = "default_true")]
    show_icon: bool,
    #[serde(default)]
    group_colors: BTreeMap<String, String>,
    #[serde(default)]
    kanban_cover: Option<String>,
    #[serde(default = "default_true")]
    graph_show_labels: bool,
    #[serde(default)]
    graph_type_filter: Vec<String>,
    /// Grid columns that are not left aligned, by property key.
    #[serde(default)]
    column_align: BTreeMap<String, String>,
}

fn default_true() -> bool {
    true
}

fn view_opts_key(view_id: &str) -> String {
    format!("{VIEW_OPTS_PREFIX}{view_id}")
}

/// Typed views intents wrapped by [`crate::UiIntent::Views`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "views_intent", rename_all = "snake_case")]
pub enum ViewsIntent {
    AddView {
        owner_id: String,
        layout: ViewLayout,
        copy_from: Option<String>,
    },
    RenameView {
        owner_id: String,
        view_id: String,
        name: String,
    },
    DuplicateView {
        owner_id: String,
        view_id: String,
    },
    DeleteView {
        owner_id: String,
        view_id: String,
    },
    ReorderViews {
        owner_id: String,
        ordered: Vec<String>,
    },
    SetFilter {
        owner_id: String,
        view_id: String,
        filter: FilterTree,
    },
    SetSorts {
        owner_id: String,
        view_id: String,
        sorts: Vec<ViewSortRule>,
    },
    SetColumns {
        owner_id: String,
        view_id: String,
        columns: Vec<ViewColumn>,
    },
    SetSummary {
        owner_id: String,
        view_id: String,
        property_key: String,
        summary: Summary,
    },
    /// `left`, `center` or `right` for one grid column.
    SetColumnAlign {
        owner_id: String,
        view_id: String,
        property_key: String,
        align: String,
    },
    SetManualOrder {
        owner_id: String,
        view_id: String,
        ordered: Vec<String>,
    },
    SearchInView {
        text: String,
    },
    SelectRows {
        ids: Vec<String>,
    },
    SetOnSelected {
        property_key: String,
        value: PropertyValue,
        mode: BatchMode,
    },
    CreateRow {
        owner_id: String,
        view_id: String,
    },
    OpenBeside {
        object_id: String,
    },
    /// Activate a view and refresh the published model.
    OpenView {
        owner_id: String,
        view_id: String,
    },
    /// Change layout on the active view (grid/list/gallery/kanban/calendar/graph).
    SetLayout {
        owner_id: String,
        view_id: String,
        layout: ViewLayout,
    },
    /// Clear every filter rule on the active view.
    ClearFilters {
        owner_id: String,
        view_id: String,
    },
    /// Request the next page of rows (offset += page size).
    LoadMore,
    /// Compact vs regular list rows.
    SetListStyle {
        owner_id: String,
        view_id: String,
        style: ListStyle,
    },
    /// Gallery cover, size, fit, and type-icon visibility.
    SetGalleryOpts {
        owner_id: String,
        view_id: String,
        cover: Option<String>,
        size: CardSize,
        fit: CoverFit,
        show_icon: bool,
    },
    /// Kanban group-by, hidden groups, colours, and cover property.
    SetKanbanOpts {
        owner_id: String,
        view_id: String,
        group_by: String,
        hide_groups: Vec<String>,
        group_colors: BTreeMap<String, String>,
        cover: Option<String>,
    },
    /// Move a card into a group at an index (writes the group property + manual order).
    MoveKanbanCard {
        object_id: String,
        group_value: PropertyValue,
        index: usize,
    },
    /// Calendar date property binding.
    SetCalendarProperty {
        owner_id: String,
        view_id: String,
        date_property: String,
    },
    /// Drag a calendar card onto another day.
    DragCalendarCard {
        object_id: String,
        new_day: CalendarDay,
    },
    /// Create an object dated to a calendar day.
    CreateOnDay {
        owner_id: String,
        view_id: String,
        day: CalendarDay,
    },
    /// Open a calendar day's object list (`date_object`).
    OpenCalendarDay {
        owner_id: String,
        view_id: String,
        day: CalendarDay,
    },
    /// Show a month or a week, saved on the view.
    SetCalendarSpan {
        /// Owner object id.
        owner_id: String,
        /// View id.
        view_id: String,
        /// Month or week.
        span: CalendarSpan,
    },
    /// Move the calendar by whole months or weeks; 0 returns to today.
    ShowCalendarMonth {
        delta: i32,
    },
    /// Move the Schedule by whole days; 0 returns to today.
    StepSchedule {
        /// Days to move.
        delta: i32,
    },
    /// Redraw the Schedule's now line.
    TickSchedule,
    /// Choose the properties a date layout reads its start and end from.
    SetDateBinding {
        /// Owner object id.
        owner_id: String,
        /// View id.
        view_id: String,
        /// New start property; `None` keeps it.
        start: Option<String>,
        /// New end property, empty for none; `None` keeps it.
        end: Option<String>,
    },
    /// Change how much the Timeline shows.
    SetTimelineScale {
        /// Owner object id.
        owner_id: String,
        /// View id.
        view_id: String,
        /// Day, week, month or quarter.
        scale: TimelineScale,
    },
    /// Move the Timeline by half a screen; 0 returns to today.
    StepTimeline {
        /// -1, 0 or 1.
        delta: i32,
    },
    /// Group the Timeline's rows into lanes by a property; empty for none.
    SetTimelineGroup {
        /// Owner object id.
        owner_id: String,
        /// View id.
        view_id: String,
        /// Property key.
        group_by: String,
    },
    /// Move a Timeline bar's dates by whole days.
    MoveSpan {
        /// Object id.
        object_id: String,
        /// Days to move the start.
        start_days: i32,
        /// Days to move the end.
        end_days: i32,
    },
    /// Give an undated Timeline row dates, starting `day_offset` days into the range.
    DateSpan {
        /// Object id.
        object_id: String,
        /// Days after the Timeline's first day.
        day_offset: i32,
    },
    /// Create an object over a span of the Schedule's day, in minutes after midnight.
    CreateBlock {
        /// Start minute.
        start_minute: i32,
        /// End minute.
        end_minute: i32,
    },
    /// Give an all-day or unscheduled object a start on the Schedule's day.
    DropOnHours {
        /// Object id.
        object_id: String,
        /// Start minute.
        minute: i32,
    },
    /// Move or resize a Schedule block by minutes.
    MoveBlock {
        /// Object id.
        object_id: String,
        /// Minutes to move the start.
        start_minutes: i32,
        /// Minutes to move the end.
        end_minutes: i32,
    },
    /// Close the calendar's day list.
    CloseCalendarDay,
    /// Graph labels, type filter, and search dimming.
    SetGraphOpts {
        owner_id: String,
        view_id: String,
        show_labels: bool,
        type_filter: Vec<String>,
        search: String,
    },
    /// Drop an object onto the view so filter properties are written.
    DropOntoView {
        object_id: String,
        owner_id: String,
        view_id: String,
    },
    /// Graph "Link to…" action (no editor block; sprint 48 owns the picker UI).
    LinkGraphNodes {
        source_id: String,
        target_id: String,
    },
    /// Query source (`ENG.VLT.320.262.COR`): Note, Task, or both.
    SetQuerySource {
        owner_id: String,
        type_keys: Vec<String>,
    },
    /// CVS.QRY.270.201 — the settings panel's Forces sliders, each 0–100.
    SetGraphForces {
        link_distance: i32,
        repel: i32,
        centre_pull: i32,
    },
}

pub const VIEWS_PAGE_SIZE: usize = 100;

/// One object on a Schedule day.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ScheduleItem {
    /// Object id.
    pub id: String,
    /// Object title.
    pub title: String,
    /// Done objects show struck through.
    pub done: bool,
    /// Minutes after local midnight.
    pub start: i32,
    /// Minutes after local midnight.
    pub end: i32,
    /// Side-by-side place among overlapping blocks, from 0.
    pub column: i32,
    /// Columns its group of overlapping blocks needs.
    pub columns: i32,
}

/// One bar or undated object on the Timeline.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct TimelineRow {
    /// Object id.
    pub id: String,
    /// Object title.
    pub title: String,
    /// Done objects show struck through.
    pub done: bool,
    /// First day, `YYYY-MM-DD`; empty when undated.
    pub start: String,
    /// Last day, inclusive.
    pub end: String,
    /// The lane's name when the Timeline is grouped; empty otherwise.
    #[serde(default)]
    pub lane: String,
}

/// Live session published to Slint for the query views surface.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ViewsSession {
    pub owner_id: String,
    pub active_view_id: String,
    pub space_id: String,
    pub search_text: String,
    pub selected_ids: Vec<String>,
    pub offset: usize,
    pub total: usize,
    pub layout: String,
    pub views_json: String,
    pub filter_json: String,
    pub filter_chips: String,
    pub sorts_json: String,
    pub columns_json: String,
    pub summaries_json: String,
    /// The Grid layout's columns, cells and switchable properties ([`grid::GridTable`]).
    #[serde(default)]
    pub grid_json: String,
    pub row_ids_csv: String,
    pub row_titles_csv: String,
    pub empty: bool,
    pub last_error: String,
    pub beside_object_id: String,
    // Sprint 47 — non-grid layout session fields
    pub list_style: String,
    pub gallery_cover: String,
    pub gallery_size: String,
    pub gallery_fit: String,
    pub gallery_show_icon: bool,
    pub kanban_group_by: String,
    pub kanban_hidden_csv: String,
    pub kanban_colors_json: String,
    pub kanban_cover: String,
    pub calendar_date_property: String,
    pub calendar_month: String,
    /// `month` or `week`, from the active view.
    #[serde(default)]
    pub calendar_span: String,
    /// The day whose week is on screen, `YYYY-MM-DD`; empty is today.
    #[serde(default)]
    pub calendar_anchor: String,
    /// Why the last drag on the Schedule was refused.
    pub schedule_notice: String,
    /// The Schedule's day, `YYYY-MM-DD`; empty is today.
    #[serde(default)]
    pub schedule_day: String,
    /// Timed objects on that day.
    #[serde(default)]
    pub schedule_blocks: Vec<ScheduleItem>,
    /// Objects dated that day with no time.
    #[serde(default)]
    pub schedule_all_day: Vec<ScheduleItem>,
    /// Objects with no start.
    #[serde(default)]
    pub schedule_unscheduled: Vec<ScheduleItem>,
    /// Minutes after midnight now, when the Schedule shows today.
    #[serde(default)]
    pub schedule_now_minute: Option<i32>,
    /// The view's end property, empty for none.
    #[serde(default)]
    pub end_property: String,
    /// The property the Timeline's lanes come from, empty for none.
    #[serde(default)]
    pub timeline_group: String,
    /// Properties the Timeline can group by, as key and name.
    #[serde(default)]
    pub group_properties: Vec<(String, String)>,
    /// Date properties a layout can bind, as key and name.
    #[serde(default)]
    pub date_properties: Vec<(String, String)>,
    /// `day`, `week`, `month` or `quarter`.
    #[serde(default)]
    pub timeline_scale: String,
    /// First day on the Timeline, `YYYY-MM-DD`; empty places today near the left.
    #[serde(default)]
    pub timeline_from: String,
    /// Days the Timeline shows.
    #[serde(default)]
    pub timeline_days: i64,
    /// Dated rows in the range.
    #[serde(default)]
    pub timeline_rows: Vec<TimelineRow>,
    /// Rows with no start.
    #[serde(default)]
    pub timeline_undated: Vec<TimelineRow>,
    /// The date layout on screen has more rows than it reads.
    #[serde(default)]
    pub window_truncated: bool,
    /// `HH:MM` local by object id, for rows whose date carries a time.
    #[serde(default)]
    pub calendar_times: BTreeMap<String, String>,
    pub calendar_open_day: String,
    pub calendar_day_ids_csv: String,
    pub calendar_day_titles_csv: String,
    pub graph_show_labels: bool,
    pub graph_type_filter_csv: String,
    pub graph_search: String,
    pub groups_json: String,
    pub cards_json: String,
    pub graph_nodes_json: String,
    pub graph_edges_json: String,
    /// The types on the graph, for its legend and type filter: `[{key, label}]`.
    #[serde(default)]
    pub graph_types_json: String,
    /// Set once the Forces sliders move; until then the layout uses its defaults.
    #[serde(default)]
    pub graph_forces_custom: bool,
    #[serde(default)]
    pub graph_link_distance: i32,
    #[serde(default)]
    pub graph_repel: i32,
    #[serde(default)]
    pub graph_centre_pull: i32,
    /// CVS.BLK.140.006 — ids of the shown objects whose Done checkbox is ticked,
    /// so every row, card and board column strikes their titles through.
    #[serde(default)]
    pub done_ids_csv: String,
    /// Canonical type keys the Query watches (`ENG.VLT.320.262.COR`).
    #[serde(default)]
    pub source_types_csv: String,
    /// True when a Query has no source types yet (Anytype source picker).
    #[serde(default)]
    pub needs_source: bool,
    /// `type` (`CVS.SCM.010.003`, Type page) or `property` (`SHL.RAL.230.002`, Property
    /// options) when the views belong to one; empty for a query or a collection.
    #[serde(default)]
    pub page_kind: String,
    /// The type's plural name, or the property's name.
    #[serde(default)]
    pub page_title: String,
    /// "24 objects · 6 properties".
    #[serde(default)]
    pub page_subtitle: String,
    /// The type's icon, or the property's format, for the header tile.
    #[serde(default)]
    pub page_icon: String,
    /// The page can make a new object: a property no type uses has nothing to make.
    #[serde(default)]
    pub page_can_create: bool,
}

impl ViewsSession {
    pub fn layout_label(layout: ViewLayout) -> &'static str {
        match layout {
            ViewLayout::Grid => "grid",
            ViewLayout::List => "list",
            ViewLayout::Gallery => "gallery",
            ViewLayout::Kanban => "kanban",
            ViewLayout::Calendar => "calendar",
            ViewLayout::Graph => "graph",
            ViewLayout::Schedule => "schedule",
            ViewLayout::Timeline => "timeline",
        }
    }

    pub fn parse_layout(label: &str) -> ViewLayout {
        match label.trim().to_ascii_lowercase().as_str() {
            "list" => ViewLayout::List,
            "gallery" => ViewLayout::Gallery,
            "kanban" => ViewLayout::Kanban,
            "calendar" => ViewLayout::Calendar,
            "graph" => ViewLayout::Graph,
            _ => ViewLayout::Grid,
        }
    }
}

/// Apply a views intent against the vault and refresh [`ViewsSession`].
pub fn apply_views_intent(
    vault: &mut VaultManager,
    session: &mut ViewsSession,
    intent: &ViewsIntent,
) -> Result<(), VaultError> {
    match intent {
        ViewsIntent::AddView {
            owner_id,
            layout,
            copy_from,
        } => {
            let id = format!("view-{}", uuid_like());
            let mut view = if let Some(src) = copy_from {
                vault
                    .views_of(owner_id)?
                    .into_iter()
                    .find(|v| &v.id == src)
                    .unwrap_or_else(|| ViewDef::new(&id, "Untitled", *layout))
            } else {
                ViewDef::new(&id, "Untitled", *layout)
            };
            if copy_from.is_some() {
                view.id = id.clone();
                view.name = format!("{} copy", view.name);
            } else {
                view.id = id.clone();
                view.name = "Untitled".into();
                view.layout = *layout;
            }
            vault.save_view(owner_id, &view)?;
            session.owner_id = owner_id.clone();
            session.active_view_id = view.id;
            refresh_session(vault, session)?;
        }
        ViewsIntent::RenameView {
            owner_id,
            view_id,
            name,
        } => {
            let mut views = vault.views_of(owner_id)?;
            let Some(view) = views.iter_mut().find(|v| &v.id == view_id) else {
                return Err(VaultError::ObjectNotFound(view_id.clone()));
            };
            view.name = name.clone();
            let saved = view.clone();
            vault.save_view(owner_id, &saved)?;
            session.owner_id = owner_id.clone();
            session.active_view_id = view_id.clone();
            refresh_session(vault, session)?;
        }
        ViewsIntent::DuplicateView { owner_id, view_id } => {
            apply_views_intent(
                vault,
                session,
                &ViewsIntent::AddView {
                    owner_id: owner_id.clone(),
                    layout: ViewLayout::Grid,
                    copy_from: Some(view_id.clone()),
                },
            )?;
        }
        ViewsIntent::DeleteView { owner_id, view_id } => match vault.delete_view(owner_id, view_id)
        {
            Ok(()) => {
                session.owner_id = owner_id.clone();
                if session.active_view_id == *view_id {
                    session.active_view_id = vault
                        .views_of(owner_id)?
                        .into_iter()
                        .next()
                        .map(|v| v.id)
                        .unwrap_or_default();
                }
                refresh_session(vault, session)?;
            }
            Err(err) => {
                session.last_error = err.to_string();
                refresh_session(vault, session)?;
            }
        },
        ViewsIntent::ReorderViews { owner_id, ordered } => {
            vault.reorder_views(owner_id, ordered)?;
            session.owner_id = owner_id.clone();
            refresh_session(vault, session)?;
        }
        ViewsIntent::SetFilter {
            owner_id,
            view_id,
            filter,
        } => {
            mutate_view(vault, owner_id, view_id, |view| {
                view.filter = filter.clone();
            })?;
            session.owner_id = owner_id.clone();
            session.active_view_id = view_id.clone();
            refresh_session(vault, session)?;
        }
        ViewsIntent::ClearFilters { owner_id, view_id } => {
            mutate_view(vault, owner_id, view_id, |view| {
                view.filter = FilterTree::default();
            })?;
            session.owner_id = owner_id.clone();
            session.active_view_id = view_id.clone();
            refresh_session(vault, session)?;
        }
        ViewsIntent::SetSorts {
            owner_id,
            view_id,
            sorts,
        } => {
            mutate_view(vault, owner_id, view_id, |view| {
                view.sorts = sorts.clone();
                if !sorts.is_empty() {
                    view.manual_order.clear();
                }
            })?;
            session.owner_id = owner_id.clone();
            session.active_view_id = view_id.clone();
            refresh_session(vault, session)?;
        }
        ViewsIntent::SetColumns {
            owner_id,
            view_id,
            columns,
        } => {
            mutate_view(vault, owner_id, view_id, |view| {
                view.columns = columns.clone();
            })?;
            session.owner_id = owner_id.clone();
            session.active_view_id = view_id.clone();
            refresh_session(vault, session)?;
        }
        ViewsIntent::SetSummary {
            owner_id,
            view_id,
            property_key,
            summary,
        } => {
            // A view with no columns of its own shows its types' ones; keep them all.
            let shown: Vec<ViewColumn> =
                serde_json::from_str(&session.columns_json).unwrap_or_default();
            mutate_view(vault, owner_id, view_id, |view| {
                if view.columns.is_empty() {
                    view.columns = shown.clone();
                }
                if let Some(col) = view
                    .columns
                    .iter_mut()
                    .find(|c| &c.property_key == property_key)
                {
                    col.summary = *summary;
                } else {
                    view.columns.push(ViewColumn {
                        property_key: property_key.clone(),
                        visible: true,
                        width: 120,
                        summary: *summary,
                    });
                }
            })?;
            session.owner_id = owner_id.clone();
            session.active_view_id = view_id.clone();
            refresh_session(vault, session)?;
        }
        ViewsIntent::SetColumnAlign {
            owner_id,
            view_id,
            property_key,
            align,
        } => {
            let mut opts = load_view_opts(vault, owner_id, view_id)?;
            if align == "center" || align == "right" {
                opts.column_align
                    .insert(property_key.clone(), align.clone());
            } else {
                opts.column_align.remove(property_key);
            }
            save_view_opts(vault, owner_id, view_id, &opts)?;
            session.owner_id = owner_id.clone();
            session.active_view_id = view_id.clone();
            refresh_session(vault, session)?;
        }
        ViewsIntent::SetManualOrder {
            owner_id,
            view_id,
            ordered,
        } => {
            mutate_view(vault, owner_id, view_id, |view| {
                view.sorts.clear();
                view.manual_order = ordered.clone();
            })?;
            session.owner_id = owner_id.clone();
            session.active_view_id = view_id.clone();
            refresh_session(vault, session)?;
        }
        ViewsIntent::SearchInView { text } => {
            session.search_text = text.clone();
            session.offset = 0;
            refresh_session(vault, session)?;
        }
        ViewsIntent::SelectRows { ids } => {
            session.selected_ids = ids.clone();
        }
        ViewsIntent::SetOnSelected {
            property_key,
            value,
            mode,
        } => {
            let ids = session.selected_ids.clone();
            if ids.is_empty() {
                return Ok(());
            }
            match mode {
                BatchMode::Set => {
                    vault.set_property_on_selected(&ids, property_key, value.clone())?;
                }
                BatchMode::Add => {
                    let text = property_value_as_edit_text(value);
                    vault.batch_edit_one_value(
                        &ids,
                        property_key,
                        &text,
                        db_core::sprint28::MultiValueEdit::Add,
                    )?;
                }
                BatchMode::Remove => {
                    let text = property_value_as_edit_text(value);
                    vault.batch_edit_one_value(
                        &ids,
                        property_key,
                        &text,
                        db_core::sprint28::MultiValueEdit::Remove,
                    )?;
                }
            }
            refresh_session(vault, session)?;
        }
        ViewsIntent::CreateRow { owner_id, view_id } => {
            session.owner_id = owner_id.clone();
            session.active_view_id = view_id.clone();
            create_row(vault, session)?;
            refresh_session(vault, session)?;
        }
        ViewsIntent::CreateBlock {
            start_minute,
            end_minute,
        } => {
            create_block(vault, session, *start_minute, *end_minute)?;
            refresh_session(vault, session)?;
        }
        ViewsIntent::DropOnHours { object_id, minute } => {
            drop_on_hours(vault, session, object_id, *minute)?;
            refresh_session(vault, session)?;
        }
        ViewsIntent::MoveBlock {
            object_id,
            start_minutes,
            end_minutes,
        } => {
            move_block(vault, session, object_id, *start_minutes, *end_minutes)?;
            refresh_session(vault, session)?;
        }
        ViewsIntent::OpenBeside { object_id } => {
            session.beside_object_id = object_id.clone();
        }
        ViewsIntent::OpenView { owner_id, view_id } => {
            session.owner_id = owner_id.clone();
            session.active_view_id = view_id.clone();
            session.offset = 0;
            session.selected_ids.clear();
            refresh_session(vault, session)?;
        }
        ViewsIntent::SetLayout {
            owner_id,
            view_id,
            layout,
        } => {
            mutate_view(vault, owner_id, view_id, |view| {
                view.layout = *layout;
                if matches!(layout, ViewLayout::Kanban) && view.group_by.is_none() {
                    view.group_by = Some("status".into());
                }
                if matches!(
                    layout,
                    ViewLayout::Calendar | ViewLayout::Schedule | ViewLayout::Timeline
                ) && view.date_property.is_none()
                {
                    view.date_property = Some(DUE_DATE_KEY.into());
                }
            })?;
            session.owner_id = owner_id.clone();
            session.active_view_id = view_id.clone();
            refresh_session(vault, session)?;
        }
        ViewsIntent::LoadMore => {
            session.offset = session.offset.saturating_add(VIEWS_PAGE_SIZE);
            refresh_session(vault, session)?;
        }
        ViewsIntent::SetListStyle {
            owner_id,
            view_id,
            style,
        } => {
            let mut opts = load_view_opts(vault, owner_id, view_id)?;
            opts.list_style = style.as_str().to_string();
            save_view_opts(vault, owner_id, view_id, &opts)?;
            session.owner_id = owner_id.clone();
            session.active_view_id = view_id.clone();
            refresh_session(vault, session)?;
        }
        ViewsIntent::SetGalleryOpts {
            owner_id,
            view_id,
            cover,
            size,
            fit,
            show_icon,
        } => {
            mutate_view(vault, owner_id, view_id, |view| {
                view.layout = ViewLayout::Gallery;
                view.cover_property = cover.clone();
                view.card_size = size.to_core();
            })?;
            let mut opts = load_view_opts(vault, owner_id, view_id)?;
            opts.cover_fit = fit.as_str().to_string();
            opts.show_icon = *show_icon;
            save_view_opts(vault, owner_id, view_id, &opts)?;
            session.owner_id = owner_id.clone();
            session.active_view_id = view_id.clone();
            refresh_session(vault, session)?;
        }
        ViewsIntent::SetKanbanOpts {
            owner_id,
            view_id,
            group_by,
            hide_groups,
            group_colors,
            cover,
        } => {
            mutate_view(vault, owner_id, view_id, |view| {
                view.layout = ViewLayout::Kanban;
                view.group_by = Some(group_by.clone());
                view.hidden_groups = hide_groups.clone();
                if cover.is_some() {
                    view.cover_property = cover.clone();
                }
            })?;
            let mut opts = load_view_opts(vault, owner_id, view_id)?;
            opts.group_colors = group_colors.clone();
            opts.kanban_cover = cover.clone();
            save_view_opts(vault, owner_id, view_id, &opts)?;
            session.owner_id = owner_id.clone();
            session.active_view_id = view_id.clone();
            refresh_session(vault, session)?;
        }
        ViewsIntent::MoveKanbanCard {
            object_id,
            group_value,
            index,
        } => {
            let owner_id = session.owner_id.clone();
            let view_id = session.active_view_id.clone();
            let views = vault.views_of(&owner_id)?;
            let view = views
                .iter()
                .find(|v| v.id == view_id)
                .cloned()
                .ok_or_else(|| VaultError::ObjectNotFound(view_id.clone()))?;
            let group_key = view.group_by.as_deref().unwrap_or("status");
            vault.set_typed_property(object_id, group_key, group_value.clone(), true)?;
            let group_label = property_value_as_edit_text(group_value);
            let ctx = ViewContext::now(chrono::Utc::now().timestamp_millis());
            let result = vault.query_view(
                &owner_id,
                &view_id,
                &ctx,
                0,
                VIEWS_PAGE_SIZE.saturating_mul(10),
                Some(&QueryCapability::owner()),
            )?;
            let mut ordered: Vec<String> = result
                .groups
                .iter()
                .find(|g| g.key == group_label)
                .map(|g| g.rows.iter().map(|r| r.id.clone()).collect())
                .unwrap_or_default();
            ordered.retain(|id| id != object_id);
            let insert_at = (*index).min(ordered.len());
            ordered.insert(insert_at, object_id.clone());
            // Preserve other groups' order, then rewrite the moved group's slice.
            let mut manual = view.manual_order.clone();
            manual.retain(|id| !ordered.contains(id) || id == object_id);
            // Rebuild: all ids not in this group keep position; group ids follow `ordered`.
            let mut next = Vec::new();
            let mut inserted = false;
            for id in &view.manual_order {
                if ordered.contains(id) {
                    if !inserted {
                        next.extend(ordered.iter().cloned());
                        inserted = true;
                    }
                } else {
                    next.push(id.clone());
                }
            }
            if !inserted {
                next.extend(ordered);
            }
            mutate_view(vault, &owner_id, &view_id, |v| {
                v.sorts.clear();
                v.manual_order = next;
            })?;
            refresh_session(vault, session)?;
        }
        ViewsIntent::SetCalendarProperty {
            owner_id,
            view_id,
            date_property,
        } => {
            mutate_view(vault, owner_id, view_id, |view| {
                view.layout = ViewLayout::Calendar;
                view.date_property = Some(date_property.clone());
            })?;
            session.owner_id = owner_id.clone();
            session.active_view_id = view_id.clone();
            refresh_session(vault, session)?;
        }
        ViewsIntent::DragCalendarCard { object_id, new_day } => {
            let owner_id = session.owner_id.clone();
            let view_id = session.active_view_id.clone();
            let views = vault.views_of(&owner_id)?;
            let view = views
                .iter()
                .find(|v| v.id == view_id)
                .cloned()
                .ok_or_else(|| VaultError::ObjectNotFound(view_id.clone()))?;
            let prop_key = view.date_property.as_deref().unwrap_or(DUE_DATE_KEY);
            let mut ms = day_to_millis(new_day.as_str()).unwrap_or(0);
            // A value with a time keeps its local time of day on the new day.
            if let Some(doc) = vault.get_object(object_id)? {
                let timed = timed_keys(vault, &owner_id)?;
                if let Some(at) = moved_time(&doc, prop_key, new_day.as_str(), &timed) {
                    ms = at;
                }
            }
            vault.set_typed_property(object_id, prop_key, PropertyValue::DateTime(ms), true)?;
            refresh_session(vault, session)?;
        }
        ViewsIntent::CreateOnDay {
            owner_id,
            view_id,
            day,
        } => {
            session.owner_id = owner_id.clone();
            session.active_view_id = view_id.clone();
            let views = vault.views_of(owner_id)?;
            let view = views
                .iter()
                .find(|v| &v.id == view_id)
                .cloned()
                .ok_or_else(|| VaultError::ObjectNotFound(view_id.clone()))?;
            let space_id = vault
                .get_object(owner_id)?
                .map(|d| d.space_id)
                .unwrap_or_else(|| "space-personal-vault".into());
            let type_key = view.default_type_id.as_deref().unwrap_or("task");
            let object_type = ObjectType::from_canonical_name(type_key)
                .unwrap_or_else(|| ObjectType::Custom(type_key.to_string()));
            let created = vault.create_object(&space_id, object_type, "Untitled", None)?;
            apply_filter_defaults(vault, &created.id, &view.filter)?;
            let prop_key = view.date_property.as_deref().unwrap_or(DUE_DATE_KEY);
            let ms = day_to_millis(day.as_str()).unwrap_or(0);
            vault.set_typed_property(&created.id, prop_key, PropertyValue::DateTime(ms), true)?;
            session.calendar_open_day = day.as_str().to_string();
            refresh_session(vault, session)?;
            publish_day_list(vault, session, day)?;
        }
        ViewsIntent::OpenCalendarDay {
            owner_id,
            view_id,
            day,
        } => {
            session.owner_id = owner_id.clone();
            session.active_view_id = view_id.clone();
            session.calendar_open_day = day.as_str().to_string();
            refresh_session(vault, session)?;
            publish_day_list(vault, session, day)?;
        }
        ViewsIntent::SetCalendarSpan {
            owner_id,
            view_id,
            span,
        } => {
            mutate_view(vault, owner_id, view_id, |view| view.calendar_span = *span)?;
            session.owner_id = owner_id.clone();
            session.active_view_id = view_id.clone();
            if *span == CalendarSpan::Week {
                // Keep the month on screen: today's week when that is it, else its first week.
                let today = today_local().format("%Y-%m-%d").to_string();
                session.calendar_anchor = if session.calendar_month.is_empty()
                    || today.starts_with(&session.calendar_month)
                {
                    today
                } else {
                    format!("{}-01", session.calendar_month)
                };
            }
            session.calendar_open_day.clear();
            refresh_session(vault, session)?;
        }
        ViewsIntent::ShowCalendarMonth { delta } => {
            if session.calendar_span == "week" {
                session.calendar_anchor = shift_week(&session.calendar_anchor, *delta);
                session.calendar_month = session.calendar_anchor[..7].to_string();
            } else {
                session.calendar_month = shift_month(&session.calendar_month, *delta);
            }
            session.calendar_open_day.clear();
            refresh_session(vault, session)?;
        }
        ViewsIntent::StepSchedule { delta } => {
            session.schedule_notice.clear();
            session.schedule_day = shift_day(&session.schedule_day, *delta);
            refresh_session(vault, session)?;
        }
        ViewsIntent::TickSchedule => refresh_session(vault, session)?,
        ViewsIntent::SetDateBinding {
            owner_id,
            view_id,
            start,
            end,
        } => {
            mutate_view(vault, owner_id, view_id, |view| {
                if let Some(start) = start {
                    view.date_property = Some(start.clone());
                }
                if let Some(end) = end {
                    view.end_property = (!end.is_empty()).then(|| end.clone());
                }
            })?;
            session.owner_id = owner_id.clone();
            session.active_view_id = view_id.clone();
            refresh_session(vault, session)?;
        }
        ViewsIntent::SetTimelineScale {
            owner_id,
            view_id,
            scale,
        } => {
            mutate_view(vault, owner_id, view_id, |view| {
                view.timeline_scale = *scale
            })?;
            session.owner_id = owner_id.clone();
            session.active_view_id = view_id.clone();
            // Start the new scale around today.
            session.timeline_from.clear();
            refresh_session(vault, session)?;
        }
        ViewsIntent::StepTimeline { delta } => {
            let step = i64::from(*delta) * (session.timeline_days / 2);
            session.timeline_from =
                match chrono::NaiveDate::parse_from_str(&session.timeline_from, "%Y-%m-%d") {
                    Ok(from) if *delta != 0 => from
                        .checked_add_signed(chrono::TimeDelta::days(step))
                        .unwrap_or(from)
                        .format("%Y-%m-%d")
                        .to_string(),
                    _ => String::new(),
                };
            refresh_session(vault, session)?;
        }
        ViewsIntent::SetTimelineGroup {
            owner_id,
            view_id,
            group_by,
        } => {
            mutate_view(vault, owner_id, view_id, |view| {
                view.group_by = (!group_by.is_empty()).then(|| group_by.clone());
            })?;
            session.owner_id = owner_id.clone();
            session.active_view_id = view_id.clone();
            refresh_session(vault, session)?;
        }
        ViewsIntent::MoveSpan {
            object_id,
            start_days,
            end_days,
        } => {
            move_span(vault, session, object_id, *start_days, *end_days)?;
            refresh_session(vault, session)?;
        }
        ViewsIntent::DateSpan {
            object_id,
            day_offset,
        } => {
            date_span(vault, session, object_id, *day_offset)?;
            refresh_session(vault, session)?;
        }
        ViewsIntent::CloseCalendarDay => {
            session.calendar_open_day.clear();
            refresh_session(vault, session)?;
        }
        ViewsIntent::SetGraphOpts {
            owner_id,
            view_id,
            show_labels,
            type_filter,
            search,
        } => {
            let mut opts = load_view_opts(vault, owner_id, view_id)?;
            opts.graph_show_labels = *show_labels;
            opts.graph_type_filter = type_filter.clone();
            save_view_opts(vault, owner_id, view_id, &opts)?;
            session.graph_search = search.clone();
            session.graph_type_filter_csv = type_filter.join(",");
            // Graph search dims nodes; it must not filter the underlying query rows away.
            session.owner_id = owner_id.clone();
            session.active_view_id = view_id.clone();
            refresh_session(vault, session)?;
        }
        ViewsIntent::SetGraphForces {
            link_distance,
            repel,
            centre_pull,
        } => {
            session.graph_forces_custom = true;
            session.graph_link_distance = (*link_distance).clamp(0, 100);
            session.graph_repel = (*repel).clamp(0, 100);
            session.graph_centre_pull = (*centre_pull).clamp(0, 100);
            refresh_session(vault, session)?;
        }
        ViewsIntent::DropOntoView {
            object_id,
            owner_id,
            view_id,
        } => {
            let views = vault.views_of(owner_id)?;
            let view = views
                .iter()
                .find(|v| &v.id == view_id)
                .cloned()
                .ok_or_else(|| VaultError::ObjectNotFound(view_id.clone()))?;
            apply_filter_defaults(vault, object_id, &view.filter)?;
            session.owner_id = owner_id.clone();
            session.active_view_id = view_id.clone();
            refresh_session(vault, session)?;
        }
        ViewsIntent::LinkGraphNodes {
            source_id,
            target_id,
        } => {
            // Object-property link only (no editor block). Sprint 48 owns the picker UI.
            let _ = vault.link_without_block(
                source_id,
                target_id,
                db_core::sprint28::LinkOrigin::Graph,
                Some(&QueryCapability::owner()),
            )?;
            refresh_session(vault, session)?;
        }
        ViewsIntent::SetQuerySource {
            owner_id,
            type_keys,
        } => {
            let types: Vec<ObjectType> = type_keys
                .iter()
                .filter(|key| !key.trim().is_empty())
                .map(|key| {
                    ObjectType::from_canonical_name(key)
                        .unwrap_or_else(|| ObjectType::Custom(key.clone()))
                })
                .collect();
            vault.set_query_source(
                owner_id,
                &db_core::QuerySource {
                    types,
                    properties: Vec::new(),
                },
            )?;
            session.owner_id = owner_id.clone();
            session.active_view_id.clear();
            refresh_session(vault, session)?;
        }
    }
    Ok(())
}

fn mutate_view(
    vault: &VaultManager,
    owner_id: &str,
    view_id: &str,
    f: impl FnOnce(&mut ViewDef),
) -> Result<(), VaultError> {
    let mut views = vault.views_of(owner_id)?;
    let Some(view) = views.iter_mut().find(|v| v.id == view_id) else {
        return Err(VaultError::ObjectNotFound(view_id.to_string()));
    };
    f(view);
    let saved = view.clone();
    vault.save_view(owner_id, &saved)?;
    Ok(())
}

pub(crate) fn clear_page(session: &mut ViewsSession) {
    session.page_kind.clear();
    session.page_title.clear();
    session.page_subtitle.clear();
    session.page_icon.clear();
    session.page_can_create = false;
}

fn counted(count: usize, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}

/// The header of a type's or a property's own page.
fn set_page(
    vault: &VaultManager,
    session: &mut ViewsSession,
    owner: &ObjectDoc,
) -> Result<(), VaultError> {
    use db_core::model::{property_object, type_object};
    let types = vault.source_types_for_owner(owner)?;
    session.page_can_create = !types.is_empty();
    session.source_types_csv = types
        .iter()
        .map(|t| t.canonical_name().to_string())
        .collect::<Vec<_>>()
        .join(",");
    if owner.object_type == ObjectType::TypeObject {
        let key = type_object::type_key_of(owner).unwrap_or_default();
        let objects = vault.type_object_count(&owner.space_id, &key)?;
        let properties: BTreeSet<_> = type_object::type_panel_properties(owner)
            .into_iter()
            .chain(type_object::type_featured_properties(owner))
            .collect();
        session.page_kind = "type".into();
        session.page_title = type_object::type_plural_name(owner);
        session.page_icon = type_object::type_icon(owner);
        session.page_subtitle = format!(
            "{} · {}",
            counted(objects, "object", "objects"),
            counted(properties.len(), "property", "properties")
        );
    } else {
        session.page_kind = "property".into();
        session.page_title = property_object::property_name_of(owner);
        session.page_icon =
            grid::format_token(Some(property_object::property_format_of(owner))).into();
        session.page_subtitle = if types.is_empty() {
            "Not on any type yet".into()
        } else {
            format!("On {}", counted(types.len(), "type", "types"))
        };
    }
    Ok(())
}

pub fn refresh_session(vault: &VaultManager, session: &mut ViewsSession) -> Result<(), VaultError> {
    if session.owner_id.is_empty() {
        return Ok(());
    }
    let views = vault.views_of(&session.owner_id)?;
    if session.active_view_id.is_empty() {
        session.active_view_id = views.first().map(|v| v.id.clone()).unwrap_or_default();
    }
    session.views_json = serde_json::to_string(&views).unwrap_or_else(|_| "[]".into());
    clear_page(session);
    if let Some(owner) = vault.get_object(&session.owner_id)? {
        session.space_id = owner.space_id.clone();
        if owner.object_type == ObjectType::Query {
            let source = vault
                .evaluate_query_object(&owner.id, Some(&QueryCapability::owner()))
                .map(|eval| eval.source)
                .unwrap_or(db_core::QuerySource {
                    types: Vec::new(),
                    properties: Vec::new(),
                });
            session.source_types_csv = source
                .types
                .iter()
                .map(|t| t.canonical_name().to_string())
                .collect::<Vec<_>>()
                .join(",");
            session.needs_source = source.types.is_empty();
        } else if matches!(
            owner.object_type,
            ObjectType::TypeObject | ObjectType::PropertyObject
        ) {
            set_page(vault, session, &owner)?;
            session.needs_source = false;
        } else {
            session.source_types_csv.clear();
            session.needs_source = false;
        }
    } else {
        session.needs_source = false;
        session.source_types_csv.clear();
    }
    let Some(active) = views.iter().find(|v| v.id == session.active_view_id) else {
        session.empty = true;
        session.row_ids_csv.clear();
        session.row_titles_csv.clear();
        session.done_ids_csv.clear();
        session.grid_json.clear();
        session.total = 0;
        return Ok(());
    };
    session.layout = ViewsSession::layout_label(active.layout).to_string();
    session.filter_json = serde_json::to_string(&active.filter).unwrap_or_default();
    session.filter_chips = filter_chips_label(&active.filter);
    session.sorts_json = serde_json::to_string(&active.sorts).unwrap_or_else(|_| "[]".into());

    let opts =
        load_view_opts(vault, &session.owner_id, &session.active_view_id).unwrap_or_default();
    session.list_style = if opts.list_style.is_empty() {
        ListStyle::Compact.as_str().to_string()
    } else {
        opts.list_style.clone()
    };
    session.gallery_cover = active.cover_property.clone().unwrap_or_default();
    session.gallery_size = CardSize::from_core(active.card_size).as_str().to_string();
    session.gallery_fit = if opts.cover_fit.is_empty() {
        CoverFit::Fit.as_str().to_string()
    } else {
        opts.cover_fit.clone()
    };
    session.gallery_show_icon = opts.show_icon;
    session.kanban_group_by = active.group_by.clone().unwrap_or_else(|| "status".into());
    session.kanban_hidden_csv = active.hidden_groups.join(",");
    session.kanban_colors_json =
        serde_json::to_string(&opts.group_colors).unwrap_or_else(|_| "{}".into());
    session.kanban_cover = opts
        .kanban_cover
        .clone()
        .or_else(|| active.cover_property.clone())
        .unwrap_or_default();
    session.calendar_date_property = active
        .date_property
        .clone()
        .unwrap_or_else(|| DUE_DATE_KEY.into());
    if session.calendar_month.is_empty() {
        session.calendar_month = chrono::Utc::now().format("%Y-%m").to_string();
    }
    session.calendar_span = match active.calendar_span {
        CalendarSpan::Month => "month",
        CalendarSpan::Week => "week",
    }
    .into();
    if session.calendar_anchor.is_empty() {
        session.calendar_anchor = today_local().format("%Y-%m-%d").to_string();
    }
    if session.schedule_day.is_empty() {
        session.schedule_day = today_local().format("%Y-%m-%d").to_string();
    }
    session.end_property = active.end_property.clone().unwrap_or_default();
    let (scale, days) = match active.timeline_scale {
        TimelineScale::Day => ("day", 14),
        TimelineScale::Week => ("week", 56),
        TimelineScale::Month => ("month", 182),
        TimelineScale::Quarter => ("quarter", 364),
    };
    session.timeline_scale = scale.into();
    session.timeline_days = days;
    session.graph_show_labels = opts.graph_show_labels;
    session.graph_type_filter_csv = opts.graph_type_filter.join(",");

    let ctx = ViewContext::now(chrono::Utc::now().timestamp_millis());
    let result = vault.query_view(
        &session.owner_id,
        &session.active_view_id,
        &ctx,
        session.offset,
        VIEWS_PAGE_SIZE,
        Some(&QueryCapability::owner()),
    )?;
    let filtered = apply_search(result, &session.search_text);
    session.total = filtered.total;
    session.summaries_json = serde_json::to_string(&filtered.summaries).unwrap_or_default();
    let source_types: Vec<ObjectType> = session
        .source_types_csv
        .split(',')
        .filter(|s| !s.is_empty())
        .map(|key| vault.resolve_type_from_key(&session.space_id, key))
        .collect();
    let own_key = if session.page_kind == "property" {
        vault
            .get_object(&session.owner_id)?
            .and_then(|owner| db_core::model::property_object::property_key_of(&owner))
    } else {
        None
    };
    let columns = grid::effective_columns(
        vault,
        &session.space_id,
        active,
        &filtered.rows,
        &source_types,
        own_key.as_deref(),
    )?;
    session.columns_json = serde_json::to_string(&columns).unwrap_or_else(|_| "[]".into());
    let table = grid::publish_grid(
        vault,
        &grid::GridInput {
            space_id: &session.space_id,
            owner_id: &session.owner_id,
            rows: &filtered.rows,
            source_types: &source_types,
            columns: &columns,
            summaries: &filtered.summaries,
            align: &opts.column_align,
        },
    )?;
    session.grid_json = serde_json::to_string(&table).unwrap_or_default();
    session.row_ids_csv = filtered
        .rows
        .iter()
        .map(|r| r.id.clone())
        .collect::<Vec<_>>()
        .join(",");
    session.row_titles_csv = filtered
        .rows
        .iter()
        .map(|r| r.title().to_string())
        .collect::<Vec<_>>()
        .join(",");
    session.done_ids_csv = filtered
        .rows
        .iter()
        .filter(|r| crate::object_is_done(r))
        .map(|r| r.id.clone())
        .collect::<Vec<_>>()
        .join(",");
    session.empty = filtered.total == 0;
    session.groups_json = publish_groups(&filtered, active, &opts);
    session.window_truncated = false;
    if active.layout == ViewLayout::Calendar {
        publish_calendar(vault, session, active, &ctx)?;
    }
    if active.layout == ViewLayout::Schedule {
        publish_schedule(vault, session, active, &ctx)?;
    }
    session.timeline_group = active.group_by.clone().unwrap_or_default();
    if active.layout == ViewLayout::Timeline {
        session.group_properties = group_properties(vault, session)?;
        publish_timeline(vault, session, active, &ctx)?;
    }
    if matches!(
        active.layout,
        ViewLayout::Calendar | ViewLayout::Schedule | ViewLayout::Timeline
    ) {
        session.date_properties = date_properties(vault, session)?;
    }
    session.cards_json = publish_cards(vault, &session.owner_id, &filtered.rows, active, &opts)?;
    let (nodes, edges, types) = publish_graph(vault, &filtered.rows, session, &opts);
    session.graph_nodes_json = nodes;
    session.graph_edges_json = edges;
    session.graph_types_json = types;
    if !session.calendar_open_day.is_empty() {
        if let Ok(day) = CalendarDay::parse(&session.calendar_open_day) {
            let _ = publish_day_list(vault, session, &day);
        }
    }
    session.last_error.clear();
    Ok(())
}

fn today_local() -> chrono::NaiveDate {
    chrono::Local::now().date_naive()
}

/// The Space's date properties that carry a time. Every other date is a whole day, saved at noon
/// or midnight UTC.
fn timed_keys(vault: &VaultManager, owner_id: &str) -> Result<BTreeSet<String>, VaultError> {
    let space_id = vault
        .get_object(owner_id)?
        .map(|d| d.space_id)
        .unwrap_or_else(|| "space-personal-vault".into());
    Ok(vault
        .list_library_properties(&space_id, true)?
        .into_iter()
        .filter(|p| p.format == PropertyFormat::Date && p.date_includes_time)
        .map(|p| p.key)
        .collect())
}

/// Older views name Due date "due".
fn date_key(key: &str) -> &str {
    match key {
        "due" | "due_at" => DUE_DATE_KEY,
        other => other,
    }
}

/// The local time of a value on a property that carries one.
fn local_time(
    doc: &ObjectDoc,
    key: &str,
    timed: &BTreeSet<String>,
) -> Option<chrono::DateTime<chrono::Local>> {
    let key = date_key(key);
    if !timed.contains(key) {
        return None;
    }
    let PropertyValue::DateTime(ms) = db_core::doc_property(doc, key)? else {
        return None;
    };
    // A day saved before the property carried times stays a day.
    if db_core::is_day_value(*ms) {
        return None;
    }
    let at = chrono::DateTime::from_timestamp_millis(*ms)?;
    Some(at.with_timezone(&chrono::Local))
}

/// The same local time of day on `day`, for a value that has one.
fn moved_time(doc: &ObjectDoc, key: &str, day: &str, timed: &BTreeSet<String>) -> Option<i64> {
    let at = local_time(doc, key, timed)?;
    let day = chrono::NaiveDate::parse_from_str(day, "%Y-%m-%d").ok()?;
    let moved = day.and_time(at.time()).and_local_timezone(chrono::Local);
    Some(db_core::timed_value_ms(
        moved.earliest()?.timestamp_millis(),
    ))
}

/// A day moved by `delta` weeks; 0 (or an unreadable day) is today.
fn shift_week(day: &str, delta: i32) -> String {
    let today = || today_local().format("%Y-%m-%d").to_string();
    let Ok(day) = chrono::NaiveDate::parse_from_str(day, "%Y-%m-%d") else {
        return today();
    };
    if delta == 0 {
        return today();
    }
    day.checked_add_signed(chrono::TimeDelta::weeks(i64::from(delta)))
        .unwrap_or(day)
        .format("%Y-%m-%d")
        .to_string()
}

/// A day moved by `delta` days; 0 (or an unreadable day) is today.
fn shift_day(day: &str, delta: i32) -> String {
    let today = today_local();
    let moved = match chrono::NaiveDate::parse_from_str(day, "%Y-%m-%d") {
        Ok(day) if delta != 0 => day
            .checked_add_signed(chrono::TimeDelta::days(i64::from(delta)))
            .unwrap_or(day),
        _ => today,
    };
    moved.format("%Y-%m-%d").to_string()
}

fn active_view(vault: &VaultManager, session: &ViewsSession) -> Result<ViewDef, VaultError> {
    vault
        .views_of(&session.owner_id)?
        .into_iter()
        .find(|v| v.id == session.active_view_id)
        .ok_or_else(|| VaultError::ObjectNotFound(session.active_view_id.clone()))
}

/// A new object of the view's default type that passes the view's filters.
fn create_row(vault: &mut VaultManager, session: &ViewsSession) -> Result<String, VaultError> {
    let view = active_view(vault, session)?;
    let space_id = vault
        .get_object(&session.owner_id)?
        .map(|d| d.space_id)
        .unwrap_or_else(|| "space-personal-vault".into());
    // A type's page makes that type; a property's page the first type that uses it.
    let own_type = session.source_types_csv.split(',').next().unwrap_or("");
    let object_type = match view.default_type_id.as_deref() {
        Some(key) => vault.resolve_type_from_key(&space_id, key),
        None if !session.page_kind.is_empty() && own_type.is_empty() => {
            return Err(VaultError::InvalidInput(
                "no type uses this property yet".into(),
            ))
        }
        None if !session.page_kind.is_empty() => vault.resolve_type_from_key(&space_id, own_type),
        None => ObjectType::Task,
    };
    let from_template = view.default_template_id.as_deref().and_then(|template_id| {
        vault
            .create_object_from_type_template(&space_id, template_id, Some("Untitled"))
            .ok()
            .map(|made| (made, template_id))
    });
    let created = match from_template {
        Some((made, template_id)) => {
            crate::templates::copy_template_blocks(vault, template_id, &made.id)?;
            made
        }
        None => vault.create_object(&space_id, object_type, "Untitled", None)?,
    };
    apply_filter_defaults(vault, &created.id, &view.filter)?;
    Ok(created.id)
}

/// The Schedule's Start property, and its End property when that one carries a time too.
/// `None`, with the reason on the session, when Start has no time to write.
fn schedule_keys(
    vault: &VaultManager,
    session: &mut ViewsSession,
) -> Result<Option<(String, Option<String>)>, VaultError> {
    let view = active_view(vault, session)?;
    let start = date_key(view.date_property.as_deref().unwrap_or(DUE_DATE_KEY)).to_string();
    let timed = timed_keys(vault, &session.owner_id)?;
    if !timed.contains(&start) {
        let name = date_properties(vault, session)?
            .into_iter()
            .find(|(key, _)| *key == start)
            .map(|(_, name)| name)
            .unwrap_or(start);
        session.schedule_notice =
            format!("{name} has no time. Pick a start property that includes time.");
        return Ok(None);
    }
    session.schedule_notice.clear();
    let end = view
        .end_property
        .as_deref()
        .map(date_key)
        .filter(|key| *key != start && timed.contains(*key))
        .map(str::to_string);
    Ok(Some((start, end)))
}

/// The stored value for a minute of the Schedule's day, in local time.
fn minute_ms(session: &ViewsSession, minute: i32) -> Option<i64> {
    let day = chrono::NaiveDate::parse_from_str(&session.schedule_day, "%Y-%m-%d").ok()?;
    let at = day.and_time(chrono::NaiveTime::MIN)
        + chrono::TimeDelta::minutes(i64::from(minute.clamp(0, 24 * 60)));
    let at = at.and_local_timezone(chrono::Local).earliest()?;
    Some(db_core::timed_value_ms(at.timestamp_millis()))
}

fn set_time(
    vault: &mut VaultManager,
    object_id: &str,
    key: &str,
    ms: i64,
) -> Result<(), VaultError> {
    vault.set_typed_property(object_id, key, PropertyValue::DateTime(ms), true)?;
    Ok(())
}

fn create_block(
    vault: &mut VaultManager,
    session: &mut ViewsSession,
    start_minute: i32,
    end_minute: i32,
) -> Result<(), VaultError> {
    let Some((start_key, end_key)) = schedule_keys(vault, session)? else {
        return Ok(());
    };
    let start_minute = start_minute.clamp(0, 24 * 60 - 15);
    let (Some(start), Some(end)) = (
        minute_ms(session, start_minute),
        minute_ms(session, end_minute.max(start_minute + 15)),
    ) else {
        return Ok(());
    };
    let id = create_row(vault, session)?;
    set_time(vault, &id, &start_key, start)?;
    if let Some(end_key) = end_key {
        set_time(vault, &id, &end_key, end)?;
    }
    Ok(())
}

fn drop_on_hours(
    vault: &mut VaultManager,
    session: &mut ViewsSession,
    object_id: &str,
    minute: i32,
) -> Result<(), VaultError> {
    let Some((start_key, end_key)) = schedule_keys(vault, session)? else {
        return Ok(());
    };
    let minute = minute.clamp(0, 24 * 60 - 15);
    let (Some(start), Some(end)) = (minute_ms(session, minute), minute_ms(session, minute + 30))
    else {
        return Ok(());
    };
    set_time(vault, object_id, &start_key, start)?;
    if let Some(end_key) = end_key {
        set_time(vault, object_id, &end_key, end)?;
    }
    Ok(())
}

/// Move a block's Start and End. The end stays at least 15 minutes after the start.
fn move_block(
    vault: &mut VaultManager,
    session: &mut ViewsSession,
    object_id: &str,
    start_minutes: i32,
    end_minutes: i32,
) -> Result<(), VaultError> {
    let Some((start_key, end_key)) = schedule_keys(vault, session)? else {
        return Ok(());
    };
    let Some(doc) = vault.get_object(object_id)? else {
        return Ok(());
    };
    let timed = timed_keys(vault, &session.owner_id)?;
    let Some(start) = local_time(&doc, &start_key, &timed).map(|at| at.timestamp_millis()) else {
        return Ok(());
    };
    let new_start = start + i64::from(start_minutes) * 60_000;
    if start_minutes != 0 {
        set_time(
            vault,
            object_id,
            &start_key,
            db_core::timed_value_ms(new_start),
        )?;
    }
    let Some(end_key) = end_key else {
        return Ok(());
    };
    let end = local_time(&doc, &end_key, &timed)
        .map(|at| at.timestamp_millis())
        .filter(|end| *end > start);
    // A block with no End stays that way when only moved.
    if end.is_none() && end_minutes == start_minutes {
        return Ok(());
    }
    let new_end = (end.unwrap_or(start + 30 * 60_000) + i64::from(end_minutes) * 60_000)
        .max(new_start + 15 * 60_000);
    set_time(vault, object_id, &end_key, db_core::timed_value_ms(new_end))
}

/// Read the Schedule's day: timed blocks, all-day objects and those with no start.
fn publish_schedule(
    vault: &VaultManager,
    session: &mut ViewsSession,
    view: &ViewDef,
    ctx: &ViewContext,
) -> Result<(), VaultError> {
    use chrono::{Days, Local, NaiveDate, NaiveTime, Timelike};
    let day = NaiveDate::parse_from_str(&session.schedule_day, "%Y-%m-%d")
        .unwrap_or_else(|_| today_local());
    let midnight = |day: NaiveDate| {
        day.and_time(NaiveTime::MIN)
            .and_local_timezone(Local)
            .earliest()
            .map(|at| at.timestamp_millis())
    };
    let next = day.checked_add_days(Days::new(1)).unwrap_or(day);
    let (Some(from), Some(to)) = (midnight(day), midnight(next)) else {
        return Ok(());
    };
    let window = vault.query_view_window(
        &session.owner_id,
        &session.active_view_id,
        ctx,
        from,
        to,
        500,
        &Local,
        Some(&QueryCapability::owner()),
    )?;
    session.window_truncated = window.truncated;
    let timed = timed_keys(vault, &session.owner_id)?;
    let needle = session.search_text.trim().to_lowercase();
    let start_key = view.date_property.as_deref().unwrap_or(DUE_DATE_KEY);
    let item = |doc: &ObjectDoc| ScheduleItem {
        id: doc.id.clone(),
        title: doc.title().to_string(),
        done: crate::object_is_done(doc),
        columns: 1,
        ..ScheduleItem::default()
    };
    let wanted = |doc: &&ObjectDoc| doc.title().to_lowercase().contains(&needle);

    let mut blocks = Vec::new();
    let mut all_day = Vec::new();
    for doc in window.rows.iter().filter(wanted) {
        let Some(start) = local_time(doc, start_key, &timed) else {
            all_day.push(item(doc));
            continue;
        };
        // Minutes into this day; a block from an earlier day starts at midnight.
        let into = |ms: i64| ((ms - from) / 60_000).clamp(0, 24 * 60) as i32;
        let start_ms = start.timestamp_millis();
        let end_ms = view
            .end_property
            .as_deref()
            .and_then(|key| local_time(doc, key, &timed))
            .map(|end| end.timestamp_millis())
            .filter(|end| *end > start_ms)
            .unwrap_or(start_ms + 30 * 60_000);
        blocks.push(ScheduleItem {
            start: into(start_ms),
            end: into(end_ms),
            ..item(doc)
        });
    }
    pack_columns(&mut blocks);

    session.schedule_blocks = blocks;
    session.schedule_all_day = all_day;
    session.schedule_unscheduled = window.undated.iter().filter(wanted).map(item).collect();
    let now = Local::now();
    session.schedule_now_minute =
        (now.date_naive() == day).then(|| (now.hour() * 60 + now.minute()) as i32);
    Ok(())
}

/// Give overlapping blocks side-by-side columns, like a calendar day view.
fn pack_columns(blocks: &mut [ScheduleItem]) {
    blocks.sort_by_key(|b| (b.start, b.end));
    let mut group_start = 0;
    // Where each column of the current group ends.
    let mut ends: Vec<i32> = Vec::new();
    for i in 0..blocks.len() {
        if ends.iter().all(|end| *end <= blocks[i].start) {
            for block in &mut blocks[group_start..i] {
                block.columns = ends.len() as i32;
            }
            group_start = i;
            ends.clear();
        }
        let column = match ends.iter().position(|end| *end <= blocks[i].start) {
            Some(column) => column,
            None => {
                ends.push(0);
                ends.len() - 1
            }
        };
        ends[column] = blocks[i].end;
        blocks[i].column = column as i32;
    }
    let columns = ends.len() as i32;
    for block in &mut blocks[group_start..] {
        block.columns = columns;
    }
}

/// The Space's date properties, with Due date first even where it is built in.
fn date_properties(
    vault: &VaultManager,
    session: &ViewsSession,
) -> Result<Vec<(String, String)>, VaultError> {
    let space_id = vault
        .get_object(&session.owner_id)?
        .map(|d| d.space_id)
        .unwrap_or_else(|| "space-personal-vault".into());
    let mut out = vec![(DUE_DATE_KEY.to_string(), "Due date".to_string())];
    let mut rest: Vec<(String, String)> = vault
        .list_library_properties(&space_id, false)?
        .into_iter()
        .filter(|p| p.format == PropertyFormat::Date)
        .filter(|p| !matches!(p.key.as_str(), "due_date" | "due" | "due_at"))
        .map(|p| (p.key, p.name))
        .collect();
    rest.sort_by(|a, b| a.1.cmp(&b.1));
    out.extend(rest);
    Ok(out)
}

/// Status first, then the Space's select properties.
fn group_properties(
    vault: &VaultManager,
    session: &ViewsSession,
) -> Result<Vec<(String, String)>, VaultError> {
    let space_id = vault
        .get_object(&session.owner_id)?
        .map(|d| d.space_id)
        .unwrap_or_else(|| "space-personal-vault".into());
    let mut out = vec![("status".to_string(), "Status".to_string())];
    let mut rest: Vec<(String, String)> = vault
        .list_library_properties(&space_id, false)?
        .into_iter()
        .filter(|p| p.format == PropertyFormat::Select && p.key != "status")
        .map(|p| (p.key, p.name))
        .collect();
    rest.sort_by(|a, b| a.1.cmp(&b.1));
    out.extend(rest);
    Ok(out)
}

/// Move a bar's Start and End by whole days, keeping any time of day. The end never passes before
/// the start, and without an End property only the start moves.
fn move_span(
    vault: &mut VaultManager,
    session: &ViewsSession,
    object_id: &str,
    start_days: i32,
    end_days: i32,
) -> Result<(), VaultError> {
    let view = vault
        .views_of(&session.owner_id)?
        .into_iter()
        .find(|v| v.id == session.active_view_id)
        .ok_or_else(|| VaultError::ObjectNotFound(session.active_view_id.clone()))?;
    // Older views name Due date "due"; write the property itself.
    let start_key = match view.date_property.as_deref() {
        None | Some("due" | "due_at") => DUE_DATE_KEY,
        Some(key) => key,
    };
    let Some(doc) = vault.get_object(object_id)? else {
        return Ok(());
    };
    let timed = timed_keys(vault, &session.owner_id)?;
    let Some(start) = day_of(&doc, start_key, &timed) else {
        return Ok(());
    };
    let shift = |day: chrono::NaiveDate, days: i32| {
        day.checked_add_signed(chrono::TimeDelta::days(i64::from(days)))
            .unwrap_or(day)
    };
    // A value on the new day, at the old time of day when there was one.
    let value = |key: &str, day: chrono::NaiveDate| {
        let text = day.format("%Y-%m-%d").to_string();
        moved_time(&doc, key, &text, &timed).or_else(|| day_to_millis(&text))
    };
    let end_key = view.end_property.as_deref().filter(|k| *k != start_key);
    let end = end_key.and_then(|key| day_of(&doc, key, &timed));
    let mut new_start = shift(start, start_days);
    // Resizing from the left stops at the end.
    if end_days == 0 {
        if let Some(end) = end.filter(|end| *end >= start) {
            new_start = new_start.min(end);
        }
    }
    if start_days != 0 {
        if let Some(ms) = value(start_key, new_start) {
            vault.set_typed_property(object_id, start_key, PropertyValue::DateTime(ms), true)?;
        }
    }
    let Some(end_key) = end_key else {
        return Ok(());
    };
    if end_days == 0 {
        return Ok(());
    }
    // Resizing a bar with no end yet counts from its start; moving one leaves the end empty.
    if end.is_none() && start_days != 0 {
        return Ok(());
    }
    let new_end = shift(end.unwrap_or(start), end_days).max(new_start);
    let ms = match end {
        Some(_) => value(end_key, new_end),
        None => day_to_millis(&new_end.format("%Y-%m-%d").to_string()),
    };
    if let Some(ms) = ms {
        vault.set_typed_property(object_id, end_key, PropertyValue::DateTime(ms), true)?;
    }
    Ok(())
}

/// Start an undated row on a Timeline day, ending a day later when an End property is bound.
fn date_span(
    vault: &mut VaultManager,
    session: &ViewsSession,
    object_id: &str,
    day_offset: i32,
) -> Result<(), VaultError> {
    let view = vault
        .views_of(&session.owner_id)?
        .into_iter()
        .find(|v| v.id == session.active_view_id)
        .ok_or_else(|| VaultError::ObjectNotFound(session.active_view_id.clone()))?;
    let start_key = match view.date_property.as_deref() {
        None | Some("due" | "due_at") => DUE_DATE_KEY,
        Some(key) => key,
    };
    let Ok(from) = chrono::NaiveDate::parse_from_str(&session.timeline_from, "%Y-%m-%d") else {
        return Ok(());
    };
    let last = session.timeline_days.max(1) - 1;
    let offset = i64::from(day_offset).clamp(0, last);
    let Some(start) = from.checked_add_signed(chrono::TimeDelta::days(offset)) else {
        return Ok(());
    };
    let mut write = |key: &str, day: chrono::NaiveDate| -> Result<(), VaultError> {
        if let Some(ms) = day_to_millis(&day.format("%Y-%m-%d").to_string()) {
            vault.set_typed_property(object_id, key, PropertyValue::DateTime(ms), true)?;
        }
        Ok(())
    };
    write(start_key, start)?;
    if let Some(end_key) = view.end_property.as_deref().filter(|k| *k != start_key) {
        write(end_key, start.succ_opt().unwrap_or(start))?;
    }
    Ok(())
}

/// The calendar day a date value names; timed values use local time.
fn day_of(doc: &ObjectDoc, key: &str, timed: &BTreeSet<String>) -> Option<chrono::NaiveDate> {
    let key = date_key(key);
    let PropertyValue::DateTime(ms) = db_core::doc_property(doc, key)? else {
        return None;
    };
    match local_time(doc, key, timed) {
        Some(at) => Some(at.date_naive()),
        None => Some(chrono::DateTime::from_timestamp_millis(*ms)?.date_naive()),
    }
}

/// Read the month grid or week on screen by date, so a view's page size hides nothing.
fn publish_calendar(
    vault: &VaultManager,
    session: &mut ViewsSession,
    view: &ViewDef,
    ctx: &ViewContext,
) -> Result<(), VaultError> {
    use chrono::{Datelike, Days, Local, NaiveDate, NaiveTime};
    let first = if session.calendar_span == "week" {
        NaiveDate::parse_from_str(&session.calendar_anchor, "%Y-%m-%d")
            .ok()
            .and_then(|day| {
                day.checked_sub_days(Days::new(u64::from(day.weekday().num_days_from_monday())))
            })
    } else {
        NaiveDate::parse_from_str(&format!("{}-01", session.calendar_month), "%Y-%m-%d")
            .ok()
            .and_then(|day| {
                day.checked_sub_days(Days::new(u64::from(day.weekday().num_days_from_sunday())))
            })
    };
    let Some(first) = first else {
        return Ok(());
    };
    // A month grid has at most six weeks.
    let days = if session.calendar_span == "week" {
        7
    } else {
        42
    };
    let midnight = |day: NaiveDate| {
        day.and_time(NaiveTime::MIN)
            .and_local_timezone(Local)
            .earliest()
            .map(|at| at.timestamp_millis())
    };
    let end = first.checked_add_days(Days::new(days)).unwrap_or(first);
    let (Some(from), Some(to)) = (midnight(first), midnight(end)) else {
        return Ok(());
    };
    let window = vault.query_view_window(
        &session.owner_id,
        &session.active_view_id,
        ctx,
        from,
        to,
        1000,
        &Local,
        Some(&QueryCapability::owner()),
    )?;
    session.window_truncated = window.truncated;
    let timed = timed_keys(vault, &session.owner_id)?;
    let needle = session.search_text.trim().to_lowercase();
    let start_key = view.date_property.as_deref().unwrap_or(DUE_DATE_KEY);
    let mut by_day: BTreeMap<NaiveDate, (Vec<&str>, Vec<&str>)> = BTreeMap::new();
    let mut done: Vec<&str> = Vec::new();
    session.calendar_times.clear();
    for doc in window
        .rows
        .iter()
        .filter(|doc| doc.title().to_lowercase().contains(&needle))
    {
        let Some(start) = day_of(doc, start_key, &timed) else {
            continue;
        };
        let last = view
            .end_property
            .as_deref()
            .and_then(|key| day_of(doc, key, &timed))
            .filter(|last| *last > start)
            .unwrap_or(start);
        for day in start
            .max(first)
            .iter_days()
            .take_while(|day| *day <= last && *day < end)
        {
            let (ids, titles) = by_day.entry(day).or_default();
            ids.push(doc.id.as_str());
            titles.push(doc.title());
        }
        if let Some(at) = local_time(doc, start_key, &timed) {
            session
                .calendar_times
                .insert(doc.id.clone(), at.format("%H:%M").to_string());
        }
        if crate::object_is_done(doc) {
            done.push(doc.id.as_str());
        }
    }
    let groups: Vec<serde_json::Value> = by_day
        .into_iter()
        .map(|(day, (ids, titles))| {
            serde_json::json!({
                "key": day.format("%Y-%m-%d").to_string(),
                "ids": ids,
                "titles": titles,
            })
        })
        .collect();
    session.groups_json = serde_json::Value::Array(groups).to_string();
    for id in done {
        if !session.done_ids_csv.split(',').any(|known| known == id) {
            if !session.done_ids_csv.is_empty() {
                session.done_ids_csv.push(',');
            }
            session.done_ids_csv.push_str(id);
        }
    }
    Ok(())
}

/// The lane a row belongs to: its value of the grouping property.
fn lane_of(doc: &ObjectDoc, key: &str) -> String {
    let value = prop_text(doc, key);
    if value.is_empty() {
        "(empty)".into()
    } else if key == "status" {
        db_core::canonical_task_status_owned(&value)
    } else {
        value
    }
}

/// Read the Timeline's range: a bar for each dated row, and the rows with no start.
fn publish_timeline(
    vault: &VaultManager,
    session: &mut ViewsSession,
    view: &ViewDef,
    ctx: &ViewContext,
) -> Result<(), VaultError> {
    use chrono::{Days, Local, NaiveDate, NaiveTime};
    let days = session.timeline_days.max(1).unsigned_abs();
    let from = NaiveDate::parse_from_str(&session.timeline_from, "%Y-%m-%d").unwrap_or_else(|_| {
        // Today sits a little in from the left edge.
        let today = today_local();
        today.checked_sub_days(Days::new(days / 8)).unwrap_or(today)
    });
    session.timeline_from = from.format("%Y-%m-%d").to_string();
    let midnight = |day: NaiveDate| {
        day.and_time(NaiveTime::MIN)
            .and_local_timezone(Local)
            .earliest()
            .map(|at| at.timestamp_millis())
    };
    let end = from.checked_add_days(Days::new(days)).unwrap_or(from);
    let (Some(from_ms), Some(to_ms)) = (midnight(from), midnight(end)) else {
        return Ok(());
    };
    let window = vault.query_view_window(
        &session.owner_id,
        &session.active_view_id,
        ctx,
        from_ms,
        to_ms,
        1000,
        &Local,
        Some(&QueryCapability::owner()),
    )?;
    session.window_truncated = window.truncated;
    let timed = timed_keys(vault, &session.owner_id)?;
    let needle = session.search_text.trim().to_lowercase();
    let start_key = view.date_property.as_deref().unwrap_or(DUE_DATE_KEY);
    let row = |doc: &ObjectDoc| {
        let start = day_of(doc, start_key, &timed);
        let end = view
            .end_property
            .as_deref()
            .and_then(|key| day_of(doc, key, &timed))
            .filter(|end| start.is_some_and(|start| *end > start))
            .or(start);
        let text = |day: Option<NaiveDate>| {
            day.map(|d| d.format("%Y-%m-%d").to_string())
                .unwrap_or_default()
        };
        TimelineRow {
            id: doc.id.clone(),
            title: doc.title().to_string(),
            done: crate::object_is_done(doc),
            start: text(start),
            end: text(end),
            lane: view
                .group_by
                .as_deref()
                .map(|key| lane_of(doc, key))
                .unwrap_or_default(),
        }
    };
    let wanted = |doc: &&ObjectDoc| doc.title().to_lowercase().contains(&needle);
    session.timeline_rows = window.rows.iter().filter(wanted).map(row).collect();
    // Lanes in the property's option order, else Status order, else by name, with "(empty)"
    // last; rows keep the view's order.
    let options: Vec<String> = match view.group_by.as_deref() {
        Some(key) => {
            let space_id = vault
                .get_object(&session.owner_id)?
                .map(|owner| owner.space_id);
            match space_id {
                Some(space_id) => vault
                    .library_property(&space_id, key)?
                    .map(|record| record.options.into_iter().map(|o| o.name).collect())
                    .unwrap_or_default(),
                None => Vec::new(),
            }
        }
        None => Vec::new(),
    };
    session.timeline_rows.sort_by_key(|row| {
        let option = options.iter().position(|label| *label == row.lane);
        let rank = [
            TASK_STATUS_BACKLOG,
            TASK_STATUS_DESIGN,
            TASK_STATUS_TODO,
            TASK_STATUS_IN_PROGRESS,
            TASK_STATUS_DONE,
        ]
        .iter()
        .position(|status| *status == row.lane);
        (
            row.lane == "(empty)",
            option.unwrap_or(usize::MAX),
            rank.unwrap_or(usize::MAX),
            row.lane.clone(),
        )
    });
    session.timeline_undated = window.undated.iter().filter(wanted).map(row).collect();
    Ok(())
}

/// `YYYY-MM` moved by `delta` months; 0 (or an unreadable month) is this month.
fn shift_month(month: &str, delta: i32) -> String {
    use chrono::{Months, NaiveDate};
    let this_month = || chrono::Utc::now().format("%Y-%m").to_string();
    if delta == 0 {
        return this_month();
    }
    let Ok(first) = NaiveDate::parse_from_str(&format!("{month}-01"), "%Y-%m-%d") else {
        return this_month();
    };
    let months = Months::new(delta.unsigned_abs());
    let moved = if delta > 0 {
        first.checked_add_months(months)
    } else {
        first.checked_sub_months(months)
    };
    moved.unwrap_or(first).format("%Y-%m").to_string()
}

fn apply_search(mut result: ViewResult, text: &str) -> ViewResult {
    let needle = text.trim().to_ascii_lowercase();
    if needle.is_empty() {
        return result;
    }
    result.rows.retain(|doc| {
        doc.title().to_ascii_lowercase().contains(&needle)
            || doc
                .public_properties
                .values()
                .any(|v| format!("{v:?}").to_ascii_lowercase().contains(&needle))
    });
    result.total = result.rows.len();
    result
}

fn filter_chips_label(tree: &FilterTree) -> String {
    fn walk(node: &FilterTree, out: &mut Vec<String>) {
        match node {
            FilterTree::Rule {
                property_key,
                condition,
                value,
            } => {
                out.push(format!(
                    "{property_key} {} {}",
                    condition_label(*condition),
                    value_label(value)
                ));
            }
            FilterTree::All { children } | FilterTree::Any { children } => {
                for child in children {
                    walk(child, out);
                }
            }
        }
    }
    let mut chips = Vec::new();
    walk(tree, &mut chips);
    chips.join(" | ")
}

fn condition_label(condition: Condition) -> &'static str {
    match condition {
        Condition::Equal => "=",
        Condition::NotEqual => "≠",
        Condition::Greater => ">",
        Condition::Less => "<",
        Condition::GreaterOrEqual => "≥",
        Condition::LessOrEqual => "≤",
        Condition::Contains => "contains",
        Condition::NotContains => "not contains",
        Condition::In => "in",
        Condition::NotIn => "not in",
        Condition::AllIn => "all in",
        Condition::Empty => "empty",
        Condition::NotEmpty => "not empty",
    }
}

fn value_label(value: &FilterValue) -> String {
    match value {
        FilterValue::Text(s)
        | FilterValue::Select(s)
        | FilterValue::TextEquals(s)
        | FilterValue::TextStartsWith(s) => s.clone(),
        FilterValue::Number(n) => format!("{n}"),
        FilterValue::Bool(b) => b.to_string(),
        FilterValue::Date(d) => d.to_string(),
        FilterValue::Ids(ids) => ids.join(","),
        FilterValue::RelativeDate(RelativeDate::Today) => "Today".into(),
        FilterValue::RelativeDate(RelativeDate::Tomorrow) => "Tomorrow".into(),
        FilterValue::RelativeDate(RelativeDate::Yesterday) => "Yesterday".into(),
        FilterValue::RelativeDate(RelativeDate::ThisWeek) => "This week".into(),
        FilterValue::RelativeDate(RelativeDate::DaysAgo { days }) => format!("{days} days ago"),
        FilterValue::RelativeDate(RelativeDate::DaysFromNow { days }) => {
            format!("{days} days from now")
        }
        FilterValue::RelativeDate(RelativeDate::Exact { day }) => day.clone(),
        FilterValue::CurrentUser => "Current user".into(),
        FilterValue::ThisObject => "This object".into(),
        FilterValue::None => String::new(),
    }
}

fn property_value_as_edit_text(value: &PropertyValue) -> String {
    match value {
        PropertyValue::Text(s)
        | PropertyValue::Select(s)
        | PropertyValue::Url(s)
        | PropertyValue::Email(s)
        | PropertyValue::Phone(s) => s.clone(),
        PropertyValue::Number(n) => format!("{n}"),
        PropertyValue::Boolean(b) => b.to_string(),
        PropertyValue::DateTime(ms) => ms.to_string(),
        PropertyValue::MultiSelect(v) => v.first().cloned().unwrap_or_default(),
        PropertyValue::Object(id) => id.clone(),
        PropertyValue::CidAttachment(hash) => hash.0.clone(),
        PropertyValue::Objects(ids) | PropertyValue::Files(ids) => {
            ids.first().cloned().unwrap_or_default()
        }
        PropertyValue::MultiValueConflict(values) => values
            .first()
            .map(property_value_as_edit_text)
            .unwrap_or_default(),
    }
}

fn apply_filter_defaults(
    vault: &VaultManager,
    object_id: &str,
    filter: &FilterTree,
) -> Result<(), VaultError> {
    fn collect(node: &FilterTree, out: &mut Vec<(String, PropertyValue)>) {
        match node {
            FilterTree::Rule {
                property_key,
                condition,
                value,
            } => {
                if matches!(condition, Condition::Equal | Condition::Contains) {
                    if let Some(pv) = filter_value_to_property(value) {
                        out.push((property_key.clone(), pv));
                    }
                }
            }
            FilterTree::All { children } => {
                for child in children {
                    collect(child, out);
                }
            }
            FilterTree::Any { children } => {
                // Fill the first branch so the row stays visible under OR groups.
                if let Some(first) = children.first() {
                    collect(first, out);
                }
            }
        }
    }
    let mut pairs = Vec::new();
    collect(filter, &mut pairs);
    for (key, value) in pairs {
        vault.set_typed_property(object_id, &key, value, true)?;
    }
    Ok(())
}

fn filter_value_to_property(value: &FilterValue) -> Option<PropertyValue> {
    match value {
        FilterValue::Text(s) | FilterValue::TextEquals(s) | FilterValue::TextStartsWith(s) => {
            Some(PropertyValue::Text(s.clone()))
        }
        FilterValue::Select(s) => Some(PropertyValue::Select(s.clone())),
        FilterValue::Number(n) => Some(PropertyValue::Number(*n)),
        FilterValue::Bool(b) => Some(PropertyValue::Boolean(*b)),
        FilterValue::Date(ms) => Some(PropertyValue::DateTime(*ms)),
        _ => None,
    }
}

fn uuid_like() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("{nanos:x}")
}

fn load_view_opts(
    vault: &VaultManager,
    owner_id: &str,
    view_id: &str,
) -> Result<ViewUiOpts, VaultError> {
    let Some(doc) = vault.get_object(owner_id)? else {
        return Ok(ViewUiOpts::default());
    };
    let key = view_opts_key(view_id);
    let Some(PropertyValue::Text(json)) = doc
        .public_properties
        .get(&key)
        .or_else(|| doc.private_properties.get(&key))
        .cloned()
    else {
        return Ok(ViewUiOpts {
            show_icon: true,
            graph_show_labels: true,
            ..ViewUiOpts::default()
        });
    };
    Ok(serde_json::from_str(&json).unwrap_or_else(|_| ViewUiOpts {
        show_icon: true,
        graph_show_labels: true,
        ..ViewUiOpts::default()
    }))
}

fn save_view_opts(
    vault: &VaultManager,
    owner_id: &str,
    view_id: &str,
    opts: &ViewUiOpts,
) -> Result<(), VaultError> {
    let json = serde_json::to_string(opts).unwrap_or_else(|_| "{}".into());
    vault.set_typed_property(
        owner_id,
        &view_opts_key(view_id),
        PropertyValue::Text(json),
        true,
    )?;
    Ok(())
}

fn day_to_millis(day: &str) -> Option<i64> {
    let date = chrono::NaiveDate::parse_from_str(day, "%Y-%m-%d").ok()?;
    Some(date.and_hms_opt(12, 0, 0)?.and_utc().timestamp_millis())
}

fn publish_day_list(
    vault: &VaultManager,
    session: &mut ViewsSession,
    day: &CalendarDay,
) -> Result<(), VaultError> {
    let space_id = if session.space_id.is_empty() {
        "space-personal-vault".into()
    } else {
        session.space_id.clone()
    };
    let date = vault.date_object(&space_id, day.clone())?;
    let mut ids = Vec::new();
    let mut titles = Vec::new();
    for doc in date
        .date_property_hits
        .iter()
        .chain(date.mentions.iter())
        .chain(date.created_that_day.iter())
    {
        if ids.iter().any(|id| id == &doc.id) {
            continue;
        }
        ids.push(doc.id.clone());
        titles.push(doc.title().to_string());
        if crate::object_is_done(doc) && !session.done_ids_csv.split(',').any(|id| id == doc.id) {
            if !session.done_ids_csv.is_empty() {
                session.done_ids_csv.push(',');
            }
            session.done_ids_csv.push_str(&doc.id);
        }
    }
    session.calendar_day_ids_csv = ids.join(",");
    session.calendar_day_titles_csv = titles.join(",");
    Ok(())
}

fn prop_text(doc: &ObjectDoc, key: &str) -> String {
    db_core::doc_property(doc, key)
        .map(property_value_as_edit_text)
        .unwrap_or_default()
}

fn publish_groups(result: &ViewResult, view: &ViewDef, opts: &ViewUiOpts) -> String {
    let hidden: std::collections::BTreeSet<&str> =
        view.hidden_groups.iter().map(String::as_str).collect();
    let mut keys: Vec<String> = result.groups.iter().map(|g| g.key.clone()).collect();
    // Keep known statuses visible even when empty (unless hidden).
    for status in [
        TASK_STATUS_BACKLOG,
        TASK_STATUS_DESIGN,
        TASK_STATUS_TODO,
        TASK_STATUS_IN_PROGRESS,
        TASK_STATUS_DONE,
    ] {
        if !keys.iter().any(|k| k == status) && !hidden.contains(status) {
            keys.push(status.to_string());
        }
    }
    for key in &view.hidden_groups {
        if !keys.iter().any(|k| k == key) {
            keys.push(key.clone());
        }
    }
    let mut out = Vec::new();
    for key in keys {
        let rows = result
            .groups
            .iter()
            .find(|g| g.key == key)
            .map(|g| &g.rows[..])
            .unwrap_or(&[]);
        let color = opts
            .group_colors
            .get(&key)
            .cloned()
            .unwrap_or_else(|| default_group_color(&key).to_string());
        out.push(serde_json::json!({
            "key": key,
            "color": color,
            "hidden": hidden.contains(key.as_str()),
            "ids": rows.iter().map(|r| r.id.clone()).collect::<Vec<_>>(),
            "titles": rows.iter().map(|r| r.title().to_string()).collect::<Vec<_>>(),
        }));
    }
    serde_json::to_string(&out).unwrap_or_else(|_| "[]".into())
}

fn default_group_color(key: &str) -> &'static str {
    match db_core::canonical_task_status(key) {
        TASK_STATUS_DONE => "green",
        TASK_STATUS_IN_PROGRESS => "amber",
        TASK_STATUS_TODO => "blue",
        TASK_STATUS_DESIGN => "violet",
        "Urgent" => "red",
        TASK_STATUS_BACKLOG => "violet",
        _ => {
            let idx = key
                .bytes()
                .fold(0usize, |a, b| a.wrapping_add(usize::from(b)));
            LABEL_COLORS[idx % LABEL_COLORS.len()]
        }
    }
}

/// Cover tints of the drawn gallery (`CVS.QRY.240.102.DSK`), as colour tokens.
const COVER_COLORS: [&str; 6] = ["blue", "violet", "green", "amber", "pink", "teal"];
/// Tag chips that fit on one card.
const CARD_TAGS: usize = 3;

/// A card's cover tint: the same object keeps it through sorts and filters.
fn cover_color(id: &str) -> &'static str {
    let sum = id
        .bytes()
        .fold(0usize, |a, b| a.wrapping_add(usize::from(b)));
    COVER_COLORS[sum % COVER_COLORS.len()]
}

/// The card's tags with their option colours ("gray" when an option has none).
fn card_tags(vault: &VaultManager, doc: &ObjectDoc) -> Result<Vec<serde_json::Value>, VaultError> {
    // An object can hold an empty `tag` beside a filled legacy `tags`, so skip empty ones.
    let found = ["tag", "tags"].into_iter().find_map(|key| {
        let names = match db_core::doc_property(doc, key)? {
            PropertyValue::MultiSelect(names) => names.clone(),
            other => vec![property_value_as_edit_text(other)],
        };
        names
            .iter()
            .any(|name| !name.is_empty())
            .then_some((key, names))
    });
    let Some((key, names)) = found else {
        return Ok(Vec::new());
    };
    let options = match vault.property_object_by_key(&doc.space_id, key)? {
        Some(property) => vault.option_objects(&property.id)?,
        None => Vec::new(),
    };
    Ok(names
        .into_iter()
        .filter(|name| !name.is_empty())
        .take(CARD_TAGS)
        .map(|name| {
            let color = options
                .iter()
                .find(|o| db_core::model::option_name(o) == name)
                .map(db_core::model::option_color)
                .unwrap_or_else(|| "gray".into());
            serde_json::json!({ "name": name, "color": color })
        })
        .collect())
}

fn publish_cards(
    vault: &VaultManager,
    owner_id: &str,
    rows: &[ObjectDoc],
    view: &ViewDef,
    opts: &ViewUiOpts,
) -> Result<String, VaultError> {
    use chrono::Datelike;
    let timed = timed_keys(vault, owner_id)?;
    let this_year = today_local().year();
    let cover_key = view.cover_property.as_deref().unwrap_or("");
    // Properties switched off in the view settings stay off its cards too.
    let off: BTreeSet<&str> = view
        .columns
        .iter()
        .filter(|c| !c.visible)
        .map(|c| date_key(&c.property_key))
        .collect();
    let today = today_local();
    let mut options = BTreeMap::new();
    let mut out = Vec::new();
    for doc in rows {
        let cover = if cover_key.is_empty() {
            prop_text(doc, "cover")
        } else {
            prop_text(doc, cover_key)
        };
        let description = prop_text(doc, "description");
        let status = if off.contains("status") {
            String::new()
        } else {
            db_core::canonical_task_status_owned(&prop_text(doc, "status"))
        };
        let priority = if off.contains("priority") {
            String::new()
        } else {
            prop_text(doc, "priority")
        };
        let date_prop = view.date_property.as_deref().unwrap_or(DUE_DATE_KEY);
        let due_off = off.contains(date_key(date_prop));
        let due = if due_off {
            String::new()
        } else {
            prop_text(doc, date_prop)
        };
        let due_day = day_of(doc, date_prop, &timed).filter(|_| !due_off);
        let overdue = due_day.is_some_and(|day| day < today) && !crate::object_is_done(doc);
        let due_label = due_day.map_or_else(String::new, |day| {
            let format = if day.year() == this_year {
                "%b %-d"
            } else {
                "%b %-d, %Y"
            };
            day.format(format).to_string()
        });
        let extras = grid::board_extras(vault, doc, &priority, &off, &mut options)?;
        out.push(serde_json::json!({
            "id": doc.id,
            "title": doc.title(),
            "description": description,
            "cover": cover,
            "has_cover": !cover.is_empty(),
            "type_icon": doc.object_type.canonical_name(),
            "show_icon": opts.show_icon,
            "status": status,
            "priority": priority,
            "due": due,
            "due_label": due_label,
            "overdue": overdue,
            "priority_color": extras.priority_color,
            "assignee": extras.assignee,
            "project": extras.project,
            "tags": if off.contains("tag") || off.contains("tags") {
                Vec::new()
            } else {
                card_tags(vault, doc)?
            },
            "cover_color": cover_color(&doc.id),
            "inline_a": status,
            "inline_b": priority,
            "inline_c": due,
        }));
    }
    Ok(serde_json::to_string(&out).unwrap_or_else(|_| "[]".into()))
}

fn publish_graph(
    vault: &VaultManager,
    rows: &[ObjectDoc],
    session: &ViewsSession,
    opts: &ViewUiOpts,
) -> (String, String, String) {
    use crate::graph_layout::{layout_graph, GraphForces};
    use std::collections::{BTreeMap, BTreeSet};

    // The type filter keeps only the types listed (all when empty); filtered-out
    // objects leave the graph. Search only dims the objects that don't match.
    let type_filter: BTreeSet<String> = {
        let from_session: BTreeSet<String> = session
            .graph_type_filter_csv
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect();
        if from_session.is_empty() {
            opts.graph_type_filter.iter().cloned().collect()
        } else {
            from_session
        }
    };
    let needle = session.graph_search.trim().to_ascii_lowercase();

    // Plural type names for the legend ("Tasks"), from the space's types.
    let mut plural: BTreeMap<String, String> = BTreeMap::new();
    if let Some(space_id) = rows.first().map(|r| r.space_id.clone()) {
        for (layout, _) in vault.list_types_with_counts(&space_id).unwrap_or_default() {
            plural.insert(
                layout.object_type.canonical_name().to_string(),
                layout.plural_name.clone(),
            );
        }
    }

    let shown: Vec<&ObjectDoc> = rows
        .iter()
        .filter(|doc| {
            type_filter.is_empty() || type_filter.contains(doc.object_type.canonical_name())
        })
        .collect();
    let slot: BTreeMap<&str, usize> = shown
        .iter()
        .enumerate()
        .map(|(i, doc)| (doc.id.as_str(), i))
        .collect();
    let mut edge_pairs: Vec<(usize, usize)> = Vec::new();
    let mut edge_seen = BTreeSet::new();
    for (i, doc) in shown.iter().enumerate() {
        for target in vault.links_of(&doc.id).unwrap_or_default() {
            if let Some(&j) = slot.get(target.as_str()) {
                if i != j && edge_seen.insert((i, j)) {
                    edge_pairs.push((i, j));
                }
            }
        }
    }
    let mut unlinked = vec![true; shown.len()];
    for (a, b) in &edge_pairs {
        unlinked[*a] = false;
        unlinked[*b] = false;
    }
    let forces = if session.graph_forces_custom {
        GraphForces {
            link_distance: session.graph_link_distance,
            repel: session.graph_repel,
            centre_pull: session.graph_centre_pull,
        }
    } else {
        GraphForces::default()
    };
    let pos = layout_graph(shown.len(), &edge_pairs, &unlinked, forces);

    let mut types: Vec<(String, String)> = Vec::new();
    let mut nodes = Vec::new();
    for doc in rows {
        let key = doc.object_type.canonical_name().to_string();
        if !types.iter().any(|(k, _)| k == &key) {
            let label = plural.get(&key).cloned().unwrap_or_else(|| {
                let name = doc.object_type.display_name();
                format!("{name}s")
            });
            types.push((key.clone(), label));
        }
        let Some(&i) = slot.get(doc.id.as_str()) else {
            continue;
        };
        let search_ok = needle.is_empty() || doc.title().to_ascii_lowercase().contains(&needle);
        nodes.push(serde_json::json!({
            "id": doc.id,
            "title": doc.title(),
            "type_name": key,
            "dimmed": !search_ok,
            "unlinked": unlinked[i],
            "show_label": opts.graph_show_labels,
            "x": pos[i].0,
            "y": pos[i].1,
        }));
    }
    let edges: Vec<serde_json::Value> = edge_pairs
        .iter()
        .map(|(a, b)| {
            serde_json::json!({
                "source": shown[*a].id,
                "target": shown[*b].id,
                "x1": pos[*a].0,
                "y1": pos[*a].1,
                "x2": pos[*b].0,
                "y2": pos[*b].1,
            })
        })
        .collect();
    let types: Vec<serde_json::Value> = types
        .into_iter()
        .map(|(key, label)| serde_json::json!({ "key": key, "label": label }))
        .collect();
    (
        serde_json::to_string(&nodes).unwrap_or_else(|_| "[]".into()),
        serde_json::to_string(&edges).unwrap_or_else(|_| "[]".into()),
        serde_json::to_string(&types).unwrap_or_else(|_| "[]".into()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    /// CVS.QRY.220.205 — a board card carries its priority colour, assignee and
    /// whether its date has passed.
    #[test]
    fn board_cards_carry_their_details() {
        let dir = tempdir().unwrap();
        let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
        let space = "space-personal-vault";
        let owner = vault
            .create_object_with_id("tasks-owner", space, ObjectType::Task, "Tasks", None)
            .unwrap();
        vault
            .create_object_with_id("late", space, ObjectType::Task, "Pay rent", None)
            .unwrap();
        for (key, kind, value) in [
            ("priority", "select", "High"),
            ("assignee", "text", "Pat Lee"),
            ("due_date", "date", "2020-01-02"),
        ] {
            vault
                .set_object_property("late", key, kind, value, true)
                .unwrap();
        }
        vault
            .save_view(&owner.id, &ViewDef::new("v1", "All", ViewLayout::Kanban))
            .unwrap();
        let mut session = ViewsSession {
            owner_id: owner.id.clone(),
            active_view_id: "v1".into(),
            ..ViewsSession::default()
        };
        refresh_session(&vault, &mut session).unwrap();
        let cards: Vec<serde_json::Value> = serde_json::from_str(&session.cards_json).unwrap();
        let card = cards.iter().find(|c| c["id"] == "late").unwrap();
        assert_eq!(card["assignee"], "PL");
        assert_eq!(card["overdue"], true);
        assert_eq!(card["due_label"], "Jan 2, 2020");
        assert_eq!(card["priority_color"], "red");
    }

    /// CVS.BLK.140.006 — a set's views learn which shown tasks are done, so the
    /// grid, list, gallery, board and calendar day can strike them through.
    #[test]
    fn views_session_lists_done_tasks() {
        let dir = tempdir().unwrap();
        let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
        let owner = vault
            .create_object_with_id(
                "tasks-owner",
                "space-personal-vault",
                ObjectType::Task,
                "Tasks",
                None,
            )
            .unwrap();
        for (id, title) in [("task-done", "Pay rent"), ("task-open", "Call plumber")] {
            vault
                .create_object_with_id(id, "space-personal-vault", ObjectType::Task, title, None)
                .unwrap();
        }
        vault
            .set_object_property("task-done", "done", "checkbox", "true", false)
            .unwrap();
        vault
            .save_view(&owner.id, &ViewDef::new("v1", "All", ViewLayout::Grid))
            .unwrap();
        let mut session = ViewsSession {
            owner_id: owner.id.clone(),
            active_view_id: "v1".into(),
            ..ViewsSession::default()
        };
        refresh_session(&vault, &mut session).unwrap();
        let shown: Vec<&str> = session.row_ids_csv.split(',').collect();
        assert!(
            shown.contains(&"task-done") && shown.contains(&"task-open"),
            "rows were {:?}",
            session.row_ids_csv
        );
        assert_eq!(session.done_ids_csv, "task-done");

        vault
            .set_object_property("task-done", "done", "checkbox", "false", false)
            .unwrap();
        refresh_session(&vault, &mut session).unwrap();
        assert_eq!(session.done_ids_csv, "");
    }

    #[test]
    fn add_rename_duplicate_delete_and_filter_round_trip() {
        let dir = tempdir().unwrap();
        let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
        let owner = vault
            .create_object_with_id(
                "tasks-owner",
                "space-personal-vault",
                ObjectType::Task,
                "Tasks",
                None,
            )
            .unwrap();
        let seed = ViewDef::new("v1", "All", ViewLayout::Grid);
        vault.save_view(&owner.id, &seed).unwrap();
        let mut session = ViewsSession {
            owner_id: owner.id.clone(),
            active_view_id: "v1".into(),
            ..ViewsSession::default()
        };
        apply_views_intent(
            &mut vault,
            &mut session,
            &ViewsIntent::AddView {
                owner_id: owner.id.clone(),
                layout: ViewLayout::List,
                copy_from: Some("v1".into()),
            },
        )
        .unwrap();
        assert_eq!(vault.views_of(&owner.id).unwrap().len(), 2);
        let copy_id = session.active_view_id.clone();
        apply_views_intent(
            &mut vault,
            &mut session,
            &ViewsIntent::RenameView {
                owner_id: owner.id.clone(),
                view_id: copy_id.clone(),
                name: "Renamed".into(),
            },
        )
        .unwrap();
        assert!(vault
            .views_of(&owner.id)
            .unwrap()
            .iter()
            .any(|v| v.id == copy_id && v.name == "Renamed"));
    }
}
