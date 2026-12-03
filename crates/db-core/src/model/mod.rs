//! Object-document model helpers.
//!
//! - Sprint 38 (`ENG.VLT.330`): types, properties, options, and members as objects.
//! - Sprint 39: views, links, dates, and files as objects.

pub mod dates;
pub mod file_object;
pub mod links;
pub mod member_object;
pub mod migrate39;
pub mod option_object;
pub mod property_object;
pub mod query;
pub mod type_object;
pub mod values;
pub mod view;

pub use dates::DateObject;
pub use file_object::FileObjectMeta;
pub use member_object::{member_public_key, member_role, MEMBER_KIND};
pub use option_object::{option_color, option_name, option_order, option_property_id, OPTION_KIND};
pub use property_object::{
    property_format_of, property_is_system, property_key_of, property_name_of, PROPERTY_KIND,
};
pub use type_object::{
    type_featured_properties, type_full_width, type_icon, type_is_system, type_key_of,
    type_layout_of, type_name, type_panel_properties, type_plural_name, TYPE_KIND,
};
pub use values::{
    coerce_legacy_property_value, layout_type_from_slug, layout_type_slug, property_format_slug,
    property_format_token, read_bool_prop, read_id_list_prop, read_string_prop, write_id_list_prop,
    SYSTEM_PROPERTY_KEYS, SYSTEM_PROPERTY_SPECS,
};
pub use view::{
    CardSize, Condition, FilterTree, FilterValue, RelativeDate, SortRule, Summary, ViewColumn,
    ViewContext, ViewDef, ViewGroup, ViewLayout, ViewResult,
};
