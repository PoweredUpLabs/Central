//! View definitions, filter trees, and view query results (`ENG.VLT.340.*.COR`).

use crate::sprint22::{
    ComparisonOp, FilterClause, FilterGroup, FilterJoin, FilterNode,
    RelativeDate as Sprint22Relative, TextMatchMode,
};
use crate::types::{FilterOperator, FilterPredicate, ObjectDoc, PropertyValue};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
/// How a view lays out its rows. UI label: Layout.
pub enum ViewLayout {
    Grid,
    List,
    Gallery,
    Kanban,
    Calendar,
    Graph,
    /// One day with hour ticks, blocks from start to end.
    Schedule,
    /// Horizontal bars from start to end across days.
    Timeline,
}

/// How much a Calendar view shows at once.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CalendarSpan {
    #[default]
    Month,
    Week,
}

/// The size of one step on a Timeline view's date header.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TimelineScale {
    Day,
    #[default]
    Week,
    Month,
    Quarter,
}

impl ViewLayout {
    /// Maps pre-sprint-39 `layout_mode` slugs and legacy query tabs onto the live layout model.
    ///
    /// The legacy "timeline" is the old hour strip, not [`ViewLayout::Timeline`], so it stays List.
    pub fn from_legacy_slug(slug: &str) -> Self {
        match slug.trim().to_ascii_lowercase().as_str() {
            "kanban" => Self::Kanban,
            "gallery" => Self::Gallery,
            "table" => Self::Grid,
            "timeline" | "timeline24h" => Self::List,
            "calendar" => Self::Calendar,
            "graph" => Self::Graph,
            _ => Self::Grid,
        }
    }

    pub fn from_query_tab(tab: &str) -> Self {
        match tab {
            "kanban" => Self::Kanban,
            "gallery" => Self::Gallery,
            "timeline" => Self::List,
            _ => Self::Grid,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CardSize {
    S,
    M,
    L,
}

impl Default for CardSize {
    fn default() -> Self {
        Self::M
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RelativeDate {
    Today,
    Tomorrow,
    Yesterday,
    ThisWeek,
    DaysAgo { days: u32 },
    DaysFromNow { days: u32 },
    Exact { day: String },
}

impl From<Sprint22Relative> for RelativeDate {
    fn from(value: Sprint22Relative) -> Self {
        match value {
            Sprint22Relative::Today => Self::Today,
            Sprint22Relative::Yesterday => Self::Yesterday,
            Sprint22Relative::ThisWeek => Self::ThisWeek,
            Sprint22Relative::DaysAgo { days } => Self::DaysAgo { days },
        }
    }
}

impl From<&RelativeDate> for Sprint22Relative {
    fn from(value: &RelativeDate) -> Self {
        match value {
            RelativeDate::Today | RelativeDate::Tomorrow | RelativeDate::Exact { .. } => {
                Sprint22Relative::Today
            }
            RelativeDate::Yesterday => Sprint22Relative::Yesterday,
            RelativeDate::ThisWeek => Sprint22Relative::ThisWeek,
            RelativeDate::DaysAgo { days } | RelativeDate::DaysFromNow { days } => {
                Sprint22Relative::DaysAgo { days: *days }
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FilterValue {
    Text(String),
    /// Preserves sprint-22 `PropertyValue::Select` through FilterTree round-trips.
    Select(String),
    /// Preserves sprint-22 `TextMatchMode::Equals` (vs Comparison Eq + Text).
    TextEquals(String),
    /// Preserves sprint-22 `TextMatchMode::StartsWith`.
    TextStartsWith(String),
    Number(f64),
    Bool(bool),
    Date(i64),
    Ids(Vec<String>),
    RelativeDate(RelativeDate),
    CurrentUser,
    ThisObject,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Condition {
    Equal,
    NotEqual,
    Greater,
    Less,
    GreaterOrEqual,
    LessOrEqual,
    Contains,
    NotContains,
    In,
    NotIn,
    AllIn,
    Empty,
    NotEmpty,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum FilterTree {
    Rule {
        property_key: String,
        condition: Condition,
        value: FilterValue,
    },
    All {
        children: Vec<FilterTree>,
    },
    Any {
        children: Vec<FilterTree>,
    },
}

impl Default for FilterTree {
    fn default() -> Self {
        Self::All {
            children: Vec::new(),
        }
    }
}

impl FilterTree {
    pub fn all(children: Vec<FilterTree>) -> Self {
        Self::All { children }
    }

    pub fn any(children: Vec<FilterTree>) -> Self {
        Self::Any { children }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SortRule {
    pub property_key: String,
    pub descending: bool,
    pub empty_last: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Summary {
    None,
    Count,
    CountUnique,
    CountEmpty,
    CountNotEmpty,
    PercentEmpty,
    PercentNotEmpty,
    Sum,
    Average,
    Median,
    Min,
    Max,
    Range,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ViewColumn {
    pub property_key: String,
    pub visible: bool,
    pub width: u32,
    pub summary: Summary,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ViewDef {
    pub id: String,
    pub name: String,
    pub layout: ViewLayout,
    pub filter: FilterTree,
    pub sorts: Vec<SortRule>,
    pub columns: Vec<ViewColumn>,
    pub group_by: Option<String>,
    /// Start date for the Calendar, Schedule and Timeline layouts.
    pub date_property: Option<String>,
    /// End date for the same layouts. Unset means each row gets the layout's default length.
    #[serde(default)]
    pub end_property: Option<String>,
    #[serde(default)]
    pub calendar_span: CalendarSpan,
    #[serde(default)]
    pub timeline_scale: TimelineScale,
    pub cover_property: Option<String>,
    pub card_size: CardSize,
    pub default_type_id: Option<String>,
    pub default_template_id: Option<String>,
    pub manual_order: Vec<String>,
    pub hidden_groups: Vec<String>,
}

impl ViewDef {
    pub fn new(id: impl Into<String>, name: impl Into<String>, layout: ViewLayout) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            layout,
            filter: FilterTree::default(),
            sorts: Vec::new(),
            columns: Vec::new(),
            group_by: None,
            date_property: None,
            end_property: None,
            calendar_span: CalendarSpan::default(),
            timeline_scale: TimelineScale::default(),
            cover_property: None,
            card_size: CardSize::default(),
            default_type_id: None,
            default_template_id: None,
            manual_order: Vec::new(),
            hidden_groups: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ViewGroup {
    pub key: String,
    pub rows: Vec<ObjectDoc>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ViewResult {
    pub rows: Vec<ObjectDoc>,
    pub total: usize,
    pub groups: Vec<ViewGroup>,
    pub summaries: Vec<(String, String)>,
}

/// Rows of a date layout for one stretch of time.
#[derive(Debug, Clone, PartialEq)]
pub struct ViewWindow {
    /// Rows whose start to end overlaps the window.
    pub rows: Vec<ObjectDoc>,
    /// Rows the view lets through that have no usable start.
    pub undated: Vec<ObjectDoc>,
    /// True when the limit cut `rows` or `undated` short.
    pub truncated: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewContext {
    pub current_member_id: Option<String>,
    pub this_object_id: Option<String>,
    pub now_ms: i64,
}

impl ViewContext {
    pub fn now(now_ms: i64) -> Self {
        Self {
            current_member_id: None,
            this_object_id: None,
            now_ms,
        }
    }
}

/// Convert sprint-22 `FilterGroup` into the nested `FilterTree`.
pub fn filter_group_to_tree(group: &FilterGroup) -> FilterTree {
    let children: Vec<FilterTree> = group
        .children
        .iter()
        .map(|node| match node {
            FilterNode::Clause { clause } => filter_clause_to_tree(clause),
            FilterNode::Group { group } => filter_group_to_tree(group),
        })
        .collect();
    match group.join {
        FilterJoin::And => FilterTree::All { children },
        FilterJoin::Or => FilterTree::Any { children },
    }
}

fn filter_clause_to_tree(clause: &FilterClause) -> FilterTree {
    match clause {
        FilterClause::Comparison {
            property,
            op,
            value,
        } => FilterTree::Rule {
            property_key: property.clone(),
            condition: comparison_to_condition(*op),
            value: property_to_filter_value(value),
        },
        FilterClause::TextMatch {
            property,
            mode,
            needle,
        } => {
            let (condition, value) = match mode {
                TextMatchMode::Contains => (Condition::Contains, FilterValue::Text(needle.clone())),
                TextMatchMode::Equals => {
                    (Condition::Equal, FilterValue::TextEquals(needle.clone()))
                }
                TextMatchMode::StartsWith => (
                    Condition::Contains,
                    FilterValue::TextStartsWith(needle.clone()),
                ),
            };
            FilterTree::Rule {
                property_key: property.clone(),
                condition,
                value,
            }
        }
        FilterClause::Empty { property, is_empty } => FilterTree::Rule {
            property_key: property.clone(),
            condition: if *is_empty {
                Condition::Empty
            } else {
                Condition::NotEmpty
            },
            value: FilterValue::None,
        },
        FilterClause::RelativeDate { property, relative } => FilterTree::Rule {
            property_key: property.clone(),
            condition: Condition::Equal,
            value: FilterValue::RelativeDate(RelativeDate::from(relative.clone())),
        },
    }
}

fn comparison_to_condition(op: ComparisonOp) -> Condition {
    match op {
        ComparisonOp::Eq => Condition::Equal,
        ComparisonOp::NotEq => Condition::NotEqual,
        ComparisonOp::Gt => Condition::Greater,
        ComparisonOp::Lt => Condition::Less,
        ComparisonOp::Gte => Condition::GreaterOrEqual,
        ComparisonOp::Lte => Condition::LessOrEqual,
    }
}

fn property_to_filter_value(value: &PropertyValue) -> FilterValue {
    match value {
        PropertyValue::Text(s) => FilterValue::Text(s.clone()),
        PropertyValue::Select(s) => FilterValue::Select(s.clone()),
        PropertyValue::Object(s)
        | PropertyValue::Url(s)
        | PropertyValue::Email(s)
        | PropertyValue::Phone(s) => FilterValue::Text(s.clone()),
        PropertyValue::Number(n) => FilterValue::Number(*n),
        PropertyValue::Boolean(b) => FilterValue::Bool(*b),
        PropertyValue::DateTime(ts) => FilterValue::Date(*ts),
        PropertyValue::MultiSelect(ids)
        | PropertyValue::Objects(ids)
        | PropertyValue::Files(ids) => FilterValue::Ids(ids.clone()),
        PropertyValue::CidAttachment(h) => FilterValue::Text(h.as_str().to_string()),
        PropertyValue::MultiValueConflict(_) => FilterValue::None,
    }
}

/// Convert `FilterTree` back to sprint-22 `FilterGroup` for old callers.
pub fn filter_tree_to_group(tree: &FilterTree) -> FilterGroup {
    match tree {
        FilterTree::All { children } => FilterGroup {
            join: FilterJoin::And,
            children: children.iter().map(tree_to_node).collect(),
        },
        FilterTree::Any { children } => FilterGroup {
            join: FilterJoin::Or,
            children: children.iter().map(tree_to_node).collect(),
        },
        FilterTree::Rule { .. } => FilterGroup {
            join: FilterJoin::And,
            children: vec![tree_to_node(tree)],
        },
    }
}

fn tree_to_node(tree: &FilterTree) -> FilterNode {
    match tree {
        FilterTree::All { .. } | FilterTree::Any { .. } => FilterNode::Group {
            group: filter_tree_to_group(tree),
        },
        FilterTree::Rule {
            property_key,
            condition,
            value,
        } => FilterNode::Clause {
            clause: rule_to_clause(property_key, *condition, value),
        },
    }
}

fn rule_to_clause(property: &str, condition: Condition, value: &FilterValue) -> FilterClause {
    match (condition, value) {
        (Condition::Empty, _) => FilterClause::Empty {
            property: property.to_string(),
            is_empty: true,
        },
        (Condition::NotEmpty, _) => FilterClause::Empty {
            property: property.to_string(),
            is_empty: false,
        },
        (_, FilterValue::TextEquals(needle)) => FilterClause::TextMatch {
            property: property.to_string(),
            mode: TextMatchMode::Equals,
            needle: needle.clone(),
        },
        (_, FilterValue::TextStartsWith(needle)) => FilterClause::TextMatch {
            property: property.to_string(),
            mode: TextMatchMode::StartsWith,
            needle: needle.clone(),
        },
        (Condition::Contains | Condition::NotContains, _) => FilterClause::TextMatch {
            property: property.to_string(),
            mode: TextMatchMode::Contains,
            needle: match value {
                FilterValue::Text(s) | FilterValue::Select(s) => s.clone(),
                other => filter_value_label(other),
            },
        },
        (
            Condition::Equal
            | Condition::NotEqual
            | Condition::Greater
            | Condition::Less
            | Condition::GreaterOrEqual
            | Condition::LessOrEqual
            | Condition::In
            | Condition::NotIn
            | Condition::AllIn,
            _,
        ) => {
            if let FilterValue::RelativeDate(rel) = value {
                return FilterClause::RelativeDate {
                    property: property.to_string(),
                    relative: Sprint22Relative::from(rel),
                };
            }
            FilterClause::Comparison {
                property: property.to_string(),
                op: condition_to_comparison(condition),
                value: filter_value_to_property(value),
            }
        }
    }
}

fn condition_to_comparison(condition: Condition) -> ComparisonOp {
    match condition {
        Condition::Equal | Condition::In | Condition::AllIn | Condition::Contains => {
            ComparisonOp::Eq
        }
        Condition::NotEqual | Condition::NotIn | Condition::NotContains => ComparisonOp::NotEq,
        Condition::Greater => ComparisonOp::Gt,
        Condition::Less => ComparisonOp::Lt,
        Condition::GreaterOrEqual => ComparisonOp::Gte,
        Condition::LessOrEqual => ComparisonOp::Lte,
        Condition::Empty | Condition::NotEmpty => ComparisonOp::Eq,
    }
}

fn filter_value_to_property(value: &FilterValue) -> PropertyValue {
    match value {
        FilterValue::Text(s) | FilterValue::TextEquals(s) | FilterValue::TextStartsWith(s) => {
            PropertyValue::Text(s.clone())
        }
        FilterValue::Select(s) => PropertyValue::Select(s.clone()),
        FilterValue::Number(n) => PropertyValue::Number(*n),
        FilterValue::Bool(b) => PropertyValue::Boolean(*b),
        FilterValue::Date(ts) => PropertyValue::DateTime(*ts),
        FilterValue::Ids(ids) => PropertyValue::MultiSelect(ids.clone()),
        FilterValue::RelativeDate(_)
        | FilterValue::CurrentUser
        | FilterValue::ThisObject
        | FilterValue::None => PropertyValue::Text(String::new()),
    }
}

fn filter_value_label(value: &FilterValue) -> String {
    match value {
        FilterValue::Text(s)
        | FilterValue::Select(s)
        | FilterValue::TextEquals(s)
        | FilterValue::TextStartsWith(s) => s.clone(),
        FilterValue::Number(n) => n.to_string(),
        FilterValue::Bool(b) => b.to_string(),
        FilterValue::Date(ts) => ts.to_string(),
        FilterValue::Ids(ids) => ids.join(","),
        FilterValue::RelativeDate(_) => "relative".into(),
        FilterValue::CurrentUser => "current_user".into(),
        FilterValue::ThisObject => "this_object".into(),
        FilterValue::None => String::new(),
    }
}

/// Convert flat `FilterPredicate` list into an `All` tree (legacy query API).
pub fn predicates_to_tree(predicates: &[FilterPredicate]) -> FilterTree {
    if predicates.is_empty() {
        return FilterTree::all(Vec::new());
    }
    FilterTree::all(
        predicates
            .iter()
            .map(|pred| FilterTree::Rule {
                property_key: pred.property_key.clone(),
                condition: operator_to_condition(&pred.operator),
                value: property_to_filter_value(&pred.value),
            })
            .collect(),
    )
}

fn operator_to_condition(op: &FilterOperator) -> Condition {
    match op {
        FilterOperator::Eq => Condition::Equal,
        FilterOperator::NotEq => Condition::NotEqual,
        FilterOperator::Contains => Condition::Contains,
        FilterOperator::Gt => Condition::Greater,
        FilterOperator::Lt => Condition::Less,
        FilterOperator::Gte => Condition::GreaterOrEqual,
        FilterOperator::Lte => Condition::LessOrEqual,
        FilterOperator::In => Condition::In,
    }
}

/// True when every clause can be pushed into [`crate::store::projection::query_page_sql`]
/// as a conjunction of [`FilterPredicate`]s (no `Any`, relative dates, or dynamics).
pub fn filter_tree_is_sql_ready(tree: &FilterTree) -> bool {
    match tree {
        FilterTree::All { children } => children.iter().all(filter_tree_is_sql_ready),
        FilterTree::Any { children } => children.is_empty(),
        FilterTree::Rule {
            condition, value, ..
        } => {
            condition_to_operator(*condition).is_some()
                && matches!(
                    value,
                    FilterValue::Text(_)
                        | FilterValue::Select(_)
                        | FilterValue::Number(_)
                        | FilterValue::Bool(_)
                        | FilterValue::Date(_)
                        | FilterValue::Ids(_)
                )
        }
    }
}

/// Convert a tree of only flat rules back to predicates when possible.
pub fn tree_to_predicates(tree: &FilterTree) -> Vec<FilterPredicate> {
    match tree {
        FilterTree::All { children } | FilterTree::Any { children } => {
            children.iter().flat_map(tree_to_predicates).collect()
        }
        FilterTree::Rule {
            property_key,
            condition,
            value,
        } => {
            let Some(operator) = condition_to_operator(*condition) else {
                return Vec::new();
            };
            vec![FilterPredicate {
                property_key: property_key.clone(),
                operator,
                value: filter_value_to_property(value),
            }]
        }
    }
}

fn condition_to_operator(condition: Condition) -> Option<FilterOperator> {
    match condition {
        Condition::Equal => Some(FilterOperator::Eq),
        Condition::NotEqual => Some(FilterOperator::NotEq),
        Condition::Contains => Some(FilterOperator::Contains),
        Condition::Greater => Some(FilterOperator::Gt),
        Condition::Less => Some(FilterOperator::Lt),
        Condition::GreaterOrEqual => Some(FilterOperator::Gte),
        Condition::LessOrEqual => Some(FilterOperator::Lte),
        Condition::In => Some(FilterOperator::In),
        _ => None,
    }
}
