//! Sprint 17 shell bindings. Row sets come from `VaultManager::query_objects`.

use std::cell::RefCell;
use std::rc::{Rc, Weak};

use db_core::{
    CalendarDayGroup, DeviceDisplay, FilterOperator, FilterPredicate, InlineBlockKind,
    InlineBlockRows, LinkEdge, ObjectDoc, ObjectLinkPanel, ObjectType, PropertyValue,
    QueryCapability, SavedViewRecord, SortOrder, SortRule, VaultError, VaultManager,
};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::{CentralShell, Sprint17Bridge, Sprint17Edge, Sprint17Group, Sprint17Row};

const SPACE: &str = "space-personal-vault";

fn row(primary: &str, secondary: &str) -> Sprint17Row {
    Sprint17Row {
        primary: primary.into(),
        secondary: secondary.into(),
    }
}

fn model<T: Clone + 'static>(rows: Vec<T>) -> ModelRc<T> {
    ModelRc::from(Rc::new(VecModel::from(rows)))
}

pub fn publish_list(window: &CentralShell, docs: &[ObjectDoc]) {
    let rows: Vec<Sprint17Row> = docs
        .iter()
        .map(|doc| row(doc.title(), doc.object_type.display_name()))
        .collect();
    let summary = docs
        .iter()
        .map(|doc| doc.title())
        .collect::<Vec<_>>()
        .join("|");
    let bridge = window.global::<Sprint17Bridge>();
    bridge.set_list_rows(model(rows));
    bridge.set_list_summary(summary.into());
}

pub fn publish_calendar(window: &CentralShell, date_property: &str, groups: &[CalendarDayGroup]) {
    let days: Vec<Sprint17Group> = groups
        .iter()
        .map(|group| {
            let titles = group
                .objects
                .iter()
                .map(|doc| doc.title())
                .collect::<Vec<_>>()
                .join(", ");
            Sprint17Group {
                day: group.day.clone().into(),
                titles: titles.into(),
            }
        })
        .collect();
    let summary = format!(
        "{date_property}:{}",
        groups
            .iter()
            .map(|group| {
                let titles = group
                    .objects
                    .iter()
                    .map(|doc| doc.title())
                    .collect::<Vec<_>>()
                    .join(",");
                format!("{}:{titles}", group.day)
            })
            .collect::<Vec<_>>()
            .join("|")
    );
    let bridge = window.global::<Sprint17Bridge>();
    bridge.set_calendar_property(date_property.into());
    bridge.set_calendar_days(model(days));
    bridge.set_calendar_summary(summary.into());
}

pub fn publish_graph(window: &CentralShell, is_home: bool, edges: &[LinkEdge]) {
    let edge_rows: Vec<Sprint17Edge> = edges
        .iter()
        .map(|edge| Sprint17Edge {
            source: edge.source_title.clone().into(),
            target: edge.target_title.clone().into(),
        })
        .collect();
    let edges_summary = edges
        .iter()
        .map(|edge| format!("{}>{}", edge.source_title, edge.target_title))
        .collect::<Vec<_>>()
        .join(",");
    let bridge = window.global::<Sprint17Bridge>();
    bridge.set_graph_is_home(is_home);
    bridge.set_graph_edges_summary(edges_summary.clone().into());
    bridge.set_graph_edges(model(edge_rows));
    bridge.set_graph_summary(graph_summary(is_home, &edges_summary).into());
}

pub fn publish_inline(window: &CentralShell, page_title: &str, block: &InlineBlockRows) {
    let mut docs = block.rows.clone();
    if block.kind == InlineBlockKind::Query {
        docs.sort_by(|left, right| left.title().cmp(right.title()).then(left.id.cmp(&right.id)));
    }
    let rows: Vec<Sprint17Row> = docs
        .iter()
        .map(|doc| row(doc.title(), block.kind.as_str()))
        .collect();
    let titles = docs
        .iter()
        .map(|doc| doc.title())
        .collect::<Vec<_>>()
        .join(",");
    let summary = format!("page:{page_title}|{}:{titles}", block.kind.as_str());
    let bridge = window.global::<Sprint17Bridge>();
    bridge.set_page_title(page_title.into());
    bridge.set_inline_kind(block.kind.as_str().into());
    bridge.set_inline_titles(titles.into());
    bridge.set_inline_rows(model(rows));
    bridge.set_inline_summary(summary.into());
}

pub fn publish_saved(window: &CentralShell, record: &SavedViewRecord, device: &DeviceDisplay) {
    let bridge = window.global::<Sprint17Bridge>();
    bridge.set_saved_view_id(record.view_id.clone().into());
    bridge.set_saved_filters(filters_label(&record.filters).into());
    bridge.set_saved_sorts(sorts_label(&record.sorts).into());
    bridge.set_saved_columns(record.columns.join(",").into());
    bridge.set_device_density(device.density.clone().into());
    bridge.set_device_icons(device.show_icons);
    refresh_saved_summary(window);
}

pub fn publish_links(window: &CentralShell, object_title: &str, panel: &ObjectLinkPanel) {
    let links: Vec<Sprint17Row> = panel
        .links
        .iter()
        .map(|doc| row(doc.title(), "link"))
        .collect();
    let backlinks: Vec<Sprint17Row> = panel
        .backlinks
        .iter()
        .map(|doc| row(doc.title(), "backlink"))
        .collect();
    let link_titles = panel
        .links
        .iter()
        .map(|doc| doc.title())
        .collect::<Vec<_>>()
        .join(",");
    let backlink_titles = panel
        .backlinks
        .iter()
        .map(|doc| doc.title())
        .collect::<Vec<_>>()
        .join(",");
    let summary = format!("object:{object_title}|links:{link_titles}|backlinks:{backlink_titles}");
    let bridge = window.global::<Sprint17Bridge>();
    bridge.set_link_object(object_title.into());
    bridge.set_link_rows(model(links));
    bridge.set_backlink_rows(model(backlinks));
    bridge.set_links_summary(summary.into());
}

pub fn wire_inline_toggle(
    window: &CentralShell,
    vault: Rc<RefCell<VaultManager>>,
    page_id: String,
    query_id: String,
    collection_id: String,
) {
    let weak = window.as_weak();
    let vault = Rc::downgrade(&vault);
    window
        .global::<Sprint17Bridge>()
        .on_toggle_inline_block(move || {
            let Some(window) = weak.upgrade() else {
                return;
            };
            let Some(vault) = Weak::upgrade(&vault) else {
                return;
            };
            let page_title = window
                .global::<Sprint17Bridge>()
                .get_page_title()
                .to_string();
            let current = window
                .global::<Sprint17Bridge>()
                .get_inline_kind()
                .to_string();
            let next = if current == InlineBlockKind::Collection.as_str() {
                InlineBlockKind::Query
            } else {
                InlineBlockKind::Collection
            };
            let source = match next {
                InlineBlockKind::Query => query_id.as_str(),
                InlineBlockKind::Collection => collection_id.as_str(),
            };
            let rows = {
                let vault = vault.borrow_mut();
                if vault.set_page_inline_block(&page_id, next, source).is_err() {
                    return;
                }
                vault.page_inline_rows(&page_id, Some(&QueryCapability::owner()))
            };
            if let Ok(rows) = rows {
                publish_inline(&window, &page_title, &rows);
            }
        });
}

pub fn wire_saved_view(window: &CentralShell, vault: Rc<RefCell<VaultManager>>) {
    let weak = window.as_weak();
    // Hold the vault weakly so exclusive vault locks release when owners drop,
    // even if Slint keeps the callback alive across event-loop teardown.
    let vault = Rc::downgrade(&vault);
    window
        .global::<Sprint17Bridge>()
        .on_cycle_device_display(move || {
            let Some(window) = weak.upgrade() else {
                return;
            };
            let Some(vault) = Weak::upgrade(&vault) else {
                return;
            };
            let view_id = window
                .global::<Sprint17Bridge>()
                .get_saved_view_id()
                .to_string();
            let current = window
                .global::<Sprint17Bridge>()
                .get_device_density()
                .to_string();
            let next = if current == "compact" {
                "comfortable"
            } else {
                "compact"
            };
            if !view_id.is_empty() {
                let mut display = vault
                    .borrow()
                    .device_display(&view_id)
                    .unwrap_or_else(|_| DeviceDisplay::on_device_default());
                display.density = next.to_string();
                let _ = vault.borrow_mut().set_device_display(&view_id, &display);
            }
            window
                .global::<Sprint17Bridge>()
                .set_device_density(SharedString::from(next));
            refresh_saved_summary(&window);
        });
}

pub fn wire_graph_home(window: &CentralShell, vault: Rc<RefCell<VaultManager>>, space_id: String) {
    let weak = window.as_weak();
    let vault = Rc::downgrade(&vault);
    window
        .global::<Sprint17Bridge>()
        .on_use_graph_as_home(move || {
            let Some(vault) = Weak::upgrade(&vault) else {
                return;
            };
            let _ = vault.borrow_mut().set_space_home_graph(&space_id);
            let Some(window) = weak.upgrade() else {
                return;
            };
            let edges = window
                .global::<Sprint17Bridge>()
                .get_graph_edges_summary()
                .to_string();
            let bridge = window.global::<Sprint17Bridge>();
            bridge.set_graph_is_home(true);
            bridge.set_graph_summary(graph_summary(true, &edges).into());
        });
}

/// Fills the sprint 17 surface from an explicit vault. Not mounted in navigation;
/// tests that need the demo panel call this after `show_sprint17`.
pub fn publish_sprint17(window: &CentralShell, vault: &VaultManager) -> Result<(), VaultError> {
    let owner = QueryCapability::owner();
    let queries = vault.query_objects(SPACE, Some(&ObjectType::Query), &[], Some(&owner))?;
    if let Some(query) = queries.first() {
        let rows = vault.list_view(&query.id, Some(&owner))?;
        publish_list(window, &rows);
        let days = vault.calendar_view(&query.id, db_core::DUE_DATE_KEY, Some(&owner))?;
        publish_calendar(window, db_core::DUE_DATE_KEY, &days);
    }
    let graph = vault.link_graph(SPACE, Some(&owner))?;
    let is_home = vault.space_home_kind(SPACE)?.as_deref() == Some("graph");
    publish_graph(window, is_home, &graph.edges);
    let pages = vault.query_objects(SPACE, Some(&ObjectType::Page), &[], Some(&owner))?;
    if let Some(page) = pages
        .iter()
        .find(|page| page.public_properties.contains_key("inline_block"))
    {
        if let Ok(rows) = vault.page_inline_rows(&page.id, Some(&owner)) {
            publish_inline(window, page.title(), &rows);
        }
    }
    let views = vault.query_objects(SPACE, Some(&ObjectType::View), &[], Some(&owner))?;
    if let Some(view) = views.first() {
        let record = vault.read_shared_view(&view.id)?;
        let device = vault.device_display(&view.id)?;
        publish_saved(window, &record, &device);
    }
    Ok(())
}

fn refresh_saved_summary(window: &CentralShell) {
    let bridge = window.global::<Sprint17Bridge>();
    let icons = if bridge.get_device_icons() { "1" } else { "0" };
    let summary = format!(
        "filters:{}|sorts:{}|columns:{}|device:{},icons:{}",
        bridge.get_saved_filters(),
        bridge.get_saved_sorts(),
        bridge.get_saved_columns(),
        bridge.get_device_density(),
        icons
    );
    bridge.set_saved_summary(summary.into());
}

fn graph_summary(is_home: bool, edges: &str) -> String {
    let home = if is_home { "graph" } else { "off" };
    format!("home:{home}|{edges}")
}

fn filters_label(filters: &[FilterPredicate]) -> String {
    filters
        .iter()
        .map(predicate_label)
        .collect::<Vec<_>>()
        .join(",")
}

fn predicate_label(predicate: &FilterPredicate) -> String {
    let operator = match predicate.operator {
        FilterOperator::Eq => "=",
        FilterOperator::NotEq => "!=",
        FilterOperator::Contains => "~",
        FilterOperator::Gt => ">",
        FilterOperator::Lt => "<",
        FilterOperator::Gte => ">=",
        FilterOperator::Lte => "<=",
        FilterOperator::In => "in",
    };
    format!(
        "{}{operator}{}",
        predicate.property_key,
        value_label(&predicate.value)
    )
}

fn sorts_label(sorts: &[SortRule]) -> String {
    sorts
        .iter()
        .map(|rule| {
            let order = match rule.order {
                SortOrder::Asc => "asc",
                SortOrder::Desc => "desc",
            };
            format!("{}:{order}", rule.property_key)
        })
        .collect::<Vec<_>>()
        .join(",")
}

fn value_label(value: &PropertyValue) -> String {
    match value {
        PropertyValue::Text(text) | PropertyValue::Select(text) => text.clone(),
        PropertyValue::Number(number) => format!("{number}"),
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
