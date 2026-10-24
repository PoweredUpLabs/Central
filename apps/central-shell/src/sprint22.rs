//! Sprint 22 shell bindings. Values come from the vault APIs in `db_core::sprint22`.

use slint::ComponentHandle;

use crate::{CentralWin11Shell, Sprint22Bridge};

/// Strings the sprint 22 surface shows. Each Dewey control reads one field.
#[derive(Debug, Clone, Default)]
pub struct Sprint22Surface {
    pub filter: String,
    pub date_groups: String,
    pub columns: String,
    pub bulk: String,
    pub totals: String,
    pub board: String,
    pub gallery: String,
    pub saved_view: String,
    pub list_row: String,
    pub new_row: String,
    pub beside: String,
    pub collection_order: String,
    pub query_source: String,
    pub calendar_day: String,
    pub view_groups: String,
    pub collection_template: String,
    pub select_option: String,
    pub property_limits: String,
    pub members: String,
    pub text_formats: String,
    pub link_picker: String,
    pub number_bar: String,
    pub bar_ratio: f32,
}

pub fn publish_sprint22(window: &CentralWin11Shell, surface: &Sprint22Surface) {
    let bridge = window.global::<Sprint22Bridge>();
    bridge.set_filter_summary(surface.filter.as_str().into());
    bridge.set_date_summary(surface.date_groups.as_str().into());
    bridge.set_column_summary(surface.columns.as_str().into());
    bridge.set_bulk_summary(surface.bulk.as_str().into());
    bridge.set_totals_summary(surface.totals.as_str().into());
    bridge.set_board_summary(surface.board.as_str().into());
    bridge.set_gallery_summary(surface.gallery.as_str().into());
    bridge.set_saved_summary(surface.saved_view.as_str().into());
    bridge.set_list_summary(surface.list_row.as_str().into());
    bridge.set_create_summary(surface.new_row.as_str().into());
    bridge.set_beside_summary(surface.beside.as_str().into());
    bridge.set_order_summary(surface.collection_order.as_str().into());
    bridge.set_watch_summary(surface.query_source.as_str().into());
    bridge.set_day_summary(surface.calendar_day.as_str().into());
    bridge.set_groups_summary(surface.view_groups.as_str().into());
    bridge.set_collection_template_summary(surface.collection_template.as_str().into());
    bridge.set_option_summary(surface.select_option.as_str().into());
    bridge.set_limit_summary(surface.property_limits.as_str().into());
    bridge.set_member_summary(surface.members.as_str().into());
    bridge.set_text_summary(surface.text_formats.as_str().into());
    bridge.set_link_summary(surface.link_picker.as_str().into());
    bridge.set_bar_summary(surface.number_bar.as_str().into());
    bridge.set_bar_ratio(surface.bar_ratio);
}
