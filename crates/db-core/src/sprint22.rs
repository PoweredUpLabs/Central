//! Sprint 22 — views, filters, and the rest of the property library.
//!
//! Object lists are read through [`VaultManager::query_objects`]. Sprint 9 keeps the
//! first filter, sort, and group controls. Sprint 16 keeps the first property formats.
//! This module does not add formula, rollup, lookup, or Gantt.

use crate::query_collection::QuerySource;
use crate::types::{ObjectDoc, ObjectType, PropertyFormat, PropertyValue, QueryCapability};
use crate::vault::{VaultError, VaultManager};
use chrono::{Datelike, NaiveDate};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

const FILTER_KEY: &str = "s22_filter";
const COLUMNS_KEY: &str = "s22_columns";
const BOARD_KEY: &str = "s22_board";
const GALLERY_KEY: &str = "s22_gallery";
const LIST_STYLE_KEY: &str = "s22_list_style";
const DEFAULTS_KEY: &str = "s22_defaults";
const EDIT_STATE_KEY: &str = "s22_edit_state";
const GROUP_KEY: &str = "s22_group";
const PAGE_GROUPS_KEY: &str = "s22_page_groups";
const COLLECTION_TEMPLATE_KEY: &str = "s22_default_template";
const SELECT_OPTION_KEY: &str = "s22_select_option";
const SOURCE_TYPES: &str = "source_types";
const SOURCE_PROPERTIES: &str = "source_properties";
const RECORD_LIST: &str = "record_list";
use crate::store::side_file::{read_side_file, write_side_file, SideFileKey};

const LIBRARY_FILE: &str = "sprint22-library.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FilterJoin {
    And,
    Or,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ComparisonOp {
    Eq,
    NotEq,
    Gt,
    Lt,
    Gte,
    Lte,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextMatchMode {
    Contains,
    StartsWith,
    Equals,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "rel", rename_all = "snake_case")]
pub enum RelativeDate {
    Yesterday,
    Today,
    ThisWeek,
    DaysAgo { days: u32 },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum FilterClause {
    Comparison {
        property: String,
        op: ComparisonOp,
        value: PropertyValue,
    },
    TextMatch {
        property: String,
        mode: TextMatchMode,
        needle: String,
    },
    Empty {
        property: String,
        is_empty: bool,
    },
    RelativeDate {
        property: String,
        relative: RelativeDate,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FilterGroup {
    pub join: FilterJoin,
    pub children: Vec<FilterNode>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "node", rename_all = "snake_case")]
pub enum FilterNode {
    Clause { clause: FilterClause },
    Group { group: FilterGroup },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DateGrain {
    Day,
    Week,
    Month,
    Year,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DateGroup {
    pub key: String,
    pub objects: Vec<ObjectDoc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TableColumn {
    pub key: String,
    pub shown: bool,
    pub width: i32,
    pub wrap: bool,
    pub date_display: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ColumnSummary {
    pub count: usize,
    pub empty: usize,
    pub sum: f64,
    pub average: f64,
    pub median: f64,
    pub minimum: f64,
    pub maximum: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoardOptions {
    pub hidden: Vec<String>,
    pub colors: BTreeMap<String, String>,
    pub order: BTreeMap<String, Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoardGroup {
    pub key: String,
    pub color: String,
    pub hidden: bool,
    pub titles: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GalleryOptions {
    pub size: String,
    pub cover_property: String,
    pub fit: String,
    pub show_icon: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ViewEditState {
    pub editable: bool,
    pub marked: Vec<String>,
    pub rule: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NamedViewGroup {
    pub name: String,
    pub view_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewGroupRemoval {
    pub name: String,
    pub view_ids: Vec<String>,
    pub removed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ListRowStyle {
    SingleLine,
    TitleAndDescription,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ViewCreateDefaults {
    pub object_type: ObjectType,
    pub template_id: String,
    /// Sprint 57 — pre-fill the new object name, or leave it empty.
    #[serde(default)]
    pub prefill_name: crate::templates_ops::Prefill,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BesideList {
    pub list_visible: bool,
    pub open_title: String,
    pub rows: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PropertyConstraint {
    pub key: String,
    pub default_value: Option<PropertyValue>,
    pub max_values: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LimitedWrite {
    Stored(Vec<String>),
    Rejected {
        max: usize,
        attempted: usize,
        stored: Vec<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemberProperty {
    pub stored: Vec<String>,
    pub departed: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LinkPicker {
    pub types: Vec<ObjectType>,
    pub condition: FilterGroup,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NumberBar {
    pub value: f64,
    pub maximum: f64,
    pub ratio: f64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollapsedMulti {
    pub shown: String,
    pub count: usize,
    pub extras: Vec<String>,
    pub stored: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeRecordList {
    pub object_type: ObjectType,
    pub list_key: String,
    pub query_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct LibraryFile {
    constraints: BTreeMap<String, PropertyConstraint>,
    link_pickers: BTreeMap<String, LinkPicker>,
    number_max: BTreeMap<String, f64>,
}

impl FilterGroup {
    pub fn label(&self) -> String {
        let join = match self.join {
            FilterJoin::And => "and",
            FilterJoin::Or => "or",
        };
        let children = self
            .children
            .iter()
            .map(FilterNode::label)
            .collect::<Vec<_>>()
            .join(",");
        format!("{join}({children})")
    }
}

impl FilterNode {
    pub fn label(&self) -> String {
        match self {
            Self::Clause { clause } => clause.label(),
            Self::Group { group } => group.label(),
        }
    }
}

impl FilterClause {
    pub fn label(&self) -> String {
        match self {
            Self::Comparison {
                property,
                op,
                value,
            } => format!("cmp:{property}{}{}", op.symbol(), value_label(value)),
            Self::TextMatch {
                property,
                mode,
                needle,
            } => format!("text:{property}{}{needle}", mode.symbol()),
            Self::Empty { property, is_empty } => {
                if *is_empty {
                    format!("empty:{property}")
                } else {
                    format!("filled:{property}")
                }
            }
            Self::RelativeDate { property, relative } => {
                format!("rel:{property}:{}", relative.label())
            }
        }
    }
}

impl ComparisonOp {
    fn symbol(self) -> &'static str {
        match self {
            Self::Eq => "=",
            Self::NotEq => "!=",
            Self::Gt => ">",
            Self::Lt => "<",
            Self::Gte => ">=",
            Self::Lte => "<=",
        }
    }
}

impl TextMatchMode {
    fn symbol(self) -> &'static str {
        match self {
            Self::Contains => "~",
            Self::StartsWith => "^",
            Self::Equals => "=",
        }
    }
}

impl RelativeDate {
    fn label(&self) -> String {
        match self {
            Self::Yesterday => "yesterday".to_string(),
            Self::Today => "today".to_string(),
            Self::ThisWeek => "this_week".to_string(),
            Self::DaysAgo { days } => format!("days_ago:{days}"),
        }
    }
}

impl DateGrain {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Day => "day",
            Self::Week => "week",
            Self::Month => "month",
            Self::Year => "year",
        }
    }
}

impl DateGroup {
    pub fn titles(&self) -> Vec<String> {
        self.objects
            .iter()
            .map(|doc| doc.title().to_string())
            .collect()
    }
}

impl ColumnSummary {
    pub fn label(&self) -> String {
        format!(
            "count:{}|empty:{}|sum:{}|average:{}|median:{}|minimum:{}|maximum:{}",
            self.count,
            self.empty,
            format_number(self.sum),
            format_number(self.average),
            format_number(self.median),
            format_number(self.minimum),
            format_number(self.maximum)
        )
    }
}

impl ViewEditState {
    pub fn label(&self) -> String {
        let flag = if self.editable { "1" } else { "0" };
        format!(
            "editable:{flag}|marked:{}|rule:{}",
            self.marked.join(","),
            self.rule
        )
    }
}

impl CollapsedMulti {
    pub fn label(&self) -> String {
        format!(
            "{}|count:{}|extras:{}",
            self.shown,
            self.count,
            self.extras.join(",")
        )
    }
}

impl NumberBar {
    pub fn label(&self) -> String {
        format!(
            "{}/{}:{}",
            format_number(self.value),
            format_number(self.maximum),
            format_ratio(self.ratio)
        )
    }
}

pub fn titles_of(docs: &[ObjectDoc]) -> Vec<String> {
    docs.iter().map(|doc| doc.title().to_string()).collect()
}

pub fn joined_titles(docs: &[ObjectDoc]) -> String {
    titles_of(docs).join(",")
}

/// A view stays editable when a named property is gone. Each missing name is marked.
pub fn mark_missing_properties(named: &[String], present: &[String]) -> ViewEditState {
    let present_set: BTreeSet<&str> = present.iter().map(String::as_str).collect();
    let mut marked: Vec<String> = named
        .iter()
        .filter(|key| !present_set.contains(key.as_str()))
        .cloned()
        .collect();
    marked.sort();
    marked.dedup();
    ViewEditState {
        editable: true,
        marked,
        rule: "marked".to_string(),
    }
}

/// A view group keeps at least one view. Removing the last view is refused.
pub fn remove_view_from_group(group: &NamedViewGroup, view_id: &str) -> ViewGroupRemoval {
    let contains = group.view_ids.iter().any(|id| id == view_id);
    if !contains || group.view_ids.len() <= 1 {
        return ViewGroupRemoval {
            name: group.name.clone(),
            view_ids: group.view_ids.clone(),
            removed: false,
        };
    }
    ViewGroupRemoval {
        name: group.name.clone(),
        view_ids: group
            .view_ids
            .iter()
            .filter(|id| id.as_str() != view_id)
            .cloned()
            .collect(),
        removed: true,
    }
}

pub fn apply_filter(docs: &[ObjectDoc], filter: &FilterGroup, now_millis: i64) -> Vec<ObjectDoc> {
    let mut matched: Vec<ObjectDoc> = docs
        .iter()
        .filter(|doc| eval_group(doc, filter, now_millis))
        .cloned()
        .collect();
    sort_docs(&mut matched);
    matched
}

pub fn group_docs_by_date(docs: &[ObjectDoc], property: &str, grain: DateGrain) -> Vec<DateGroup> {
    let mut buckets: BTreeMap<String, Vec<ObjectDoc>> = BTreeMap::new();
    for doc in docs {
        let Some(date) = prop(doc, property).and_then(property_date) else {
            continue;
        };
        buckets
            .entry(grain_key(date, grain))
            .or_default()
            .push(doc.clone());
    }
    buckets
        .into_iter()
        .map(|(key, mut objects)| {
            sort_docs(&mut objects);
            DateGroup { key, objects }
        })
        .collect()
}

pub fn date_report(docs: &[ObjectDoc], property: &str) -> String {
    [
        DateGrain::Day,
        DateGrain::Week,
        DateGrain::Month,
        DateGrain::Year,
    ]
    .into_iter()
    .map(|grain| grain_label(grain, &group_docs_by_date(docs, property, grain)))
    .collect::<Vec<_>>()
    .join("|")
}

pub fn grain_label(grain: DateGrain, groups: &[DateGroup]) -> String {
    let body = groups
        .iter()
        .map(|group| format!("{}={}", group.key, group.titles().join(",")))
        .collect::<Vec<_>>()
        .join(";");
    format!("{}:{body}", grain.as_str())
}

pub fn column_label(columns: &[TableColumn], sample_millis: Option<i64>) -> String {
    columns
        .iter()
        .map(|column| {
            let shown = if column.shown { "shown" } else { "hidden" };
            let wrap = if column.wrap { "wrap" } else { "plain" };
            let display = if column.date_display.is_empty() {
                "-".to_string()
            } else {
                column.date_display.clone()
            };
            let rendered = match (sample_millis, column.date_display.as_str()) {
                (Some(millis), display) if !display.is_empty() && display != "-" => {
                    format!(":{}", format_column_date(millis, display))
                }
                _ => String::new(),
            };
            format!(
                "{}:{shown}:{}:{wrap}:{display}{rendered}",
                column.key, column.width
            )
        })
        .collect::<Vec<_>>()
        .join("|")
}

pub fn format_column_date(millis: i64, display: &str) -> String {
    let Some(date) = date_from_millis(millis) else {
        return millis.to_string();
    };
    match display {
        "iso" => date.format("%Y-%m-%d").to_string(),
        "month_day" => date.format("%m-%d").to_string(),
        "year" => date.format("%Y").to_string(),
        _ => millis.to_string(),
    }
}

pub fn summarize_column(docs: &[ObjectDoc], property: &str) -> ColumnSummary {
    let mut numbers = Vec::new();
    let mut empty = 0usize;
    for doc in docs {
        if is_empty_value(prop(doc, property)) {
            empty += 1;
            continue;
        }
        if let Some(number) = prop(doc, property).and_then(PropertyValue::as_number) {
            numbers.push(number);
        }
    }
    let count = docs.len().saturating_sub(empty);
    let sum = numbers.iter().copied().sum::<f64>();
    let average = if numbers.is_empty() {
        0.0
    } else {
        sum / numbers.len() as f64
    };
    let median = median(&numbers);
    let minimum = numbers.iter().copied().fold(f64::INFINITY, f64::min);
    let maximum = numbers.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    ColumnSummary {
        count,
        empty,
        sum,
        average,
        median,
        minimum: if numbers.is_empty() { 0.0 } else { minimum },
        maximum: if numbers.is_empty() { 0.0 } else { maximum },
    }
}

pub fn arrange_board(
    docs: &[ObjectDoc],
    property: &str,
    options: &BoardOptions,
) -> Vec<BoardGroup> {
    let mut buckets: BTreeMap<String, Vec<&ObjectDoc>> = BTreeMap::new();
    for doc in docs {
        let key = prop(doc, property)
            .and_then(PropertyValue::as_text)
            .unwrap_or("Uncategorized")
            .to_string();
        buckets.entry(key).or_default().push(doc);
    }
    buckets
        .into_iter()
        .map(|(key, mut rows)| {
            let order = options.order.get(&key);
            rows.sort_by(|left, right| {
                let left_at = order
                    .and_then(|ids| ids.iter().position(|id| id == &left.id))
                    .unwrap_or(usize::MAX);
                let right_at = order
                    .and_then(|ids| ids.iter().position(|id| id == &right.id))
                    .unwrap_or(usize::MAX);
                left_at
                    .cmp(&right_at)
                    .then(left.title().cmp(right.title()))
                    .then(left.id.cmp(&right.id))
            });
            BoardGroup {
                color: options
                    .colors
                    .get(&key)
                    .cloned()
                    .unwrap_or_else(|| "slate".to_string()),
                hidden: options.hidden.iter().any(|name| name == &key),
                titles: rows.iter().map(|doc| doc.title().to_string()).collect(),
                key,
            }
        })
        .collect()
}

pub fn board_label(groups: &[BoardGroup]) -> String {
    let hidden = groups
        .iter()
        .filter(|group| group.hidden)
        .map(|group| group.key.as_str())
        .collect::<Vec<_>>()
        .join(",");
    let visible = groups
        .iter()
        .filter(|group| !group.hidden)
        .map(|group| format!("{}:{}:{}", group.key, group.color, group.titles.join(",")))
        .collect::<Vec<_>>()
        .join("|");
    format!("hidden:{hidden}|{visible}")
}

pub fn normalize_gallery(options: GalleryOptions) -> GalleryOptions {
    let size = match options.size.as_str() {
        "small" | "large" => options.size,
        _ => "medium".to_string(),
    };
    let fit = if options.fit == "fill" {
        "fill".to_string()
    } else {
        "fit".to_string()
    };
    GalleryOptions {
        size,
        cover_property: options.cover_property,
        fit,
        show_icon: options.show_icon,
    }
}

pub fn gallery_label(docs: &[ObjectDoc], options: &GalleryOptions) -> String {
    let mut rows = docs.to_vec();
    sort_docs(&mut rows);
    let cards = rows
        .iter()
        .map(|doc| {
            let cover = prop(doc, &options.cover_property)
                .and_then(PropertyValue::as_text)
                .unwrap_or("");
            format!("{}={cover}", doc.title())
        })
        .collect::<Vec<_>>()
        .join(",");
    let icon = if options.show_icon { "1" } else { "0" };
    format!(
        "{}|{}|{}|icon:{icon}|{cards}",
        options.size, options.cover_property, options.fit
    )
}

pub fn list_row_label(doc: &ObjectDoc, style: ListRowStyle) -> String {
    let title = doc.title();
    let description = prop(doc, "description")
        .and_then(PropertyValue::as_text)
        .unwrap_or("");
    match style {
        ListRowStyle::SingleLine => format!("single:{title}"),
        ListRowStyle::TitleAndDescription => format!("title_description:{title}/{description}"),
    }
}

pub fn number_bar(value: f64, maximum: f64) -> NumberBar {
    let ratio = if !value.is_finite() || !maximum.is_finite() || maximum <= 0.0 {
        0.0
    } else {
        (value / maximum).clamp(0.0, 1.0)
    };
    NumberBar {
        value,
        maximum,
        ratio,
    }
}

pub fn text_body_token(format: &PropertyFormat) -> Option<&'static str> {
    match format {
        PropertyFormat::ShortText => Some("short_text"),
        PropertyFormat::LongText => Some("long_text"),
        PropertyFormat::Markdown => Some("markdown"),
        PropertyFormat::Text
        | PropertyFormat::Number
        | PropertyFormat::Select
        | PropertyFormat::MultiSelect
        | PropertyFormat::Date
        | PropertyFormat::FilesMedia
        | PropertyFormat::Checkbox
        | PropertyFormat::Url
        | PropertyFormat::Email
        | PropertyFormat::Phone
        | PropertyFormat::Objects => None,
    }
}

pub fn collapsed_from_doc(doc: &ObjectDoc, key: &str) -> Option<CollapsedMulti> {
    let marker = single_row_key(key);
    if !matches!(prop(doc, &marker), Some(PropertyValue::Boolean(true))) {
        return None;
    }
    let stored = match prop(doc, key) {
        Some(PropertyValue::MultiSelect(values)) => values.clone(),
        Some(PropertyValue::Select(value) | PropertyValue::Text(value)) if !value.is_empty() => {
            vec![value.clone()]
        }
        _ => Vec::new(),
    };
    let shown = stored.first().cloned()?;
    Some(CollapsedMulti {
        extras: stored.iter().skip(1).cloned().collect(),
        count: stored.len(),
        shown,
        stored,
    })
}

impl VaultManager {
    pub fn filter_objects(
        &self,
        space_id: &str,
        object_type: Option<&ObjectType>,
        filter: &FilterGroup,
        now_millis: i64,
        capability: Option<&QueryCapability>,
    ) -> Result<Vec<ObjectDoc>, VaultError> {
        let docs = self.query_objects(space_id, object_type, &[], capability)?;
        Ok(apply_filter(&docs, filter, now_millis))
    }

    pub fn save_view_filter(&self, view_id: &str, filter: &FilterGroup) -> Result<(), VaultError> {
        let _doc = require_view(self, view_id)?;
        // Sprint 39: also store as FilterTree on the view object.
        let mut views = self.views_of(view_id).unwrap_or_default();
        if let Some(existing) = views.iter_mut().find(|v| v.id == view_id) {
            existing.filter = crate::model::view::filter_group_to_tree(filter);
            let _ = self.save_view(view_id, existing);
        } else {
            let mut def = crate::model::view::ViewDef::new(
                view_id,
                view_id,
                crate::model::view::ViewLayout::Grid,
            );
            def.filter = crate::model::view::filter_group_to_tree(filter);
            let _ = self.save_view(view_id, &def);
        }
        save_json(self, view_id, FILTER_KEY, filter)?;
        Ok(())
    }

    pub fn load_view_filter(&self, view_id: &str) -> Result<FilterGroup, VaultError> {
        if let Ok(views) = self.views_of(view_id) {
            if let Some(view) = views.into_iter().find(|v| v.id == view_id) {
                return Ok(crate::model::view::filter_tree_to_group(&view.filter));
            }
            if let Some(view) = self.views_of(view_id)?.into_iter().next() {
                return Ok(crate::model::view::filter_tree_to_group(&view.filter));
            }
        }
        let doc = require_view(self, view_id)?;
        load_json(&doc, FILTER_KEY)?.ok_or_else(|| VaultError::ObjectNotFound(view_id.to_string()))
    }

    pub fn save_table_columns(
        &self,
        view_id: &str,
        columns: &[TableColumn],
    ) -> Result<(), VaultError> {
        let _doc = require_view(self, view_id)?;
        save_json(self, view_id, COLUMNS_KEY, &columns)?;
        Ok(())
    }

    pub fn table_columns(&self, view_id: &str) -> Result<Vec<TableColumn>, VaultError> {
        let doc = require_view(self, view_id)?;
        Ok(load_json(&doc, COLUMNS_KEY)?.unwrap_or_default())
    }

    pub fn set_property_on_selected(
        &self,
        object_ids: &[String],
        key: &str,
        value: PropertyValue,
    ) -> Result<(), VaultError> {
        for object_id in object_ids {
            self.set_typed_property(object_id, key, value.clone(), true)?;
        }
        Ok(())
    }

    pub fn save_board(&self, view_id: &str, options: &BoardOptions) -> Result<(), VaultError> {
        let _doc = require_view(self, view_id)?;
        save_json(self, view_id, BOARD_KEY, options)?;
        Ok(())
    }

    pub fn load_board(&self, view_id: &str) -> Result<BoardOptions, VaultError> {
        let doc = require_view(self, view_id)?;
        load_json(&doc, BOARD_KEY)?.ok_or_else(|| VaultError::ObjectNotFound(view_id.to_string()))
    }

    pub fn save_gallery(&self, view_id: &str, options: &GalleryOptions) -> Result<(), VaultError> {
        let _doc = require_view(self, view_id)?;
        save_json(
            self,
            view_id,
            GALLERY_KEY,
            &normalize_gallery(options.clone()),
        )?;
        Ok(())
    }

    pub fn load_gallery(&self, view_id: &str) -> Result<GalleryOptions, VaultError> {
        let doc = require_view(self, view_id)?;
        load_json(&doc, GALLERY_KEY)?.ok_or_else(|| VaultError::ObjectNotFound(view_id.to_string()))
    }

    pub fn mark_view_against_library(
        &self,
        view_id: &str,
        named: &[String],
    ) -> Result<ViewEditState, VaultError> {
        let view = require_view(self, view_id)?;
        let present = self
            .list_library_properties(&view.space_id, false)?
            .into_iter()
            .map(|row| row.key)
            .collect::<Vec<_>>();
        let state = mark_missing_properties(named, &present);
        save_json(self, view_id, EDIT_STATE_KEY, &state)?;
        Ok(state)
    }

    pub fn load_view_edit_state(&self, view_id: &str) -> Result<ViewEditState, VaultError> {
        let doc = require_view(self, view_id)?;
        let mut state: ViewEditState = load_json(&doc, EDIT_STATE_KEY)?
            .ok_or_else(|| VaultError::ObjectNotFound(view_id.to_string()))?;
        state.editable = true;
        state.rule = "marked".to_string();
        Ok(state)
    }

    pub fn save_named_view_group(
        &self,
        host_id: &str,
        group: &NamedViewGroup,
    ) -> Result<(), VaultError> {
        if group.view_ids.is_empty() || group.name.trim().is_empty() {
            return Err(VaultError::ObjectNotFound(
                "a view group keeps at least one view".into(),
            ));
        }
        save_json(self, host_id, GROUP_KEY, group)?;
        Ok(())
    }

    pub fn load_named_view_group(&self, host_id: &str) -> Result<NamedViewGroup, VaultError> {
        let doc = require_doc(self, host_id)?;
        load_json(&doc, GROUP_KEY)?.ok_or_else(|| VaultError::ObjectNotFound(host_id.to_string()))
    }

    pub fn save_list_style(&self, view_id: &str, style: ListRowStyle) -> Result<(), VaultError> {
        let _doc = require_view(self, view_id)?;
        save_json(self, view_id, LIST_STYLE_KEY, &style)?;
        Ok(())
    }

    pub fn list_style(&self, view_id: &str) -> Result<ListRowStyle, VaultError> {
        let doc = require_view(self, view_id)?;
        Ok(load_json(&doc, LIST_STYLE_KEY)?.unwrap_or(ListRowStyle::SingleLine))
    }

    pub fn save_view_defaults(
        &self,
        view_id: &str,
        defaults: &ViewCreateDefaults,
    ) -> Result<(), VaultError> {
        let _doc = require_view(self, view_id)?;
        save_json(self, view_id, DEFAULTS_KEY, defaults)?;
        Ok(())
    }

    pub fn view_defaults(&self, view_id: &str) -> Result<ViewCreateDefaults, VaultError> {
        let doc = require_view(self, view_id)?;
        load_json(&doc, DEFAULTS_KEY)?
            .ok_or_else(|| VaultError::ObjectNotFound(view_id.to_string()))
    }

    pub fn create_row_in_view(
        &self,
        view_id: &str,
        title: &str,
        capability: Option<&QueryCapability>,
    ) -> Result<ObjectDoc, VaultError> {
        let view = require_view(self, view_id)?;
        let defaults = self.view_defaults(view_id)?;
        let title_for_create = match defaults.prefill_name {
            crate::templates_ops::Prefill::Empty => "",
            crate::templates_ops::Prefill::Prefill => title,
        };
        let created = if defaults.template_id.trim().is_empty() {
            if title_for_create.is_empty() {
                let created =
                    self.create_object(&view.space_id, defaults.object_type.clone(), "New", None)?;
                self.update_object_title(&created.id, "")?
            } else {
                self.create_object(
                    &view.space_id,
                    defaults.object_type.clone(),
                    title_for_create,
                    None,
                )?
            }
        } else {
            let created = self.create_object_from_type_template(
                &view.space_id,
                &defaults.template_id,
                if title_for_create.is_empty() {
                    None
                } else {
                    Some(title_for_create)
                },
            )?;
            if created.object_type != defaults.object_type {
                return Err(VaultError::ObjectNotFound(
                    "view default type does not match the template".into(),
                ));
            }
            if matches!(defaults.prefill_name, crate::templates_ops::Prefill::Empty) {
                self.update_object_title(&created.id, "")?
            } else {
                created
            }
        };
        let visible =
            self.query_objects(&view.space_id, Some(&created.object_type), &[], capability)?;
        if !visible.iter().any(|doc| doc.id == created.id) {
            return Err(VaultError::ObjectNotFound(created.id));
        }
        Ok(created)
    }

    pub fn open_row_beside_list(
        &self,
        space_id: &str,
        list_type: Option<&ObjectType>,
        object_id: &str,
        capability: Option<&QueryCapability>,
    ) -> Result<BesideList, VaultError> {
        let rows = self.query_objects(space_id, list_type, &[], capability)?;
        let open_title = rows
            .iter()
            .find(|doc| doc.id == object_id)
            .map(|doc| doc.title().to_string())
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))?;
        let mut titles = titles_of(&rows);
        titles.sort();
        Ok(BesideList {
            list_visible: true,
            open_title,
            rows: titles,
        })
    }

    pub fn place_collection_member(
        &self,
        collection_id: &str,
        object_id: &str,
        index: usize,
        capability: Option<&QueryCapability>,
    ) -> Result<Vec<ObjectDoc>, VaultError> {
        let current = self.collection_members(collection_id, capability)?;
        let mut ids: Vec<String> = current.into_iter().map(|doc| doc.id).collect();
        ids.retain(|id| id != object_id);
        let index = index.min(ids.len());
        ids.insert(index, object_id.to_string());
        self.set_collection_order(collection_id, &ids)?;
        self.collection_members(collection_id, capability)
    }

    pub fn update_query_watch(
        &self,
        query_id: &str,
        source: &QuerySource,
        capability: Option<&QueryCapability>,
    ) -> Result<crate::query_collection::QueryEvaluation, VaultError> {
        let doc = require_doc(self, query_id)?;
        if doc.object_type != ObjectType::Query {
            return Err(VaultError::ObjectNotFound(format!(
                "{query_id} is not a query"
            )));
        }
        self.set_typed_property(
            query_id,
            SOURCE_TYPES,
            PropertyValue::Text(serde_json::to_string(&source.types)?),
            true,
        )?;
        self.set_typed_property(
            query_id,
            SOURCE_PROPERTIES,
            PropertyValue::MultiSelect(dedupe(source.properties.clone())),
            true,
        )?;
        self.evaluate_query_object(query_id, capability)
    }

    pub fn open_calendar_day(
        &self,
        query_id: &str,
        date_property: &str,
        day: &str,
        capability: Option<&QueryCapability>,
    ) -> Result<Vec<ObjectDoc>, VaultError> {
        let groups = self.calendar_view(query_id, date_property, capability)?;
        Ok(groups
            .into_iter()
            .find(|group| group.day == day)
            .map(|group| group.objects)
            .unwrap_or_default())
    }

    pub fn save_page_view_groups(
        &self,
        page_id: &str,
        groups: &[NamedViewGroup],
    ) -> Result<(), VaultError> {
        let page = require_doc(self, page_id)?;
        if page.object_type != ObjectType::Page {
            return Err(VaultError::ObjectNotFound(format!(
                "{page_id} is not a page"
            )));
        }
        if groups
            .iter()
            .any(|group| group.view_ids.is_empty() || group.name.trim().is_empty())
        {
            return Err(VaultError::ObjectNotFound(
                "a view group keeps at least one view".into(),
            ));
        }
        save_json(self, page_id, PAGE_GROUPS_KEY, &groups)?;
        Ok(())
    }

    pub fn page_view_groups(&self, page_id: &str) -> Result<Vec<NamedViewGroup>, VaultError> {
        let page = require_doc(self, page_id)?;
        Ok(load_json(&page, PAGE_GROUPS_KEY)?.unwrap_or_default())
    }

    pub fn page_view_group_label(
        &self,
        page_id: &str,
        capability: Option<&QueryCapability>,
    ) -> Result<String, VaultError> {
        let page = require_doc(self, page_id)?;
        let groups = self.page_view_groups(page_id)?;
        let views = self.query_objects(&page.space_id, Some(&ObjectType::View), &[], capability)?;
        let titles: BTreeMap<String, String> = views
            .into_iter()
            .map(|doc| (doc.id.clone(), doc.title().to_string()))
            .collect();
        let label = groups
            .iter()
            .map(|group| {
                let names = group
                    .view_ids
                    .iter()
                    .map(|id| titles.get(id).cloned().unwrap_or_else(|| id.clone()))
                    .collect::<Vec<_>>()
                    .join(",");
                format!("{}:{names}", group.name)
            })
            .collect::<Vec<_>>()
            .join("|");
        Ok(label)
    }

    pub fn set_collection_default_template(
        &self,
        collection_id: &str,
        template_id: &str,
    ) -> Result<(), VaultError> {
        let doc = require_doc(self, collection_id)?;
        if doc.object_type != ObjectType::Collection {
            return Err(VaultError::ObjectNotFound(format!(
                "{collection_id} is not a collection"
            )));
        }
        self.set_typed_property(
            collection_id,
            COLLECTION_TEMPLATE_KEY,
            PropertyValue::Text(template_id.to_string()),
            true,
        )?;
        Ok(())
    }

    pub fn collection_default_template(&self, collection_id: &str) -> Result<String, VaultError> {
        let doc = require_doc(self, collection_id)?;
        text_of(&doc, COLLECTION_TEMPLATE_KEY)
            .map(str::to_string)
            .ok_or_else(|| VaultError::ObjectNotFound(collection_id.to_string()))
    }

    pub fn create_row_in_collection(
        &self,
        collection_id: &str,
        title: &str,
        capability: Option<&QueryCapability>,
    ) -> Result<ObjectDoc, VaultError> {
        let collection = require_doc(self, collection_id)?;
        let template_id = self.collection_default_template(collection_id)?;
        let created =
            self.create_object_from_type_template(&collection.space_id, &template_id, Some(title))?;
        self.place_collection_member(collection_id, &created.id, usize::MAX, capability)?;
        Ok(created)
    }

    pub fn open_select_option(
        &self,
        space_id: &str,
        property_key: &str,
        option_name: &str,
        capability: Option<&QueryCapability>,
    ) -> Result<ObjectDoc, VaultError> {
        let marker = format!("{property_key}:{option_name}");
        let docs = self.query_objects(space_id, None, &[], capability)?;
        if let Some(found) = docs
            .into_iter()
            .find(|doc| text_of(doc, SELECT_OPTION_KEY) == Some(marker.as_str()))
        {
            return Ok(found);
        }
        let created = self.create_object(space_id, ObjectType::Page, option_name, None)?;
        self.set_typed_property(
            &created.id,
            SELECT_OPTION_KEY,
            PropertyValue::Text(marker),
            true,
        )
    }

    pub fn set_property_constraint(
        &self,
        space_id: &str,
        constraint: &PropertyConstraint,
    ) -> Result<(), VaultError> {
        let mut file = read_library(self.side_key().as_ref(), self.data_dir())?;
        file.constraints
            .insert(library_key(space_id, &constraint.key), constraint.clone());
        write_library(self.side_key().as_ref(), self.data_dir(), &file)
    }

    pub fn property_constraint(
        &self,
        space_id: &str,
        key: &str,
    ) -> Result<Option<PropertyConstraint>, VaultError> {
        let file = read_library(self.side_key().as_ref(), self.data_dir())?;
        Ok(file.constraints.get(&library_key(space_id, key)).cloned())
    }

    pub fn apply_property_defaults(&self, object_id: &str) -> Result<ObjectDoc, VaultError> {
        let mut doc = require_doc(self, object_id)?;
        let file = read_library(self.side_key().as_ref(), self.data_dir())?;
        let prefix = format!("{}\u{1}", doc.space_id);
        let mut changed = false;
        for (map_key, constraint) in &file.constraints {
            if !map_key.starts_with(&prefix) {
                continue;
            }
            let Some(default) = &constraint.default_value else {
                continue;
            };
            if doc.public_properties.contains_key(&constraint.key)
                || doc.private_properties.contains_key(&constraint.key)
            {
                continue;
            }
            doc.public_properties
                .insert(constraint.key.clone(), default.clone());
            changed = true;
        }
        if changed {
            self.sign_and_persist_doc(&mut doc)?;
        }
        Ok(doc)
    }

    pub fn write_limited_multi(
        &self,
        object_id: &str,
        key: &str,
        values: &[String],
    ) -> Result<LimitedWrite, VaultError> {
        let doc = require_doc(self, object_id)?;
        let stored = match prop(&doc, key) {
            Some(PropertyValue::MultiSelect(current)) => current.clone(),
            _ => Vec::new(),
        };
        let max = self
            .property_constraint(&doc.space_id, key)?
            .and_then(|constraint| constraint.max_values);
        if let Some(max) = max {
            if values.len() > max {
                return Ok(LimitedWrite::Rejected {
                    max,
                    attempted: values.len(),
                    stored,
                });
            }
        }
        let values = dedupe(values.to_vec());
        self.set_typed_property(
            object_id,
            key,
            PropertyValue::MultiSelect(values.clone()),
            true,
        )?;
        Ok(LimitedWrite::Stored(values))
    }

    pub fn set_member_idents(
        &self,
        object_id: &str,
        key: &str,
        idents: &[String],
    ) -> Result<ObjectDoc, VaultError> {
        self.set_typed_property(
            object_id,
            key,
            PropertyValue::MultiSelect(dedupe(idents.to_vec())),
            true,
        )
    }

    pub fn read_member_idents(
        &self,
        object_id: &str,
        key: &str,
        current_members: &[String],
    ) -> Result<MemberProperty, VaultError> {
        let doc = require_doc(self, object_id)?;
        let stored = match prop(&doc, key) {
            Some(PropertyValue::MultiSelect(values)) => values.clone(),
            _ => Vec::new(),
        };
        let current: BTreeSet<&str> = current_members.iter().map(String::as_str).collect();
        let departed = stored
            .iter()
            .filter(|ident| !current.contains(ident.as_str()))
            .cloned()
            .collect();
        Ok(MemberProperty { stored, departed })
    }

    pub fn save_link_picker(
        &self,
        space_id: &str,
        property_key: &str,
        picker: &LinkPicker,
    ) -> Result<(), VaultError> {
        let mut file = read_library(self.side_key().as_ref(), self.data_dir())?;
        file.link_pickers
            .insert(library_key(space_id, property_key), picker.clone());
        write_library(self.side_key().as_ref(), self.data_dir(), &file)
    }

    pub fn link_picker_candidates(
        &self,
        space_id: &str,
        property_key: &str,
        now_millis: i64,
        capability: Option<&QueryCapability>,
    ) -> Result<Vec<ObjectDoc>, VaultError> {
        let file = read_library(self.side_key().as_ref(), self.data_dir())?;
        let picker = file
            .link_pickers
            .get(&library_key(space_id, property_key))
            .cloned()
            .ok_or_else(|| VaultError::ObjectNotFound(property_key.to_string()))?;
        let mut matched = Vec::new();
        let mut seen = BTreeSet::new();
        let types = if picker.types.is_empty() {
            vec![None]
        } else {
            picker.types.iter().map(Some).collect::<Vec<_>>()
        };
        for object_type in types {
            let docs = self.query_objects(space_id, object_type, &[], capability)?;
            for doc in apply_filter(&docs, &picker.condition, now_millis) {
                if seen.insert(doc.id.clone()) {
                    matched.push(doc);
                }
            }
        }
        sort_docs(&mut matched);
        Ok(matched)
    }

    pub fn set_number_bar_max(
        &self,
        space_id: &str,
        property_key: &str,
        maximum: f64,
    ) -> Result<(), VaultError> {
        let mut file = read_library(self.side_key().as_ref(), self.data_dir())?;
        file.number_max
            .insert(library_key(space_id, property_key), maximum);
        write_library(self.side_key().as_ref(), self.data_dir(), &file)
    }

    pub fn number_bar_for(
        &self,
        space_id: &str,
        property_key: &str,
        value: f64,
    ) -> Result<NumberBar, VaultError> {
        let file = read_library(self.side_key().as_ref(), self.data_dir())?;
        let maximum = file
            .number_max
            .get(&library_key(space_id, property_key))
            .copied()
            .ok_or_else(|| VaultError::ObjectNotFound(property_key.to_string()))?;
        Ok(number_bar(value, maximum))
    }

    /// Sets the row back to one shown value. Stored extras stay on the property.
    pub fn collapse_multi_value(
        &self,
        object_id: &str,
        key: &str,
        shown: &str,
    ) -> Result<CollapsedMulti, VaultError> {
        let doc = require_doc(self, object_id)?;
        let mut stored = match prop(&doc, key) {
            Some(PropertyValue::MultiSelect(values)) => values.clone(),
            Some(PropertyValue::Select(value) | PropertyValue::Text(value))
                if !value.is_empty() =>
            {
                vec![value.clone()]
            }
            _ => Vec::new(),
        };
        stored.retain(|value| value != shown);
        stored.insert(0, shown.to_string());
        stored = dedupe(stored);
        self.set_typed_property(object_id, key, PropertyValue::MultiSelect(stored), true)?;
        let updated = self.set_typed_property(
            object_id,
            &single_row_key(key),
            PropertyValue::Boolean(true),
            true,
        )?;
        collapsed_from_doc(&updated, key)
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))
    }

    pub fn declare_type_record_list(
        &self,
        space_id: &str,
        object_type: &ObjectType,
        list_key: &str,
    ) -> Result<TypeRecordList, VaultError> {
        let list_key = list_key.trim();
        if list_key.is_empty() {
            return Err(VaultError::ObjectNotFound(
                "record list key is empty".into(),
            ));
        }
        let source = QuerySource {
            types: vec![object_type.clone()],
            properties: vec![list_key.to_string()],
        };
        let title = format!("{} {list_key}", object_type.display_name());
        let query = self.create_query_object(space_id, &title, &source)?;
        self.set_typed_property(
            &query.id,
            RECORD_LIST,
            PropertyValue::Text(list_key.to_string()),
            true,
        )?;
        Ok(TypeRecordList {
            object_type: object_type.clone(),
            list_key: list_key.to_string(),
            query_id: query.id,
        })
    }

    pub fn append_type_record(
        &self,
        parent_id: &str,
        list_key: &str,
        title: &str,
    ) -> Result<ObjectDoc, VaultError> {
        let parent = require_doc(self, parent_id)?;
        let record = self.create_object(&parent.space_id, ObjectType::Note, title, None)?;
        self.set_typed_property(
            &record.id,
            "record_parent",
            PropertyValue::Object(parent.id.clone()),
            true,
        )?;
        let record = self.set_typed_property(
            &record.id,
            RECORD_LIST,
            PropertyValue::Text(list_key.to_string()),
            true,
        )?;
        let mut ids = match prop(&parent, list_key) {
            Some(PropertyValue::MultiSelect(values)) => values.clone(),
            _ => Vec::new(),
        };
        ids.push(record.id.clone());
        self.set_typed_property(
            parent_id,
            list_key,
            PropertyValue::MultiSelect(dedupe(ids)),
            true,
        )?;
        Ok(record)
    }

    pub fn read_type_record_list(
        &self,
        query_id: &str,
        capability: Option<&QueryCapability>,
    ) -> Result<Vec<ObjectDoc>, VaultError> {
        let query = require_doc(self, query_id)?;
        if query.object_type != ObjectType::Query {
            return Err(VaultError::ObjectNotFound(format!(
                "{query_id} is not a query"
            )));
        }
        let list_key = text_of(&query, RECORD_LIST)
            .ok_or_else(|| VaultError::ObjectNotFound(format!("{query_id} has no record list")))?
            .to_string();
        let types: Vec<ObjectType> = match text_of(&query, SOURCE_TYPES) {
            Some(raw) if !raw.is_empty() => serde_json::from_str(raw)?,
            _ => Vec::new(),
        };
        let mut parents = Vec::new();
        let mut seen_parents = BTreeSet::new();
        for object_type in &types {
            for row in self.query_objects(&query.space_id, Some(object_type), &[], capability)? {
                if row.id != query.id && seen_parents.insert(row.id.clone()) {
                    parents.push(row);
                }
            }
        }
        sort_docs(&mut parents);
        let mut record_ids = Vec::new();
        for parent in &parents {
            if let Some(PropertyValue::MultiSelect(values)) = prop(parent, &list_key) {
                for id in values {
                    if !record_ids.iter().any(|existing| existing == id) {
                        record_ids.push(id.clone());
                    }
                }
            }
        }
        let all = self.query_objects(&query.space_id, None, &[], capability)?;
        let by_id: BTreeMap<String, ObjectDoc> =
            all.into_iter().map(|doc| (doc.id.clone(), doc)).collect();
        let mut records = Vec::new();
        for id in record_ids {
            if let Some(doc) = by_id.get(&id) {
                records.push(doc.clone());
            }
        }
        Ok(records)
    }
}

fn grain_key(date: NaiveDate, grain: DateGrain) -> String {
    match grain {
        DateGrain::Day => date.format("%Y-%m-%d").to_string(),
        DateGrain::Week => {
            let iso = date.iso_week();
            format!("{:04}-W{:02}", iso.year(), iso.week())
        }
        DateGrain::Month => date.format("%Y-%m").to_string(),
        DateGrain::Year => date.format("%Y").to_string(),
    }
}

fn eval_group(doc: &ObjectDoc, group: &FilterGroup, now_millis: i64) -> bool {
    match group.join {
        FilterJoin::And => group
            .children
            .iter()
            .all(|child| eval_node(doc, child, now_millis)),
        FilterJoin::Or => group
            .children
            .iter()
            .any(|child| eval_node(doc, child, now_millis)),
    }
}

fn eval_node(doc: &ObjectDoc, node: &FilterNode, now_millis: i64) -> bool {
    match node {
        FilterNode::Clause { clause } => eval_clause(doc, clause, now_millis),
        FilterNode::Group { group } => eval_group(doc, group, now_millis),
    }
}

fn eval_clause(doc: &ObjectDoc, clause: &FilterClause, now_millis: i64) -> bool {
    match clause {
        FilterClause::Comparison {
            property,
            op,
            value,
        } => prop(doc, property).is_some_and(|actual| compare_op(actual, value, *op)),
        FilterClause::TextMatch {
            property,
            mode,
            needle,
        } => prop(doc, property).is_some_and(|actual| text_match(actual, *mode, needle)),
        FilterClause::Empty { property, is_empty } => {
            is_empty_value(prop(doc, property)) == *is_empty
        }
        FilterClause::RelativeDate { property, relative } => prop(doc, property)
            .and_then(property_date)
            .is_some_and(|date| relative_matches(date, relative, now_millis)),
    }
}

fn compare_op(actual: &PropertyValue, expected: &PropertyValue, op: ComparisonOp) -> bool {
    let ordering = cmp_values(actual, expected);
    match op {
        ComparisonOp::Eq => ordering == Some(std::cmp::Ordering::Equal) || actual == expected,
        ComparisonOp::NotEq => !(ordering == Some(std::cmp::Ordering::Equal) || actual == expected),
        ComparisonOp::Gt => ordering == Some(std::cmp::Ordering::Greater),
        ComparisonOp::Lt => ordering == Some(std::cmp::Ordering::Less),
        ComparisonOp::Gte => matches!(
            ordering,
            Some(std::cmp::Ordering::Greater | std::cmp::Ordering::Equal)
        ),
        ComparisonOp::Lte => matches!(
            ordering,
            Some(std::cmp::Ordering::Less | std::cmp::Ordering::Equal)
        ),
    }
}

fn cmp_values(actual: &PropertyValue, expected: &PropertyValue) -> Option<std::cmp::Ordering> {
    match (actual, expected) {
        (PropertyValue::Number(left), PropertyValue::Number(right)) => left.partial_cmp(right),
        (PropertyValue::DateTime(left), PropertyValue::DateTime(right)) => Some(left.cmp(right)),
        (PropertyValue::Boolean(left), PropertyValue::Boolean(right)) => Some(left.cmp(right)),
        (left, right) => match (left.as_text(), right.as_text()) {
            (Some(left), Some(right)) => Some(left.cmp(right)),
            _ => None,
        },
    }
}

fn text_match(actual: &PropertyValue, mode: TextMatchMode, needle: &str) -> bool {
    let mut values = Vec::new();
    match actual {
        PropertyValue::Text(text) | PropertyValue::Select(text) => values.push(text.as_str()),
        PropertyValue::MultiSelect(items) => values.extend(items.iter().map(String::as_str)),
        PropertyValue::Number(_)
        | PropertyValue::Boolean(_)
        | PropertyValue::DateTime(_)
        | PropertyValue::Object(_)
        | PropertyValue::CidAttachment(_)
        | PropertyValue::Objects(_)
        | PropertyValue::Url(_)
        | PropertyValue::Email(_)
        | PropertyValue::Phone(_)
        | PropertyValue::Files(_)
        | PropertyValue::MultiValueConflict(_) => {}
    }
    values.iter().any(|text| match mode {
        TextMatchMode::Contains => text.contains(needle),
        TextMatchMode::StartsWith => text.starts_with(needle),
        TextMatchMode::Equals => *text == needle,
    })
}

fn relative_matches(date: NaiveDate, relative: &RelativeDate, now_millis: i64) -> bool {
    let Some(today) = date_from_millis(now_millis) else {
        return false;
    };
    match relative {
        RelativeDate::Today => date == today,
        RelativeDate::Yesterday => date == shift_days(today, -1),
        RelativeDate::ThisWeek => same_iso_week(date, today),
        RelativeDate::DaysAgo { days } => date == shift_days(today, -i64::from(*days)),
    }
}

fn same_iso_week(left: NaiveDate, right: NaiveDate) -> bool {
    let left_week = left.iso_week();
    let right_week = right.iso_week();
    left_week.year() == right_week.year() && left_week.week() == right_week.week()
}

fn shift_days(date: NaiveDate, days: i64) -> NaiveDate {
    if days >= 0 {
        date.checked_add_days(chrono::Days::new(days as u64))
            .unwrap_or(date)
    } else {
        date.checked_sub_days(chrono::Days::new((-days) as u64))
            .unwrap_or(date)
    }
}

fn is_empty_value(value: Option<&PropertyValue>) -> bool {
    match value {
        None => true,
        Some(
            PropertyValue::Text(text)
            | PropertyValue::Select(text)
            | PropertyValue::Url(text)
            | PropertyValue::Email(text)
            | PropertyValue::Phone(text),
        ) => text.trim().is_empty(),
        Some(
            PropertyValue::MultiSelect(values)
            | PropertyValue::Objects(values)
            | PropertyValue::Files(values),
        ) => values.is_empty(),
        Some(PropertyValue::Object(object_id)) => object_id.trim().is_empty(),
        Some(PropertyValue::CidAttachment(hash)) => hash.as_str().is_empty(),
        Some(PropertyValue::MultiValueConflict(values)) => values.is_empty(),
        Some(PropertyValue::Number(_) | PropertyValue::Boolean(_) | PropertyValue::DateTime(_)) => {
            false
        }
    }
}

fn property_date(value: &PropertyValue) -> Option<NaiveDate> {
    match value {
        PropertyValue::DateTime(millis) => date_from_millis(*millis),
        PropertyValue::Number(number) => date_from_millis(*number as i64),
        PropertyValue::Text(text) => {
            let text = text.trim();
            if text.len() >= 10 {
                NaiveDate::parse_from_str(&text[..10], "%Y-%m-%d").ok()
            } else {
                None
            }
        }
        PropertyValue::Select(_)
        | PropertyValue::Boolean(_)
        | PropertyValue::MultiSelect(_)
        | PropertyValue::Object(_)
        | PropertyValue::CidAttachment(_)
        | PropertyValue::Objects(_)
        | PropertyValue::Url(_)
        | PropertyValue::Email(_)
        | PropertyValue::Phone(_)
        | PropertyValue::Files(_)
        | PropertyValue::MultiValueConflict(_) => None,
    }
}

fn date_from_millis(millis: i64) -> Option<NaiveDate> {
    chrono::DateTime::from_timestamp_millis(millis).map(|instant| instant.date_naive())
}

fn value_label(value: &PropertyValue) -> String {
    match value {
        PropertyValue::Text(text) | PropertyValue::Select(text) => text.clone(),
        PropertyValue::Number(number) => format_number(*number),
        PropertyValue::Boolean(flag) => flag.to_string(),
        PropertyValue::DateTime(millis) => millis.to_string(),
        PropertyValue::MultiSelect(values) => values.join(","),
        PropertyValue::Object(object_id) => object_id.clone(),
        PropertyValue::CidAttachment(hash) => hash.to_string(),
        PropertyValue::Objects(ids) => ids.join(", "),
        PropertyValue::Url(s) | PropertyValue::Email(s) | PropertyValue::Phone(s) => s.clone(),
        PropertyValue::Files(ids) => ids.join(", "),
        PropertyValue::MultiValueConflict(_) => "conflict".to_string(),
    }
}

fn format_number(number: f64) -> String {
    if !number.is_finite() {
        return "0".to_string();
    }
    if number.fract().abs() < 1e-9 {
        format!("{}", number.round() as i64)
    } else {
        let text = format!("{number:.4}");
        text.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

fn format_ratio(ratio: f64) -> String {
    let rounded = (ratio * 100.0).round() / 100.0;
    if (rounded - rounded.round()).abs() < 0.001 {
        format!("{}", rounded.round() as i64)
    } else {
        format!("{rounded:.2}")
    }
}

fn median(values: &[f64]) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(|left, right| left.partial_cmp(right).unwrap_or(std::cmp::Ordering::Equal));
    let mid = sorted.len() / 2;
    if sorted.len() % 2 == 1 {
        sorted[mid]
    } else {
        (sorted[mid - 1] + sorted[mid]) / 2.0
    }
}

fn single_row_key(key: &str) -> String {
    format!("{key}__single_row")
}

fn library_key(space_id: &str, key: &str) -> String {
    format!("{space_id}\u{1}{key}")
}

fn prop<'a>(doc: &'a ObjectDoc, key: &str) -> Option<&'a PropertyValue> {
    crate::doc_property(doc, key)
}

fn text_of<'a>(doc: &'a ObjectDoc, key: &str) -> Option<&'a str> {
    prop(doc, key).and_then(PropertyValue::as_text)
}

fn sort_docs(docs: &mut [ObjectDoc]) {
    docs.sort_by(|left, right| left.title().cmp(right.title()).then(left.id.cmp(&right.id)));
}

fn dedupe(ids: Vec<String>) -> Vec<String> {
    let mut out = Vec::new();
    for id in ids {
        let id = id.trim();
        if id.is_empty() || out.iter().any(|existing| existing == id) {
            continue;
        }
        out.push(id.to_string());
    }
    out
}

fn require_doc(vault: &VaultManager, object_id: &str) -> Result<ObjectDoc, VaultError> {
    vault
        .get_object(object_id)?
        .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))
}

fn require_view(vault: &VaultManager, view_id: &str) -> Result<ObjectDoc, VaultError> {
    let doc = require_doc(vault, view_id)?;
    if doc.object_type != ObjectType::View {
        return Err(VaultError::ObjectNotFound(format!(
            "{view_id} is not a view"
        )));
    }
    Ok(doc)
}

fn save_json<T: Serialize>(
    vault: &VaultManager,
    object_id: &str,
    key: &str,
    value: &T,
) -> Result<ObjectDoc, VaultError> {
    vault.set_typed_property(
        object_id,
        key,
        PropertyValue::Text(serde_json::to_string(value)?),
        true,
    )
}

fn load_json<T: DeserializeOwned>(doc: &ObjectDoc, key: &str) -> Result<Option<T>, VaultError> {
    match text_of(doc, key) {
        Some(raw) if !raw.trim().is_empty() => Ok(Some(serde_json::from_str(raw)?)),
        _ => Ok(None),
    }
}

fn read_library(key: Option<&SideFileKey>, dir: &Path) -> Result<LibraryFile, VaultError> {
    let Some(raw) = read_side_file(key, "state-json", &dir.join(LIBRARY_FILE))? else {
        return Ok(LibraryFile::default());
    };
    if raw.iter().all(u8::is_ascii_whitespace) {
        return Ok(LibraryFile::default());
    }
    Ok(serde_json::from_slice(&raw)?)
}

fn write_library(
    key: Option<&SideFileKey>,
    dir: &Path,
    file: &LibraryFile,
) -> Result<(), VaultError> {
    fs::create_dir_all(dir)?;
    write_side_file(
        key,
        "state-json",
        &dir.join(LIBRARY_FILE),
        &serde_json::to_vec(file)?,
    )
}
