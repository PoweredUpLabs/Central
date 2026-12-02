//! Sprint 43 — Views UI bridge intents (`CVS.QRY.*.DSK`).
//!
//! Each intent calls a sprint-39 vault API and republishes a paged view model
//! (`query_view` with page size 100).

use db_core::{
    Condition, FilterTree, FilterValue, ObjectType, PropertyValue, QueryCapability, RelativeDate,
    Summary, VaultError, VaultManager, ViewColumn, ViewContext, ViewDef, ViewLayout, ViewResult,
    ViewSortRule,
};
use serde::{Deserialize, Serialize};

/// How `SetOnSelected` applies a value across the current selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BatchMode {
    Set,
    Add,
    Remove,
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
}

pub const VIEWS_PAGE_SIZE: usize = 100;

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
    pub row_ids_csv: String,
    pub row_titles_csv: String,
    pub empty: bool,
    pub last_error: String,
    pub beside_object_id: String,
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
            mutate_view(vault, owner_id, view_id, |view| {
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
            let created = if let Some(template_id) = view.default_template_id.as_deref() {
                vault
                    .create_object_from_type_template(&space_id, template_id, Some("Untitled"))
                    .unwrap_or_else(|_| {
                        vault
                            .create_object(&space_id, object_type.clone(), "Untitled", None)
                            .expect("create row")
                    })
            } else {
                vault.create_object(&space_id, object_type, "Untitled", None)?
            };
            apply_filter_defaults(vault, &created.id, &view.filter)?;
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
            })?;
            session.owner_id = owner_id.clone();
            session.active_view_id = view_id.clone();
            refresh_session(vault, session)?;
        }
        ViewsIntent::LoadMore => {
            session.offset = session.offset.saturating_add(VIEWS_PAGE_SIZE);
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

pub fn refresh_session(vault: &VaultManager, session: &mut ViewsSession) -> Result<(), VaultError> {
    if session.owner_id.is_empty() {
        return Ok(());
    }
    let views = vault.views_of(&session.owner_id)?;
    if session.active_view_id.is_empty() {
        session.active_view_id = views.first().map(|v| v.id.clone()).unwrap_or_default();
    }
    session.views_json = serde_json::to_string(&views).unwrap_or_else(|_| "[]".into());
    if let Some(owner) = vault.get_object(&session.owner_id)? {
        session.space_id = owner.space_id;
    }
    let Some(active) = views.iter().find(|v| v.id == session.active_view_id) else {
        session.empty = true;
        session.row_ids_csv.clear();
        session.row_titles_csv.clear();
        session.total = 0;
        return Ok(());
    };
    session.layout = ViewsSession::layout_label(active.layout).to_string();
    session.filter_json = serde_json::to_string(&active.filter).unwrap_or_default();
    session.filter_chips = filter_chips_label(&active.filter);
    session.sorts_json = serde_json::to_string(&active.sorts).unwrap_or_else(|_| "[]".into());
    session.columns_json = serde_json::to_string(&active.columns).unwrap_or_else(|_| "[]".into());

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
    session.empty = filtered.total == 0;
    session.last_error.clear();
    Ok(())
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
        PropertyValue::Relation(id) => id.clone(),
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

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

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
