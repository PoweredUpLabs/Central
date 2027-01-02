//! Sprint 43/47 — wire `ViewsUiBridge` ↔ `UiIntent::Views`.

use crate::{
    CentralShell, UiCalendarDayCell, UiCardTag, UiDateProperty, UiGraphEdge, UiGraphNode,
    UiGraphType, UiGridCell, UiGridChip, UiGridHeader, UiGridProperty, UiGridRow, UiScheduleItem,
    UiTimelineRow, UiTimelineTick, UiViewCard, UiViewRow, UiViewsKanbanColumn, ViewsUiBridge,
};
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};
use std::collections::BTreeMap;
use std::rc::Rc;
use ui_bridge::views::grid::GridTable;
use ui_bridge::views::{
    apply_views_intent, BatchMode, CardSize, CoverFit, ListStyle, ViewsIntent, ViewsSession,
};
use ui_bridge::UiIntent;

pub fn publish_views_session(window: &CentralShell, session: &ViewsSession) {
    let bridge = window.global::<ViewsUiBridge>();
    // Leaving a property's page (SHL.RAL.230.002) closes the options beside it.
    let schema = window.global::<crate::SchemaUiBridge>();
    let property_page = schema.get_property_page_id();
    if !property_page.is_empty()
        && bridge.get_owner_id() == property_page
        && session.owner_id != property_page.as_str()
    {
        schema.set_property_page_id(SharedString::new());
        schema.set_property_editor_open(false);
        schema.set_add_option_popover_open(false);
    }
    bridge.set_owner_id(SharedString::from(session.owner_id.as_str()));
    bridge.set_page_kind(SharedString::from(session.page_kind.as_str()));
    bridge.set_page_title(SharedString::from(session.page_title.as_str()));
    bridge.set_page_subtitle(SharedString::from(session.page_subtitle.as_str()));
    bridge.set_page_icon(SharedString::from(session.page_icon.as_str()));
    bridge.set_page_can_create(session.page_can_create);
    bridge.set_active_view_id(SharedString::from(session.active_view_id.as_str()));
    bridge.set_source_types_csv(SharedString::from(session.source_types_csv.as_str()));
    bridge.set_needs_source(session.needs_source);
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

    bridge.set_list_style(SharedString::from(session.list_style.as_str()));
    bridge.set_gallery_cover(SharedString::from(session.gallery_cover.as_str()));
    bridge.set_gallery_size(SharedString::from(session.gallery_size.as_str()));
    bridge.set_gallery_fit(SharedString::from(session.gallery_fit.as_str()));
    bridge.set_gallery_show_icon(session.gallery_show_icon);
    bridge.set_kanban_group_by(SharedString::from(session.kanban_group_by.as_str()));
    bridge.set_kanban_hidden_csv(SharedString::from(session.kanban_hidden_csv.as_str()));
    bridge.set_kanban_colors_json(SharedString::from(session.kanban_colors_json.as_str()));
    bridge.set_kanban_cover(SharedString::from(session.kanban_cover.as_str()));
    bridge.set_calendar_date_property(SharedString::from(session.calendar_date_property.as_str()));
    bridge.set_calendar_month(SharedString::from(session.calendar_month.as_str()));
    bridge.set_schedule_day(SharedString::from(session.schedule_day.as_str()));
    bridge.set_schedule_day_label(SharedString::from(
        chrono::NaiveDate::parse_from_str(&session.schedule_day, "%Y-%m-%d")
            .map(|day| day.format("%A %-d %B %Y").to_string())
            .unwrap_or_default(),
    ));
    let items = |list: &[ui_bridge::views::ScheduleItem]| {
        let clock = |minute: i32| format!("{:02}:{:02}", minute / 60, minute % 60);
        ModelRc::new(VecModel::from(
            list.iter()
                .map(|item| UiScheduleItem {
                    id: item.id.as_str().into(),
                    title: item.title.as_str().into(),
                    done: item.done,
                    start_minute: item.start,
                    end_minute: item.end,
                    time: format!("{}-{}", clock(item.start), clock(item.end)).into(),
                    column: item.column,
                    columns: item.columns,
                })
                .collect::<Vec<_>>(),
        ))
    };
    bridge.set_schedule_notice(SharedString::from(session.schedule_notice.as_str()));
    bridge.set_schedule_blocks(items(&session.schedule_blocks));
    bridge.set_schedule_all_day(items(&session.schedule_all_day));
    bridge.set_schedule_unscheduled(items(&session.schedule_unscheduled));
    bridge.set_schedule_now_minute(session.schedule_now_minute.unwrap_or(-1));
    bridge.set_end_property(session.end_property.as_str().into());
    bridge.set_date_properties(ModelRc::new(VecModel::from(
        session
            .date_properties
            .iter()
            .map(|(key, name)| UiDateProperty {
                key: key.as_str().into(),
                name: name.as_str().into(),
            })
            .collect::<Vec<_>>(),
    )));
    bridge.set_timeline_group(session.timeline_group.as_str().into());
    bridge.set_group_properties(ModelRc::new(VecModel::from(
        session
            .group_properties
            .iter()
            .map(|(key, name)| UiDateProperty {
                key: key.as_str().into(),
                name: name.as_str().into(),
            })
            .collect::<Vec<_>>(),
    )));
    bridge.set_timeline_days(session.timeline_days.max(1) as i32);
    bridge.set_window_truncated(session.window_truncated);
    publish_timeline(&bridge, session);
    bridge.set_calendar_span(SharedString::from(session.calendar_span.as_str()));
    bridge.set_calendar_month_label(SharedString::from(if session.calendar_span == "week" {
        week_label(&session.calendar_anchor)
    } else {
        month_label(&session.calendar_month)
    }));
    bridge.set_calendar_open_day(SharedString::from(session.calendar_open_day.as_str()));
    bridge.set_calendar_day_ids_csv(SharedString::from(session.calendar_day_ids_csv.as_str()));
    bridge
        .set_calendar_day_titles_csv(SharedString::from(session.calendar_day_titles_csv.as_str()));
    let day_rows = parse_rows(
        &session.calendar_day_ids_csv,
        &session.calendar_day_titles_csv,
        &[],
        &csv_list(&session.done_ids_csv),
    );
    bridge.set_calendar_day_rows(ModelRc::new(VecModel::from(day_rows)));
    bridge.set_graph_show_labels(session.graph_show_labels);
    bridge.set_graph_type_filter_csv(SharedString::from(session.graph_type_filter_csv.as_str()));
    bridge.set_graph_search(SharedString::from(session.graph_search.as_str()));
    bridge.set_groups_json(SharedString::from(session.groups_json.as_str()));
    bridge.set_cards_json(SharedString::from(session.cards_json.as_str()));
    bridge.set_graph_nodes_json(SharedString::from(session.graph_nodes_json.as_str()));
    bridge.set_graph_edges_json(SharedString::from(session.graph_edges_json.as_str()));

    let tabs = parse_tabs(&session.views_json, &session.active_view_id);
    bridge.set_tabs(ModelRc::new(VecModel::from(tabs)));

    let chips = parse_chips(&session.filter_chips);
    bridge.set_chips(ModelRc::new(VecModel::from(chips)));

    let sorts = parse_sorts(&session.sorts_json);
    bridge.set_sorts(ModelRc::new(VecModel::from(sorts)));

    let columns = parse_columns(&session.columns_json, &session.summaries_json);
    bridge.set_columns(ModelRc::new(VecModel::from(columns)));

    let done = csv_list(&session.done_ids_csv);
    let rows = parse_rows(
        &session.row_ids_csv,
        &session.row_titles_csv,
        &session.selected_ids,
        &done,
    );
    publish_grid(&bridge, session, &rows);
    bridge.set_rows(ModelRc::new(VecModel::from(rows)));

    let mut cards = parse_cards(&session.cards_json);
    for card in &mut cards {
        card.done = done.iter().any(|id| id == card.id.as_str());
    }
    let kanban = parse_kanban_columns(&session.groups_json, &done, &cards);
    bridge.set_kanban_columns(ModelRc::new(VecModel::from(kanban)));
    let has_cover = cards.iter().any(|c| c.has_cover);
    bridge.set_gallery_has_any_cover(has_cover);
    bridge.set_cards(ModelRc::new(VecModel::from(cards)));

    let edges = parse_graph_edges(&session.graph_edges_json);
    let mut nodes = parse_graph_nodes(&session.graph_nodes_json);
    // Let go of a picked object that is no longer on the graph.
    let picked = bridge.get_graph_selected_id().to_string();
    let picked = if nodes.iter().any(|n| n.id.as_str() == picked) {
        picked
    } else {
        String::new()
    };
    bridge.set_graph_selected_id(SharedString::from(picked.as_str()));
    mark_graph_near(&mut nodes, &edges, &picked);
    bridge.set_graph_nodes(ModelRc::new(VecModel::from(nodes)));
    bridge.set_graph_edges(ModelRc::new(VecModel::from(edges)));

    let types = parse_graph_types(&session.graph_types_json, &session.graph_type_filter_csv);
    bridge.set_graph_types(ModelRc::new(VecModel::from(types)));
    if session.graph_forces_custom {
        bridge.set_graph_link_distance(session.graph_link_distance);
        bridge.set_graph_repel(session.graph_repel);
        bridge.set_graph_centre_pull(session.graph_centre_pull);
    }

    let days = parse_calendar_days(session);
    bridge.set_calendar_days(ModelRc::new(VecModel::from(days)));
}

pub fn wire_views_ui(window: &CentralShell, intent_tx: tokio::sync::mpsc::Sender<UiIntent>) {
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
        b.on_set_query_source(move |keys_csv| {
            let owner = owner_of(&weak);
            let type_keys: Vec<String> = keys_csv
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .collect();
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::SetQuerySource {
                owner_id: owner,
                type_keys,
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
        b.on_reset_columns(move || {
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::SetColumns {
                owner_id: owner_of(&weak),
                view_id: active_of(&weak),
                columns: Vec::new(),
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

    bind(window, &intent_tx, |b, tx, win| {
        let weak = win.as_weak();
        b.on_set_column_align(move |property_key, align| {
            let owner = owner_of(&weak);
            let view_id = active_of(&weak);
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::SetColumnAlign {
                owner_id: owner,
                view_id,
                property_key: property_key.to_string(),
                align: align.to_string(),
            }));
        });
    });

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
                bridge.set_pending_manual_csv(SharedString::from(ordered_csv.to_string()));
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
            bridge.set_pending_manual_csv(SharedString::default());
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

    bind(window, &intent_tx, |b, tx, win| {
        let weak = win.as_weak();
        b.on_set_list_style(move |style| {
            let owner = owner_of(&weak);
            let view_id = active_of(&weak);
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::SetListStyle {
                owner_id: owner,
                view_id,
                style: ListStyle::parse(&style),
            }));
        });
    });

    bind(window, &intent_tx, |b, tx, win| {
        let weak = win.as_weak();
        b.on_set_gallery_opts(move || {
            let Some(win) = weak.upgrade() else { return };
            let bridge = win.global::<ViewsUiBridge>();
            let cover = bridge.get_draft_gallery_cover().to_string();
            let cover = if cover.is_empty() { None } else { Some(cover) };
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::SetGalleryOpts {
                owner_id: bridge.get_owner_id().to_string(),
                view_id: bridge.get_active_view_id().to_string(),
                cover,
                size: CardSize::parse(&bridge.get_draft_gallery_size()),
                fit: CoverFit::parse(&bridge.get_draft_gallery_fit()),
                show_icon: bridge.get_draft_gallery_show_icon(),
            }));
        });
    });

    bind(window, &intent_tx, |b, tx, win| {
        let weak = win.as_weak();
        b.on_set_kanban_opts(move |group_by, hide_csv, colors_json, cover| {
            let owner = owner_of(&weak);
            let view_id = active_of(&weak);
            let hide_groups = csv_list(&hide_csv);
            let group_colors: BTreeMap<String, String> =
                serde_json::from_str(&colors_json).unwrap_or_default();
            let cover = {
                let s = cover.to_string();
                if s.is_empty() {
                    None
                } else {
                    Some(s)
                }
            };
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::SetKanbanOpts {
                owner_id: owner,
                view_id,
                group_by: group_by.to_string(),
                hide_groups,
                group_colors,
                cover,
            }));
        });
    });

    bind(window, &intent_tx, |b, tx, win| {
        let weak = win.as_weak();
        b.on_hide_kanban_group(move |group| {
            let Some(win) = weak.upgrade() else { return };
            let bridge = win.global::<ViewsUiBridge>();
            let owner = bridge.get_owner_id().to_string();
            let view_id = bridge.get_active_view_id().to_string();
            let mut hide = csv_list(&bridge.get_kanban_hidden_csv());
            let g = group.to_string();
            if !hide.iter().any(|h| h == &g) {
                hide.push(g);
            }
            let colors: BTreeMap<String, String> =
                serde_json::from_str(&bridge.get_kanban_colors_json().to_string())
                    .unwrap_or_default();
            let cover = optional_string(&bridge.get_kanban_cover());
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::SetKanbanOpts {
                owner_id: owner,
                view_id,
                group_by: bridge.get_kanban_group_by().to_string(),
                hide_groups: hide,
                group_colors: colors,
                cover,
            }));
        });
    });

    bind(window, &intent_tx, |b, tx, win| {
        let weak = win.as_weak();
        b.on_colour_kanban_group(move |group, color| {
            let Some(win) = weak.upgrade() else { return };
            let bridge = win.global::<ViewsUiBridge>();
            let owner = bridge.get_owner_id().to_string();
            let view_id = bridge.get_active_view_id().to_string();
            let hide = csv_list(&bridge.get_kanban_hidden_csv());
            let mut colors: BTreeMap<String, String> =
                serde_json::from_str(&bridge.get_kanban_colors_json().to_string())
                    .unwrap_or_default();
            colors.insert(group.to_string(), color.to_string());
            let cover = optional_string(&bridge.get_kanban_cover());
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::SetKanbanOpts {
                owner_id: owner,
                view_id,
                group_by: bridge.get_kanban_group_by().to_string(),
                hide_groups: hide,
                group_colors: colors,
                cover,
            }));
        });
    });

    bind(window, &intent_tx, |b, tx, win| {
        let weak = win.as_weak();
        b.on_restore_kanban_group(move |group| {
            let Some(win) = weak.upgrade() else { return };
            let bridge = win.global::<ViewsUiBridge>();
            let owner = bridge.get_owner_id().to_string();
            let view_id = bridge.get_active_view_id().to_string();
            let hide: Vec<String> = csv_list(&bridge.get_kanban_hidden_csv())
                .into_iter()
                .filter(|h| h != group.as_str())
                .collect();
            let colors: BTreeMap<String, String> =
                serde_json::from_str(&bridge.get_kanban_colors_json().to_string())
                    .unwrap_or_default();
            let cover = optional_string(&bridge.get_kanban_cover());
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::SetKanbanOpts {
                owner_id: owner,
                view_id,
                group_by: bridge.get_kanban_group_by().to_string(),
                hide_groups: hide,
                group_colors: colors,
                cover,
            }));
        });
    });

    bind(window, &intent_tx, |b, tx, _| {
        b.on_set_card_done(move |object_id, done| {
            let _ = tx.try_send(UiIntent::UpdateObjectProperty {
                object_id: object_id.to_string(),
                prop_key: "done".into(),
                prop_type: "checkbox".into(),
                value: done.to_string(),
                is_public: false,
            });
        });
    });

    bind(window, &intent_tx, |b, tx, _win| {
        b.on_move_kanban_card(move |object_id, group, index| {
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::MoveKanbanCard {
                object_id: object_id.to_string(),
                group_value: db_core::PropertyValue::Select(group.to_string()),
                index: index.max(0) as usize,
            }));
        });
    });

    bind(window, &intent_tx, |b, tx, win| {
        let weak = win.as_weak();
        b.on_set_calendar_property(move |property| {
            let owner = owner_of(&weak);
            let view_id = active_of(&weak);
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::SetCalendarProperty {
                owner_id: owner,
                view_id,
                date_property: property.to_string(),
            }));
        });
    });

    bind(window, &intent_tx, |b, tx, _win| {
        b.on_drag_calendar_card(move |object_id, day| {
            let Ok(day) = db_core::CalendarDay::parse(&day) else {
                return;
            };
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::DragCalendarCard {
                object_id: object_id.to_string(),
                new_day: day,
            }));
        });
    });

    bind(window, &intent_tx, |b, tx, win| {
        let weak = win.as_weak();
        b.on_create_on_day(move |day| {
            let owner = owner_of(&weak);
            let view_id = active_of(&weak);
            let Ok(day) = db_core::CalendarDay::parse(&day) else {
                return;
            };
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::CreateOnDay {
                owner_id: owner,
                view_id,
                day,
            }));
        });
    });

    bind(window, &intent_tx, |b, tx, win| {
        let weak = win.as_weak();
        b.on_set_calendar_span(move |span| {
            let span = match span.as_str() {
                "week" => db_core::CalendarSpan::Week,
                _ => db_core::CalendarSpan::Month,
            };
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::SetCalendarSpan {
                owner_id: owner_of(&weak),
                view_id: active_of(&weak),
                span,
            }));
        });
    });

    bind(window, &intent_tx, |b, tx, _win| {
        b.on_show_calendar_month(move |delta| {
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::ShowCalendarMonth { delta }));
        });
    });

    bind(window, &intent_tx, |b, tx, _win| {
        b.on_step_schedule(move |delta| {
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::StepSchedule { delta }));
        });
    });

    bind(window, &intent_tx, |b, tx, _win| {
        b.on_tick_schedule(move || {
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::TickSchedule));
        });
    });

    bind(window, &intent_tx, |b, tx, win| {
        let weak = win.as_weak();
        b.on_set_date_binding(move |which, property| {
            let property = Some(property.to_string());
            let (start, end) = if which == "start" {
                (property, None)
            } else {
                (None, property)
            };
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::SetDateBinding {
                owner_id: owner_of(&weak),
                view_id: active_of(&weak),
                start,
                end,
            }));
        });
    });

    bind(window, &intent_tx, |b, tx, win| {
        let weak = win.as_weak();
        b.on_set_timeline_scale(move |scale| {
            let scale = match scale.as_str() {
                "day" => db_core::TimelineScale::Day,
                "month" => db_core::TimelineScale::Month,
                "quarter" => db_core::TimelineScale::Quarter,
                _ => db_core::TimelineScale::Week,
            };
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::SetTimelineScale {
                owner_id: owner_of(&weak),
                view_id: active_of(&weak),
                scale,
            }));
        });
    });

    bind(window, &intent_tx, |b, tx, _win| {
        b.on_step_timeline(move |delta| {
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::StepTimeline { delta }));
        });
    });

    bind(window, &intent_tx, |b, tx, _win| {
        b.on_date_span(move |object_id, day_offset| {
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::DateSpan {
                object_id: object_id.to_string(),
                day_offset,
            }));
        });
    });

    bind(window, &intent_tx, |b, tx, win| {
        let weak = win.as_weak();
        b.on_set_timeline_group(move |property| {
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::SetTimelineGroup {
                owner_id: owner_of(&weak),
                view_id: active_of(&weak),
                group_by: property.to_string(),
            }));
        });
    });

    bind(window, &intent_tx, |b, tx, _win| {
        b.on_move_span(move |object_id, start_days, end_days| {
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::MoveSpan {
                object_id: object_id.to_string(),
                start_days,
                end_days,
            }));
        });
    });

    bind(window, &intent_tx, |b, tx, _win| {
        b.on_create_block(move |start_minute, end_minute| {
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::CreateBlock {
                start_minute,
                end_minute,
            }));
        });
    });

    bind(window, &intent_tx, |b, tx, _win| {
        b.on_drop_on_hours(move |object_id, minute| {
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::DropOnHours {
                object_id: object_id.to_string(),
                minute,
            }));
        });
    });

    bind(window, &intent_tx, |b, tx, _win| {
        b.on_move_block(move |object_id, start_minutes, end_minutes| {
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::MoveBlock {
                object_id: object_id.to_string(),
                start_minutes,
                end_minutes,
            }));
        });
    });

    bind(window, &intent_tx, |b, tx, _win| {
        b.on_close_calendar_day(move || {
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::CloseCalendarDay));
        });
    });

    bind(window, &intent_tx, |b, tx, win| {
        let weak = win.as_weak();
        b.on_open_calendar_day(move |day| {
            let owner = owner_of(&weak);
            let view_id = active_of(&weak);
            let Ok(day) = db_core::CalendarDay::parse(&day) else {
                return;
            };
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::OpenCalendarDay {
                owner_id: owner,
                view_id,
                day,
            }));
        });
    });

    bind(window, &intent_tx, |b, tx, win| {
        let weak = win.as_weak();
        let weak_types = win.as_weak();
        let tx_types = tx.clone();
        b.on_toggle_graph_type(move |key| {
            let Some(win) = weak_types.upgrade() else {
                return;
            };
            let bridge = win.global::<ViewsUiBridge>();
            let all: Vec<String> = bridge
                .get_graph_types()
                .iter()
                .map(|t| t.key.to_string())
                .collect();
            let type_filter =
                toggled_graph_filter(&bridge.get_graph_type_filter_csv(), &all, key.as_str());
            let _ = tx_types.try_send(UiIntent::Views(ViewsIntent::SetGraphOpts {
                owner_id: owner_of(&weak_types),
                view_id: active_of(&weak_types),
                show_labels: bridge.get_graph_show_labels(),
                type_filter,
                search: bridge.get_graph_search().to_string(),
            }));
        });
        let weak_pick = win.as_weak();
        b.on_select_graph_node(move |id| {
            let Some(win) = weak_pick.upgrade() else {
                return;
            };
            let bridge = win.global::<ViewsUiBridge>();
            bridge.set_graph_selected_id(id.clone());
            let edges: Vec<UiGraphEdge> = bridge.get_graph_edges().iter().collect();
            let model = bridge.get_graph_nodes();
            let mut nodes: Vec<UiGraphNode> = model.iter().collect();
            mark_graph_near(&mut nodes, &edges, id.as_str());
            // Update rows in place, so a double-click's second press still lands on
            // the same dot.
            for (row, node) in nodes.into_iter().enumerate() {
                if model.row_data(row).is_some_and(|old| old.near != node.near) {
                    model.set_row_data(row, node);
                }
            }
        });
        let tx_forces = tx.clone();
        b.on_set_graph_forces(move |link_distance, repel, centre_pull| {
            let _ = tx_forces.try_send(UiIntent::Views(ViewsIntent::SetGraphForces {
                link_distance,
                repel,
                centre_pull,
            }));
        });
        b.on_set_graph_opts(move |show_labels, type_filter_csv, search| {
            let owner = owner_of(&weak);
            let view_id = active_of(&weak);
            let type_filter = csv_list(&type_filter_csv);
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::SetGraphOpts {
                owner_id: owner,
                view_id,
                show_labels,
                type_filter,
                search: search.to_string(),
            }));
        });
    });

    bind(window, &intent_tx, |b, tx, win| {
        let weak = win.as_weak();
        b.on_drop_onto_view(move |object_id| {
            let owner = owner_of(&weak);
            let view_id = active_of(&weak);
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::DropOntoView {
                object_id: object_id.to_string(),
                owner_id: owner,
                view_id,
            }));
        });
    });

    bind(window, &intent_tx, |b, tx, _win| {
        b.on_link_graph_nodes(move |source, target| {
            let _ = tx.try_send(UiIntent::Views(ViewsIntent::LinkGraphNodes {
                source_id: source.to_string(),
                target_id: target.to_string(),
            }));
        });
    });

    let _ = bridge;
}

fn csv_list(csv: &str) -> Vec<String> {
    csv.split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect()
}

fn optional_string(value: &SharedString) -> Option<String> {
    let s = value.to_string();
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}

fn bind(
    window: &CentralShell,
    intent_tx: &tokio::sync::mpsc::Sender<UiIntent>,
    f: impl FnOnce(&ViewsUiBridge, tokio::sync::mpsc::Sender<UiIntent>, &CentralShell),
) {
    f(&window.global::<ViewsUiBridge>(), intent_tx.clone(), window);
}

fn owner_of(weak: &slint::Weak<CentralShell>) -> String {
    weak.upgrade()
        .map(|w| w.global::<ViewsUiBridge>().get_owner_id().to_string())
        .unwrap_or_default()
}

fn active_of(weak: &slint::Weak<CentralShell>) -> String {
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
            }
        })
        .collect()
}

/// The Grid's headers, cells and property switches, matched to the rows by id.
fn publish_grid(bridge: &ViewsUiBridge, session: &ViewsSession, rows: &[UiViewRow]) {
    let table: GridTable = serde_json::from_str(&session.grid_json).unwrap_or_default();
    let cells: BTreeMap<&str, &ui_bridge::views::grid::GridRow> =
        table.rows.iter().map(|r| (r.id.as_str(), r)).collect();
    let grid_rows: Vec<UiGridRow> = rows
        .iter()
        .map(|row| UiGridRow {
            cells: ModelRc::new(VecModel::from(
                cells
                    .get(row.id.as_str())
                    .map(|r| r.cells.iter().map(grid_cell).collect::<Vec<_>>())
                    .unwrap_or_default(),
            )),
        })
        .collect();
    bridge.set_selected_count(rows.iter().filter(|r| r.selected).count() as i32);
    bridge.set_grid_rows(ModelRc::new(VecModel::from(grid_rows)));
    bridge.set_grid_has_summary(table.columns.iter().any(|c| c.summary != "none"));
    bridge.set_grid_name_width(table.name_width as i32);
    bridge.set_grid_columns(ModelRc::new(VecModel::from(
        table
            .columns
            .iter()
            .map(|c| UiGridHeader {
                key: c.key.as_str().into(),
                name: c.name.as_str().into(),
                format: c.format.as_str().into(),
                width: c.width as i32,
                align: c.align.as_str().into(),
                summary: c.summary.as_str().into(),
                summary_text: c.summary_text.as_str().into(),
            })
            .collect::<Vec<_>>(),
    )));
    let current = bridge.get_grid_properties();
    let mut properties: Vec<UiGridProperty> = table
        .properties
        .iter()
        .map(|p| UiGridProperty {
            key: p.key.as_str().into(),
            name: p.name.as_str().into(),
            format: p.format.as_str().into(),
            visible: p.visible,
        })
        .collect();
    // While the menu is open its rows stay where they are, and so does the keyboard.
    if bridge.get_open_menu() == "properties" {
        let places: Vec<SharedString> = current.iter().map(|p| p.key).collect();
        properties.sort_by_key(|p| {
            let place = places.iter().position(|key| *key == p.key);
            place.unwrap_or(usize::MAX)
        });
    }
    bridge.set_grid_properties(crate::sync_rows(current, properties, |a, b| a.key == b.key));
}

fn grid_cell(cell: &ui_bridge::views::grid::GridCell) -> UiGridCell {
    UiGridCell {
        key: cell.key.as_str().into(),
        kind: cell.kind.as_str().into(),
        text: cell.text.as_str().into(),
        chips: ModelRc::new(VecModel::from(
            cell.chips
                .iter()
                .map(|chip| UiGridChip {
                    name: chip.name.as_str().into(),
                    color: chip.color.as_str().into(),
                })
                .collect::<Vec<_>>(),
        )),
        checked: cell.checked,
    }
}

fn parse_column_defs(columns_json: &str) -> Vec<db_core::ViewColumn> {
    serde_json::from_str(columns_json).unwrap_or_default()
}

fn parse_rows(
    ids_csv: &str,
    titles_csv: &str,
    selected: &[String],
    done: &[String],
) -> Vec<crate::UiViewRow> {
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
            done: done.iter().any(|d| d == id),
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
    window: &CentralShell,
    vault: &mut db_core::VaultManager,
    session: &mut ViewsSession,
    intent: ViewsIntent,
) {
    let _ = apply_views_intent(vault, session, &intent);
    publish_views_session(window, session);
}

fn parse_kanban_columns(
    groups_json: &str,
    done: &[String],
    details: &[UiViewCard],
) -> Vec<UiViewsKanbanColumn> {
    let Ok(values) = serde_json::from_str::<Vec<serde_json::Value>>(groups_json) else {
        return Vec::new();
    };
    values
        .into_iter()
        .filter_map(|v| {
            let key = v.get("key")?.as_str()?.to_string();
            let color = v
                .get("color")
                .and_then(|c| c.as_str())
                .unwrap_or("blue")
                .to_string();
            let hidden = v.get("hidden").and_then(|h| h.as_bool()).unwrap_or(false);
            let id_list = v
                .get("ids")
                .and_then(|i| i.as_array())
                .cloned()
                .unwrap_or_default()
                .into_iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect::<Vec<_>>();
            let title_list = v
                .get("titles")
                .and_then(|i| i.as_array())
                .cloned()
                .unwrap_or_default()
                .into_iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect::<Vec<_>>();
            let cards = id_list
                .iter()
                .enumerate()
                .map(|(i, id)| crate::UiViewRow {
                    id: SharedString::from(id.as_str()),
                    title: SharedString::from(title_list.get(i).map(String::as_str).unwrap_or("")),
                    selected: false,
                    done: done.iter().any(|d| d == id),
                })
                .collect::<Vec<_>>();
            let shown = id_list
                .iter()
                .map(|id| {
                    details
                        .iter()
                        .find(|card| card.id.as_str() == id)
                        .cloned()
                        .unwrap_or_default()
                })
                .collect::<Vec<_>>();
            let ids = id_list.join(",");
            let titles = title_list.join(",");
            Some(UiViewsKanbanColumn {
                key: SharedString::from(key),
                color: SharedString::from(color),
                hidden,
                ids_csv: SharedString::from(ids),
                titles_csv: SharedString::from(titles),
                cards: ModelRc::new(VecModel::from(cards)),
                details: ModelRc::new(VecModel::from(shown)),
            })
        })
        .collect()
}

fn parse_cards(cards_json: &str) -> Vec<UiViewCard> {
    let Ok(values) = serde_json::from_str::<Vec<serde_json::Value>>(cards_json) else {
        return Vec::new();
    };
    values
        .into_iter()
        .filter_map(|v| {
            Some(UiViewCard {
                id: SharedString::from(v.get("id")?.as_str()?),
                title: SharedString::from(v.get("title").and_then(|t| t.as_str()).unwrap_or("")),
                description: SharedString::from(
                    v.get("description").and_then(|t| t.as_str()).unwrap_or(""),
                ),
                cover: SharedString::from(v.get("cover").and_then(|t| t.as_str()).unwrap_or("")),
                has_cover: v
                    .get("has_cover")
                    .and_then(|t| t.as_bool())
                    .unwrap_or(false),
                type_icon: SharedString::from(
                    v.get("type_icon").and_then(|t| t.as_str()).unwrap_or(""),
                ),
                show_icon: v.get("show_icon").and_then(|t| t.as_bool()).unwrap_or(true),
                status: SharedString::from(v.get("status").and_then(|t| t.as_str()).unwrap_or("")),
                priority: SharedString::from(
                    v.get("priority").and_then(|t| t.as_str()).unwrap_or(""),
                ),
                due: SharedString::from(
                    v.get("due_date")
                        .or_else(|| v.get("due"))
                        .and_then(|t| t.as_str())
                        .unwrap_or(""),
                ),
                due_label: SharedString::from(
                    v.get("due_label").and_then(|t| t.as_str()).unwrap_or(""),
                ),
                overdue: v.get("overdue").and_then(|t| t.as_bool()).unwrap_or(false),
                priority_color: SharedString::from(
                    v.get("priority_color")
                        .and_then(|t| t.as_str())
                        .unwrap_or(""),
                ),
                assignee: SharedString::from(
                    v.get("assignee").and_then(|t| t.as_str()).unwrap_or(""),
                ),
                project: SharedString::from(
                    v.get("project").and_then(|t| t.as_str()).unwrap_or(""),
                ),
                tags: ModelRc::new(VecModel::from(
                    v.get("tags")
                        .and_then(|t| t.as_array())
                        .into_iter()
                        .flatten()
                        .map(|tag| UiCardTag {
                            name: SharedString::from(tag["name"].as_str().unwrap_or("")),
                            color: SharedString::from(tag["color"].as_str().unwrap_or("")),
                        })
                        .collect::<Vec<_>>(),
                )),
                cover_color: SharedString::from(
                    v.get("cover_color").and_then(|t| t.as_str()).unwrap_or(""),
                ),
                inline_a: SharedString::from(
                    v.get("inline_a").and_then(|t| t.as_str()).unwrap_or(""),
                ),
                inline_b: SharedString::from(
                    v.get("inline_b").and_then(|t| t.as_str()).unwrap_or(""),
                ),
                inline_c: SharedString::from(
                    v.get("inline_c").and_then(|t| t.as_str()).unwrap_or(""),
                ),
                done: false,
            })
        })
        .collect()
}

/// Marks the picked object and every object linked to it, so the graph can fade
/// the rest, as Anytype does. Nothing is marked when nothing is picked.
pub fn mark_graph_near(nodes: &mut [UiGraphNode], edges: &[UiGraphEdge], picked: &str) {
    for n in nodes.iter_mut() {
        let id = n.id.as_str();
        n.near = !picked.is_empty()
            && (id == picked
                || edges.iter().any(|e| {
                    (e.source.as_str() == picked && e.target.as_str() == id)
                        || (e.target.as_str() == picked && e.source.as_str() == id)
                }));
    }
}

fn parse_graph_nodes(nodes_json: &str) -> Vec<UiGraphNode> {
    let Ok(values) = serde_json::from_str::<Vec<serde_json::Value>>(nodes_json) else {
        return Vec::new();
    };
    values
        .into_iter()
        .filter_map(|v| {
            Some(UiGraphNode {
                id: SharedString::from(v.get("id")?.as_str()?),
                title: SharedString::from(v.get("title").and_then(|t| t.as_str()).unwrap_or("")),
                type_name: SharedString::from(
                    v.get("type_name").and_then(|t| t.as_str()).unwrap_or(""),
                ),
                dimmed: v.get("dimmed").and_then(|t| t.as_bool()).unwrap_or(false),
                unlinked: v.get("unlinked").and_then(|t| t.as_bool()).unwrap_or(true),
                show_label: v
                    .get("show_label")
                    .and_then(|t| t.as_bool())
                    .unwrap_or(true),
                x: v.get("x").and_then(|t| t.as_i64()).unwrap_or(0) as i32,
                y: v.get("y").and_then(|t| t.as_i64()).unwrap_or(0) as i32,
                near: false,
            })
        })
        .collect()
}

fn parse_graph_edges(edges_json: &str) -> Vec<UiGraphEdge> {
    let Ok(values) = serde_json::from_str::<Vec<serde_json::Value>>(edges_json) else {
        return Vec::new();
    };
    values
        .into_iter()
        .filter_map(|v| {
            let at = |key: &str| v.get(key).and_then(|t| t.as_i64()).unwrap_or(0) as i32;
            Some(UiGraphEdge {
                source: SharedString::from(v.get("source")?.as_str()?),
                target: SharedString::from(v.get("target")?.as_str()?),
                x1: at("x1"),
                y1: at("y1"),
                x2: at("x2"),
                y2: at("y2"),
            })
        })
        .collect()
}

fn parse_graph_types(types_json: &str, filter_csv: &str) -> Vec<UiGraphType> {
    let filter: Vec<&str> = filter_csv
        .split(',')
        .map(str::trim)
        .filter(|k| !k.is_empty())
        .collect();
    let Ok(values) = serde_json::from_str::<Vec<serde_json::Value>>(types_json) else {
        return Vec::new();
    };
    values
        .into_iter()
        .filter_map(|v| {
            let key = v.get("key")?.as_str()?;
            Some(UiGraphType {
                on: filter.is_empty() || filter.contains(&key),
                key: SharedString::from(key),
                label: SharedString::from(v.get("label").and_then(|t| t.as_str()).unwrap_or("")),
            })
        })
        .collect()
}

/// The type filter after switching `key` on or off. An empty filter shows every
/// type, so switching one off lists all the others, and turning the last one back
/// on clears the filter again.
pub fn toggled_graph_filter(current_csv: &str, all_types: &[String], key: &str) -> Vec<String> {
    let mut on: Vec<String> = if current_csv.trim().is_empty() {
        all_types.to_vec()
    } else {
        csv_list(current_csv)
    };
    if let Some(at) = on.iter().position(|k| k == key) {
        on.remove(at);
    } else {
        on.push(key.to_string());
    }
    if all_types.iter().all(|k| on.contains(k)) {
        Vec::new()
    } else if on.is_empty() {
        // Every type switched off: an empty filter would mean all, so keep one that
        // matches no type and the graph shows nothing, as in Anytype.
        vec![GRAPH_FILTER_NONE.to_string()]
    } else {
        on.retain(|k| k != GRAPH_FILTER_NONE);
        on
    }
}

/// The type filter value that matches no type.
const GRAPH_FILTER_NONE: &str = "none";

/// Every day of the weeks (Sunday first) that cover the shown month.
fn parse_calendar_days(session: &ViewsSession) -> Vec<UiCalendarDayCell> {
    use chrono::{Datelike, Days, Months, NaiveDate};
    let mut items: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    if let Ok(groups) = serde_json::from_str::<Vec<serde_json::Value>>(&session.groups_json) {
        for g in groups {
            let Some(key) = g.get("key").and_then(|k| k.as_str()) else {
                continue;
            };
            let strings = |field: &str| {
                g.get(field)
                    .and_then(|v| v.as_array())
                    .into_iter()
                    .flatten()
                    .filter_map(|x| x.as_str().map(str::to_string))
                    .collect::<Vec<_>>()
            };
            items.insert(
                key.to_string(),
                strings("ids").into_iter().zip(strings("titles")).collect(),
            );
        }
    }
    let week = session.calendar_span == "week";
    let Ok(first) =
        NaiveDate::parse_from_str(&format!("{}-01", session.calendar_month), "%Y-%m-%d")
    else {
        return Vec::new();
    };
    let next = first.checked_add_months(Months::new(1)).unwrap_or(first);
    let done: std::collections::HashSet<&str> = session.done_ids_csv.split(',').collect();
    let today = chrono::Local::now().date_naive();
    // A week starts on Monday, like the date picker; the month grid starts on Sunday.
    let mut date = match week_start(&session.calendar_anchor) {
        Some(monday) if week => monday,
        _ => first
            .checked_sub_days(Days::new(u64::from(first.weekday().num_days_from_sunday())))
            .unwrap_or(first),
    };
    let mut cells = Vec::new();
    while if week {
        cells.len() < 7
    } else {
        date < next || cells.len() % 7 != 0
    } {
        let day = date.format("%Y-%m-%d").to_string();
        let mut on_day = items.get(&day).cloned().unwrap_or_default();
        if week {
            // Timed items first, by time, with the time shown.
            let time = |id: &str| session.calendar_times.get(id);
            on_day.sort_by_key(|(id, _)| (time(id).is_none(), time(id).cloned()));
            for (id, title) in &mut on_day {
                if let Some(at) = time(id) {
                    *title = format!("{at} {title}");
                }
            }
        }
        let ids = on_day.iter().map(|i| i.0.as_str()).collect::<Vec<_>>();
        cells.push(UiCalendarDayCell {
            label: SharedString::from(date.day().to_string()),
            count: on_day.len() as i32,
            ids_csv: SharedString::from(ids.join(",")),
            items: ModelRc::new(VecModel::from(
                on_day
                    .iter()
                    .map(|(id, title)| UiViewRow {
                        id: SharedString::from(id.as_str()),
                        title: SharedString::from(title.as_str()),
                        selected: false,
                        done: done.contains(id.as_str()),
                    })
                    .collect::<Vec<_>>(),
            )),
            in_month: week || (date >= first && date < next),
            today: date == today,
            day: SharedString::from(day),
        });
        let Some(following) = date.succ_opt() else {
            break;
        };
        date = following;
    }
    cells
}

/// Place the Timeline's header marks, bars and today line across its range.
fn publish_timeline(bridge: &ViewsUiBridge, session: &ViewsSession) {
    use chrono::{Datelike, NaiveDate};
    bridge.set_timeline_scale(session.timeline_scale.as_str().into());
    bridge.set_timeline_from(session.timeline_from.as_str().into());
    let parse = |day: &str| NaiveDate::parse_from_str(day, "%Y-%m-%d").ok();
    let days = session.timeline_days.max(1);
    let Some(from) = parse(&session.timeline_from) else {
        return;
    };
    let place = |day: NaiveDate| (day - from).num_days() as f32 / days as f32;
    let range: Vec<NaiveDate> = from
        .iter_days()
        .take(days.unsigned_abs() as usize)
        .collect();
    let last = range.last().copied().unwrap_or(from);
    bridge.set_timeline_label(
        format!(
            "{} – {}",
            from.format("%-d %b %Y"),
            last.format("%-d %b %Y")
        )
        .into(),
    );
    let ticks: Vec<UiTimelineTick> = range
        .iter()
        .filter_map(|day| {
            let label = match session.timeline_scale.as_str() {
                "day" => day.format("%-d").to_string(),
                "week" if day.weekday() == chrono::Weekday::Mon => day.format("%-d %b").to_string(),
                "month" if day.day() == 1 => day.format("%b").to_string(),
                "quarter" if day.day() == 1 && day.month0() % 3 == 0 => {
                    format!("Q{} {}", day.month0() / 3 + 1, day.year())
                }
                _ => return None,
            };
            Some(UiTimelineTick {
                at: place(*day),
                label: label.into(),
            })
        })
        .collect();
    bridge.set_timeline_ticks(ModelRc::new(VecModel::from(ticks)));
    let rows = |list: &[ui_bridge::views::TimelineRow]| {
        ModelRc::new(VecModel::from(
            list.iter()
                .map(|row| {
                    // The end day is inclusive; bars are clipped to the range.
                    let from_at = parse(&row.start).map(place).unwrap_or(0.0);
                    let to_at = parse(&row.end)
                        .map(|d| place(d) + 1.0 / days as f32)
                        .unwrap_or(0.0);
                    UiTimelineRow {
                        id: row.id.as_str().into(),
                        title: row.title.as_str().into(),
                        done: row.done,
                        from: from_at.clamp(0.0, 1.0),
                        to: to_at.clamp(0.0, 1.0),
                        span: format!("{}..{}", row.start, row.end).into(),
                        header: false,
                    }
                })
                .collect::<Vec<_>>(),
        ))
    };
    // A name row goes in front of each lane.
    let mut lanes = Vec::new();
    let mut last_lane = "";
    for (row, ui) in session
        .timeline_rows
        .iter()
        .zip(rows(&session.timeline_rows).iter())
    {
        if !row.lane.is_empty() && row.lane != last_lane {
            last_lane = &row.lane;
            lanes.push(UiTimelineRow {
                title: row.lane.as_str().into(),
                header: true,
                ..UiTimelineRow::default()
            });
        }
        lanes.push(ui);
    }
    bridge.set_timeline_rows(ModelRc::new(VecModel::from(lanes)));
    bridge.set_timeline_undated(rows(&session.timeline_undated));
    let today = chrono::Local::now().date_naive();
    let today = place(today);
    bridge.set_timeline_today(if (0.0..1.0).contains(&today) {
        today
    } else {
        -1.0
    });
}

/// The Monday of the week holding `day`.
fn week_start(day: &str) -> Option<chrono::NaiveDate> {
    use chrono::{Datelike, Days, NaiveDate};
    let day = NaiveDate::parse_from_str(day, "%Y-%m-%d").ok()?;
    day.checked_sub_days(Days::new(u64::from(day.weekday().num_days_from_monday())))
}

/// "28 Dec 2026 – 3 Jan 2027" for the week holding `day`.
fn week_label(day: &str) -> String {
    let Some(monday) = week_start(day) else {
        return String::new();
    };
    let sunday = monday
        .checked_add_days(chrono::Days::new(6))
        .unwrap_or(monday);
    format!(
        "{} – {}",
        monday.format("%-d %b %Y"),
        sunday.format("%-d %b %Y")
    )
}

/// "December 2026" from `2026-12`.
fn month_label(month: &str) -> String {
    chrono::NaiveDate::parse_from_str(&format!("{month}-01"), "%Y-%m-%d")
        .map(|d| d.format("%B %Y").to_string())
        .unwrap_or_default()
}

#[allow(dead_code)]
fn _keep_rc_import() -> Rc<()> {
    Rc::new(())
}
