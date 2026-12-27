//! Object-document model helpers.
//!
//! - Sprint 38 (`ENG.VLT.330`): types, properties, options, and members as objects.
//! - Sprint 39: views, links, dates, and files as objects.

pub(crate) mod date_span;
pub use date_span::{is_day_value, timed_value_ms};
pub mod dates;
pub mod file_object;
pub mod links;
pub mod member_object;
pub mod migrate39;
pub mod option_object;
pub mod property_object;
pub mod query;
pub mod task;
pub mod type_object;
pub mod values;
pub mod view;

pub use dates::DateObject;
pub use file_object::FileObjectMeta;
pub use member_object::{member_public_key, member_role, MEMBER_KIND};
pub use option_object::{option_color, option_name, option_order, option_property_id, OPTION_KIND};
pub use property_object::{
    property_format_of, property_is_hidden, property_is_system, property_key_of, property_name_of,
    PROPERTY_KIND,
};
pub use task::{
    canonical_task_status, canonical_task_status_owned, display_property_key, doc_property,
    doc_status, is_hidden_task_property, object_is_done, status_storage_aliases, status_values_eq,
    DUE_DATE_KEY, DUE_DATE_LEGACY_KEY, STATUS_BEFORE_DONE_KEY, TASK_STATUS_BACKLOG,
    TASK_STATUS_DESIGN, TASK_STATUS_DONE, TASK_STATUS_IN_PROGRESS, TASK_STATUS_OPTIONS,
    TASK_STATUS_TODO,
};
pub use type_object::{
    type_featured_properties, type_full_width, type_icon, type_is_hidden, type_is_system,
    type_key_of, type_layout_of, type_name, type_panel_properties, type_plural_name, TYPE_KIND,
};
pub use values::{
    coerce_legacy_property_value, object_layout_from_slug, object_layout_slug,
    property_format_slug, property_format_token, read_bool_prop, read_id_list_prop,
    read_string_prop, write_id_list_prop, SYSTEM_PROPERTY_KEYS,
};
pub use view::{
    CalendarSpan, CardSize, Condition, FilterTree, FilterValue, RelativeDate, SortRule, Summary,
    TimelineScale, ViewColumn, ViewContext, ViewDef, ViewGroup, ViewLayout, ViewResult, ViewWindow,
};
