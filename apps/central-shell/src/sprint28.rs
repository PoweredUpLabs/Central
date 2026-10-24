//! Sprint 28 shell bindings. Values come from the vault APIs in `db_core::sprint28`.

use slint::ComponentHandle;

use crate::{CentralWin11Shell, Sprint28Bridge};

/// Strings the sprint 28 surface shows. Each Dewey control reads one field.
#[derive(Debug, Clone, Default)]
pub struct Sprint28Surface {
    pub view_copy: String,
    pub view_search: String,
    pub batch_edit: String,
    pub kanban_cover: String,
    pub gallery_play: String,
    pub list_properties: String,
    pub calendar_drag: String,
    pub calendar_create: String,
    pub graph_controls: String,
    pub anchor_filter: String,
    pub manual_order: String,
    pub drop_view: String,
    pub timeline: String,
    pub matrix: String,
    pub spreadsheet: String,
    pub select_options: String,
    pub collection_limit: String,
    pub reuse: String,
    pub primary_face: String,
    pub bare_link: String,
    pub saved_search: String,
}

pub fn publish_sprint28(window: &CentralWin11Shell, surface: &Sprint28Surface) {
    let bridge = window.global::<Sprint28Bridge>();
    bridge.set_view_copy(surface.view_copy.as_str().into());
    bridge.set_view_search(surface.view_search.as_str().into());
    bridge.set_batch_edit(surface.batch_edit.as_str().into());
    bridge.set_kanban_cover(surface.kanban_cover.as_str().into());
    bridge.set_gallery_play(surface.gallery_play.as_str().into());
    bridge.set_list_properties(surface.list_properties.as_str().into());
    bridge.set_calendar_drag(surface.calendar_drag.as_str().into());
    bridge.set_calendar_create(surface.calendar_create.as_str().into());
    bridge.set_graph_controls(surface.graph_controls.as_str().into());
    bridge.set_anchor_filter(surface.anchor_filter.as_str().into());
    bridge.set_manual_order(surface.manual_order.as_str().into());
    bridge.set_drop_view(surface.drop_view.as_str().into());
    bridge.set_timeline(surface.timeline.as_str().into());
    bridge.set_matrix(surface.matrix.as_str().into());
    bridge.set_spreadsheet(surface.spreadsheet.as_str().into());
    bridge.set_select_options(surface.select_options.as_str().into());
    bridge.set_collection_limit(surface.collection_limit.as_str().into());
    bridge.set_reuse(surface.reuse.as_str().into());
    bridge.set_primary_face(surface.primary_face.as_str().into());
    bridge.set_bare_link(surface.bare_link.as_str().into());
    bridge.set_saved_search(surface.saved_search.as_str().into());
}
