//! Sprint 43 — wire `ViewsUiBridge` ↔ `UiIntent::Views`.

use crate::{CentralWin11Shell, ViewsUiBridge};
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};
use std::rc::Rc;
use ui_bridge::views::{apply_views_intent, BatchMode, ViewsIntent, ViewsSession};
use ui_bridge::UiIntent;

pub fn publish_views_session(window: &CentralWin11Shell, session: &ViewsSession) {
    let bridge = window.global::<ViewsUiBridge>();
    bridge.set_owner_id(SharedString::from(session.owner_id.as_str()));
    bridge.set_active_view_id(SharedString::from(session.active_view_id.as_str()));
    bridge.set_layout(SharedString::from(session.layout.as_str()));
    bridge.set_search_text(SharedString::from(session.search_text.as_str()));
    bridge.set_filter_chips_label(SharedString::from(session.filter_chips.as_str()));
    bridge.set_filter_json(SharedString::from(session.filter_json.as_str()));
    bridge.set_sorts_json(SharedString::from(session.sorts_json.as_str()));
    bridge.set_columns_json(SharedString::from(session.columns_json.as_str()));
    bridge.set_summaries_json(SharedString::from(session.summaries_json.as_str()));
    bridge.set_views_json(SharedString::from(session.views_json.as_str()));
    bridge.set_last_error(SharedString::from(session.last_error.as_str()));
    bridge.set_beside_object_id(SharedString::from(session.beside_object_id.as_str()));
    bridge.set_empty(session.empty);
    bridge.set_total(session.total as i32);
    bridge.set_selected_ids_csv(SharedString::from(session.selected_ids.join(",")));

    let tabs = parse_tabs(&session.views_json, &session.active_view_id);
    bridge.set_tabs(ModelRc::new(VecModel::from(tabs)));

    let chips = parse_chips(&session.filter_chips);
    bridge.set_chips(ModelRc::new(VecModel::from(chips)));

    let sorts = parse_sorts(&session.sorts_json);
    bridge.set_sorts(ModelRc::new(VecModel::from(sorts)));

    let columns = parse_columns(&session.columns_json, &session.summaries_json);
    bridge.set_columns(ModelRc::new(VecModel::from(columns)));

    let rows = parse_rows(
        &session.row_ids_csv,
        &session.row_titles_csv,
        &session.selected_ids,
    );
    bridge.set_rows(ModelRc::new(VecModel::from(rows)));
}

pub fn wire_views_ui(window: &CentralWin11Shell, intent_tx: tokio::sync::mpsc::Sender<UiIntent>) {
    let bridge = window.global::<ViewsUiBridge>();

    bind(window, &intent_tx, |b, tx, win| {
        let weak = win.as_weak();
        b.on_add_view(move |layout, copy_from| {
            let owner = owner_of(&weak);
            let layout = ViewsSession::parse_layout(&layout);
            let copy = {
                let s = copy_from.to_string();
                if s.is_empty() {
                    None
                } else {
                    Some(s)
                }
            };
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::AddView {
                owner_id: owner,
                layout,
                copy_from: copy,
            }));
        });
    });

    bind(window, &intent_tx, |b, tx, win| {
        let weak = win.as_weak();
        b.on_rename_view(move |view_id, name| {
            let owner = owner_of(&weak);
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::RenameView {
                owner_id: owner,
                view_id: view_id.to_string(),
                name: name.to_string(),
            }));
        });
    });

    bind(window, &intent_tx, |b, tx, win| {
        let weak = win.as_weak();
        b.on_duplicate_view(move |view_id| {
            let owner = owner_of(&weak);
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::DuplicateView {
                owner_id: owner,
                view_id: view_id.to_string(),
            }));
        });
    });

    bind(window, &intent_tx, |b, tx, win| {
        let weak = win.as_weak();
        b.on_delete_view(move |view_id| {
            let owner = owner_of(&weak);
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::DeleteView {
                owner_id: owner,
                view_id: view_id.to_string(),
            }));
        });
    });

    bind(window, &intent_tx, |b, tx, win| {
        let weak = win.as_weak();
        b.on_reorder_views(move |ordered_csv| {
            let Some(win) = weak.upgrade() else { return };
            let bridge = win.global::<ViewsUiBridge>();
            let owner = bridge.get_owner_id().to_string();
            let mut ids: Vec<String> = serde_json::from_str::<Vec<serde_json::Value>>(
                &bridge.get_views_json().to_string(),
            )
            .unwrap_or_default()
            .into_iter()
            .filter_map(|v| v.get("id").and_then(|x| x.as_str()).map(str::to_string))
            .collect();
            if ordered_csv == "reverse" {
                ids.reverse();
            } else {
                ids = ordered_csv
                    .split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
                    .collect();
            }
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::ReorderViews {
                owner_id: owner,
                ordered: ids,
            }));
        });
    });

    bind(window, &intent_tx, |b, tx, win| {
        let weak = win.as_weak();
        b.on_select_view(move |view_id| {
            let owner = owner_of(&weak);
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::OpenView {
                owner_id: owner,
                view_id: view_id.to_string(),
            }));
        });
    });

    bind(window, &intent_tx, |b, tx, win| {
        let weak = win.as_weak();
        b.on_set_layout(move |layout| {
            let owner = owner_of(&weak);
            let view_id = active_of(&weak);
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::SetLayout {
                owner_id: owner,
                view_id,
                layout: ViewsSession::parse_layout(&layout),
            }));
        });
    });

    bind(window, &intent_tx, |b, tx, win| {
        let weak = win.as_weak();
        b.on_add_filter_rule(move || {
            let Some(win) = weak.upgrade() else { return };
            let bridge = win.global::<ViewsUiBridge>();
            let owner = bridge.get_owner_id().to_string();
            let view_id = bridge.get_active_view_id().to_string();
            let property = bridge.get_draft_filter_property().to_string();
            let condition = bridge.get_draft_filter_condition().to_string();
            let value = bridge.get_draft_filter_value().to_string();
            let join = bridge.get_join_mode().to_string();
            let existing = bridge.get_filter_json().to_string();
            let filter = build_filter_tree(&existing, &property, &condition, &value, &join);
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::SetFilter {
                owner_id: owner,
                view_id,
                filter,
            }));
        });
    });

    bind(window, &intent_tx, |b, tx, win| {
        let weak = win.as_weak();
        b.on_clear_filters(move || {
            let owner = owner_of(&weak);
            let view_id = active_of(&weak);
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::ClearFilters {
                owner_id: owner,
                view_id,
            }));
        });
    });

    {
        let weak = window.as_weak();
        bridge.on_set_join_mode(move |mode| {
            if let Some(win) = weak.upgrade() {
                win.global::<ViewsUiBridge>()
                    .set_join_mode(SharedString::from(mode));
            }
        });
    }

    bind(window, &intent_tx, |b, tx, win| {
        let weak = win.as_weak();
        b.on_turn_into_group(move || {
            let Some(win) = weak.upgrade() else { return };
            let bridge = win.global::<ViewsUiBridge>();
            let owner = bridge.get_owner_id().to_string();
            let view_id = bridge.get_active_view_id().to_string();
            let existing = bridge.get_filter_json().to_string();
            let join = bridge.get_join_mode().to_string();
            let filter = nest_as_group(&existing, &join);
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::SetFilter {
                owner_id: owner,
                view_id,
                filter,
            }));
        });
    });

    bind(window, &intent_tx, |b, tx, win| {
        let weak = win.as_weak();
        b.on_add_sort_rule(move || {
            let Some(win) = weak.upgrade() else { return };
            let bridge = win.global::<ViewsUiBridge>();
            let owner = bridge.get_owner_id().to_string();
            let view_id = bridge.get_active_view_id().to_string();
            let mut sorts = parse_sort_rules(&bridge.get_sorts_json().to_string());
            sorts.push(db_core::ViewSortRule {
                property_key: bridge.get_draft_sort_property().to_string(),
                descending: bridge.get_draft_sort_descending(),
                empty_last: true,
            });
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::SetSorts {
                owner_id: owner,
                view_id,
                sorts,
            }));
        });
    });

    bind(window, &intent_tx, |b, tx, win| {
        let weak = win.as_weak();
        b.on_remove_sort_rule(move |index| {
            let Some(win) = weak.upgrade() else { return };
            let bridge = win.global::<ViewsUiBridge>();
            let owner = bridge.get_owner_id().to_string();
            let view_id = bridge.get_active_view_id().to_string();
            let mut sorts = parse_sort_rules(&bridge.get_sorts_json().to_string());
            if (index as usize) < sorts.len() {
                sorts.remove(index as usize);
            }
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::SetSorts {
                owner_id: owner,
                view_id,
                sorts,
            }));
        });
    });

    bind(window, &intent_tx, |b, tx, win| {
        let weak = win.as_weak();
        b.on_reorder_sorts(move |ordered_csv| {
            let Some(win) = weak.upgrade() else { return };
            let bridge = win.global::<ViewsUiBridge>();
            let owner = bridge.get_owner_id().to_string();
            let view_id = bridge.get_active_view_id().to_string();
            let mut sorts = parse_sort_rules(&bridge.get_sorts_json().to_string());
            if ordered_csv == "reverse" {
                sorts.reverse();
            }
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::SetSorts {
                owner_id: owner,
                view_id,
                sorts,
            }));
        });
    });

    bind(window, &intent_tx, |b, tx, win| {
        let weak = win.as_weak();
        b.on_toggle_sort_direction(move |index| {
            let Some(win) = weak.upgrade() else { return };
            let bridge = win.global::<ViewsUiBridge>();
            let owner = bridge.get_owner_id().to_string();
            let view_id = bridge.get_active_view_id().to_string();
            let mut sorts = parse_sort_rules(&bridge.get_sorts_json().to_string());
            if let Some(rule) = sorts.get_mut(index as usize) {
                rule.descending = !rule.descending;
            }
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::SetSorts {
                owner_id: owner,
                view_id,
                sorts,
            }));
        });
    });

    bind(window, &intent_tx, |b, tx, win| {
        let weak = win.as_weak();
        b.on_set_summary(move |property_key, summary| {
            let owner = owner_of(&weak);
            let view_id = active_of(&weak);
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::SetSummary {
                owner_id: owner,
                view_id,
                property_key: property_key.to_string(),
                summary: parse_summary(&summary),
            }));
        });
    });

    bind(window, &intent_tx, |b, tx, win| {
        let weak = win.as_weak();
        b.on_toggle_column_visible(move |property_key| {
            let Some(win) = weak.upgrade() else { return };
            let bridge = win.global::<ViewsUiBridge>();
            let owner = bridge.get_owner_id().to_string();
            let view_id = bridge.get_active_view_id().to_string();
            let mut columns = parse_column_defs(&bridge.get_columns_json().to_string());
            if let Some(col) = columns
                .iter_mut()
                .find(|c| c.property_key == property_key.as_str())
            {
                col.visible = !col.visible;
            } else {
                columns.push(db_core::ViewColumn {
                    property_key: property_key.to_string(),
                    visible: true,
                    width: 120,
                    summary: db_core::Summary::None,
                });
            }
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::SetColumns {
                owner_id: owner,
                view_id,
                columns,
            }));
        });
    });

    bind(window, &intent_tx, |b, tx, win| {
        let weak = win.as_weak();
        b.on_resize_column(move |property_key, width| {
            let Some(win) = weak.upgrade() else { return };
            let bridge = win.global::<ViewsUiBridge>();
            let owner = bridge.get_owner_id().to_string();
            let view_id = bridge.get_active_view_id().to_string();
            let mut columns = parse_column_defs(&bridge.get_columns_json().to_string());
            if let Some(col) = columns
                .iter_mut()
                .find(|c| c.property_key == property_key.as_str())
            {
                col.width = width.max(40) as u32;
            } else {
                columns.push(db_core::ViewColumn {
                    property_key: property_key.to_string(),
                    visible: true,
                    width: width.max(40) as u32,
                    summary: db_core::Summary::None,
                });
            }
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::SetColumns {
                owner_id: owner,
                view_id,
                columns,
            }));
        });
    });

    {
        let weak = window.as_weak();
        bridge.on_toggle_column_wrap(move |_property_key| {
            let _ = weak.upgrade();
            // Wrap is a display preference; column JSON stays vault-backed via SetColumns.
        });
    }

    {
        let weak = window.as_weak();
        bridge.on_set_column_date_format(move |_property_key, _format| {
            let _ = weak.upgrade();
        });
    }

    bind(window, &intent_tx, |b, tx, _win| {
        b.on_search_in_view(move |text| {
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::SearchInView {
                text: text.to_string(),
            }));
        });
    });

    bind(window, &intent_tx, |b, tx, win| {
        let weak = win.as_weak();
        b.on_select_rows(move |ids_csv| {
            let Some(win) = weak.upgrade() else { return };
            let bridge = win.global::<ViewsUiBridge>();
            let ids = if ids_csv == "all" {
                bridge
                    .get_rows()
                    .iter()
                    .map(|r| r.id.to_string())
                    .collect::<Vec<_>>()
            } else {
                ids_csv
                    .split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
                    .collect()
            };
            bridge.set_selected_ids_csv(SharedString::from(ids.join(",")));
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::SelectRows { ids }));
        });
    });

    bind(window, &intent_tx, |b, tx, win| {
        let weak = win.as_weak();
        b.on_set_on_selected(move || {
            let Some(win) = weak.upgrade() else { return };
            let bridge = win.global::<ViewsUiBridge>();
            let mode = match bridge.get_draft_batch_mode().as_str() {
                "add" => BatchMode::Add,
                "remove" => BatchMode::Remove,
                _ => BatchMode::Set,
            };
            let value_text = bridge.get_draft_batch_value().to_string();
            let value = db_core::PropertyValue::Select(value_text);
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::SetOnSelected {
                property_key: bridge.get_draft_batch_property().to_string(),
                value,
                mode,
            }));
        });
    });

    bind(window, &intent_tx, |b, tx, win| {
        let weak = win.as_weak();
        b.on_create_row(move || {
            let owner = owner_of(&weak);
            let view_id = active_of(&weak);
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::CreateRow {
                owner_id: owner,
                view_id,
            }));
        });
    });

    bind(window, &intent_tx, |b, tx, _win| {
        b.on_open_beside(move |object_id| {
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::OpenBeside {
                object_id: object_id.to_string(),
            }));
        });
    });

    bind(window, &intent_tx, |b, tx, win| {
        let weak = win.as_weak();
        b.on_request_manual_order(move |ordered_csv| {
            let Some(win) = weak.upgrade() else { return };
            let bridge = win.global::<ViewsUiBridge>();
            let sorts = bridge.get_sorts_json().to_string();
            if sorts != "[]" && !sorts.is_empty() && sorts != "null" {
                bridge.set_sort_clear_prompt(true);
                bridge.set_selected_ids_csv(SharedString::from(ordered_csv.to_string()));
            } else {
                let owner = bridge.get_owner_id().to_string();
                let view_id = bridge.get_active_view_id().to_string();
                let ordered = ordered_csv
                    .split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
                    .collect();
                let _ = tx.try_send(UiIntent::Views(ViewsIntent::SetManualOrder {
                    owner_id: owner,
                    view_id,
                    ordered,
                }));
            }
        });
    });

    bind(window, &intent_tx, |b, tx, win| {
        let weak = win.as_weak();
        b.on_confirm_clear_sort_for_manual(move |ordered_csv| {
            let Some(win) = weak.upgrade() else { return };
            let bridge = win.global::<ViewsUiBridge>();
            bridge.set_sort_clear_prompt(false);
            let owner = bridge.get_owner_id().to_string();
            let view_id = bridge.get_active_view_id().to_string();
            let ordered = ordered_csv
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .collect();
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::SetManualOrder {
                owner_id: owner,
                view_id,
                ordered,
            }));
        });
    });

    bind(window, &intent_tx, |b, tx, _win| {
        b.on_load_more(move || {
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::LoadMore));
        });
    });

    let _ = bridge;
}

fn bind(
    window: &CentralWin11Shell,
    intent_tx: &tokio::sync::mpsc::Sender<UiIntent>,
    f: impl FnOnce(&ViewsUiBridge, tokio::sync::mpsc::Sender<UiIntent>, &CentralWin11Shell),
) {
    f(&window.global::<ViewsUiBridge>(), intent_tx.clone(), window);
}

fn owner_of(weak: &slint::Weak<CentralWin11Shell>) -> String {
    weak.upgrade()
        .map(|w| w.global::<ViewsUiBridge>().get_owner_id().to_string())
        .unwrap_or_default()
}

fn active_of(weak: &slint::Weak<CentralWin11Shell>) -> String {
    weak.upgrade()
        .map(|w| w.global::<ViewsUiBridge>().get_active_view_id().to_string())
        .unwrap_or_default()
}

fn parse_tabs(views_json: &str, active: &str) -> Vec<crate::UiViewTab> {
    let Ok(values) = serde_json::from_str::<Vec<serde_json::Value>>(views_json) else {
        return Vec::new();
    };
    values
        .into_iter()
        .filter_map(|v| {
            let id = v.get("id")?.as_str()?.to_string();
            let name = v
                .get("name")
                .and_then(|n| n.as_str())
                .unwrap_or("Untitled")
                .to_string();
            Some(crate::UiViewTab {
                id: SharedString::from(id.as_str()),
                name: SharedString::from(name.as_str()),
                active: id == active,
            })
        })
        .collect()
}

fn parse_chips(label: &str) -> Vec<crate::UiFilterChip> {
    if label.trim().is_empty() {
        return Vec::new();
    }
    label
        .split(" | ")
        .enumerate()
        .map(|(i, part)| crate::UiFilterChip {
            id: SharedString::from(format!("chip-{i}")),
            label: SharedString::from(part),
        })
        .collect()
}

fn parse_sorts(sorts_json: &str) -> Vec<crate::UiSortRow> {
    parse_sort_rules(sorts_json)
        .into_iter()
        .enumerate()
        .map(|(i, rule)| crate::UiSortRow {
            id: SharedString::from(format!("sort-{i}")),
            property_key: SharedString::from(rule.property_key.as_str()),
            descending: rule.descending,
        })
        .collect()
}

fn parse_sort_rules(sorts_json: &str) -> Vec<db_core::ViewSortRule> {
    serde_json::from_str(sorts_json).unwrap_or_default()
}

fn parse_columns(columns_json: &str, summaries_json: &str) -> Vec<crate::UiGridColumn> {
    let summaries: Vec<(String, String)> = serde_json::from_str(summaries_json).unwrap_or_default();
    parse_column_defs(columns_json)
        .into_iter()
        .map(|col| {
            let summary_text = summaries
                .iter()
                .find(|(k, _)| k == &col.property_key)
                .map(|(_, v)| v.clone())
                .unwrap_or_default();
            crate::UiGridColumn {
                property_key: SharedString::from(col.property_key.as_str()),
                visible: col.visible,
                width: col.width as i32,
                summary: SharedString::from(format!("{:?}", col.summary).to_ascii_lowercase()),
                summary_text: SharedString::from(summary_text.as_str()),
                wrap: false,
                date_format: SharedString::from("absolute"),
            }
        })
        .collect()
}

fn parse_column_defs(columns_json: &str) -> Vec<db_core::ViewColumn> {
    serde_json::from_str(columns_json).unwrap_or_default()
}

fn parse_rows(ids_csv: &str, titles_csv: &str, selected: &[String]) -> Vec<crate::UiViewRow> {
    let ids: Vec<&str> = if ids_csv.is_empty() {
        Vec::new()
    } else {
        ids_csv.split(',').collect()
    };
    let titles: Vec<&str> = if titles_csv.is_empty() {
        Vec::new()
    } else {
        titles_csv.split(',').collect()
    };
    ids.into_iter()
        .enumerate()
        .map(|(i, id)| crate::UiViewRow {
            id: SharedString::from(id),
            title: SharedString::from(titles.get(i).copied().unwrap_or("")),
            selected: selected.iter().any(|s| s == id),
        })
        .collect()
}

fn parse_summary(label: &str) -> db_core::Summary {
    match label.trim().to_ascii_lowercase().as_str() {
        "count" => db_core::Summary::Count,
        "count_unique" => db_core::Summary::CountUnique,
        "count_empty" => db_core::Summary::CountEmpty,
        "count_not_empty" => db_core::Summary::CountNotEmpty,
        "percent_empty" => db_core::Summary::PercentEmpty,
        "percent_not_empty" => db_core::Summary::PercentNotEmpty,
        "sum" => db_core::Summary::Sum,
        "average" => db_core::Summary::Average,
        "median" => db_core::Summary::Median,
        "min" => db_core::Summary::Min,
        "max" => db_core::Summary::Max,
        "range" => db_core::Summary::Range,
        _ => db_core::Summary::None,
    }
}

fn parse_condition(label: &str) -> db_core::Condition {
    match label.trim().to_ascii_lowercase().as_str() {
        "not_equal" | "neq" => db_core::Condition::NotEqual,
        "greater" | "gt" => db_core::Condition::Greater,
        "less" | "lt" => db_core::Condition::Less,
        "greater_or_equal" | "gte" => db_core::Condition::GreaterOrEqual,
        "less_or_equal" | "lte" => db_core::Condition::LessOrEqual,
        "contains" => db_core::Condition::Contains,
        "not_contains" => db_core::Condition::NotContains,
        "in" => db_core::Condition::In,
        "not_in" => db_core::Condition::NotIn,
        "all_in" => db_core::Condition::AllIn,
        "empty" => db_core::Condition::Empty,
        "not_empty" => db_core::Condition::NotEmpty,
        _ => db_core::Condition::Equal,
    }
}

fn parse_filter_value(raw: &str) -> db_core::FilterValue {
    match raw.trim() {
        "current_user" => db_core::FilterValue::CurrentUser,
        "this_object" => db_core::FilterValue::ThisObject,
        "Today" => db_core::FilterValue::RelativeDate(db_core::RelativeDate::Today),
        "Tomorrow" => db_core::FilterValue::RelativeDate(db_core::RelativeDate::Tomorrow),
        "Yesterday" => db_core::FilterValue::RelativeDate(db_core::RelativeDate::Yesterday),
        "true" => db_core::FilterValue::Bool(true),
        "false" => db_core::FilterValue::Bool(false),
        other => {
            if let Ok(n) = other.parse::<f64>() {
                db_core::FilterValue::Number(n)
            } else {
                db_core::FilterValue::Text(other.to_string())
            }
        }
    }
}

fn build_filter_tree(
    existing_json: &str,
    property: &str,
    condition: &str,
    value: &str,
    join: &str,
) -> db_core::FilterTree {
    let rule = db_core::FilterTree::Rule {
        property_key: property.to_string(),
        condition: parse_condition(condition),
        value: parse_filter_value(value),
    };
    let existing: db_core::FilterTree = serde_json::from_str(existing_json).unwrap_or_default();
    match existing {
        db_core::FilterTree::All { mut children } if join != "or" => {
            children.push(rule);
            db_core::FilterTree::All { children }
        }
        db_core::FilterTree::Any { mut children } if join == "or" => {
            children.push(rule);
            db_core::FilterTree::Any { children }
        }
        db_core::FilterTree::All { children } if children.is_empty() => {
            if join == "or" {
                db_core::FilterTree::Any {
                    children: vec![rule],
                }
            } else {
                db_core::FilterTree::All {
                    children: vec![rule],
                }
            }
        }
        other => {
            if join == "or" {
                db_core::FilterTree::Any {
                    children: vec![other, rule],
                }
            } else {
                db_core::FilterTree::All {
                    children: vec![other, rule],
                }
            }
        }
    }
}

fn nest_as_group(existing_json: &str, join: &str) -> db_core::FilterTree {
    let existing: db_core::FilterTree = serde_json::from_str(existing_json).unwrap_or_default();
    if join == "or" {
        db_core::FilterTree::Any {
            children: vec![existing],
        }
    } else {
        db_core::FilterTree::All {
            children: vec![existing],
        }
    }
}

/// Test helper: drive a views intent against a vault and publish to Slint.
pub fn apply_and_publish(
    window: &CentralWin11Shell,
    vault: &mut db_core::VaultManager,
    session: &mut ViewsSession,
    intent: ViewsIntent,
) {
    let _ = apply_views_intent(vault, session, &intent);
    publish_views_session(window, session);
}

#[allow(dead_code)]
fn _keep_rc_import() -> Rc<()> {
    Rc::new(())
}
