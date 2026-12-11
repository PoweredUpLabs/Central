//! Type objects (`system/type`).

use crate::model::values::{
    object_layout_from_slug, object_layout_slug, read_bool_prop, read_id_list_prop,
    read_string_prop,
};
use crate::types::{
    HeaderPosition, ObjectDoc, ObjectId, ObjectLayout, ObjectType, PropertiesViewMode,
    PropertyValue,
};

pub const TYPE_KIND: ObjectType = ObjectType::TypeObject;

pub fn type_key_of(doc: &ObjectDoc) -> Option<String> {
    read_string_prop(doc, "key")
}

pub fn type_name(doc: &ObjectDoc) -> String {
    read_string_prop(doc, "name")
        .or_else(|| read_string_prop(doc, "title"))
        .unwrap_or_else(|| "Untitled".to_string())
}

pub fn type_plural_name(doc: &ObjectDoc) -> String {
    read_string_prop(doc, "plural_name").unwrap_or_else(|| format!("{}s", type_name(doc)))
}

pub fn type_icon(doc: &ObjectDoc) -> String {
    read_string_prop(doc, "icon").unwrap_or_else(|| "extension".to_string())
}

pub fn type_layout_of(doc: &ObjectDoc) -> ObjectLayout {
    read_string_prop(doc, "layout")
        .map(|slug| object_layout_from_slug(&slug))
        .unwrap_or(ObjectLayout::Basic)
}

pub fn type_featured_properties(doc: &ObjectDoc) -> Vec<ObjectId> {
    read_id_list_prop(doc, "featured_properties")
}

pub fn type_panel_properties(doc: &ObjectDoc) -> Vec<ObjectId> {
    read_id_list_prop(doc, "panel_properties")
}

/// Header position stored on the type object; Left when unset.
pub fn type_header_position(doc: &ObjectDoc) -> HeaderPosition {
    read_string_prop(doc, "header_position")
        .and_then(|slug| HeaderPosition::from_slug(&slug))
        .unwrap_or(HeaderPosition::Left)
}

/// Properties view stored on the type object; Line when unset.
pub fn type_properties_view(doc: &ObjectDoc) -> PropertiesViewMode {
    read_string_prop(doc, "properties_view")
        .and_then(|slug| PropertiesViewMode::from_slug(&slug))
        .unwrap_or(PropertiesViewMode::Line)
}

pub fn type_full_width(doc: &ObjectDoc) -> bool {
    read_bool_prop(doc, "full_width")
}

pub fn type_is_system(doc: &ObjectDoc) -> bool {
    read_bool_prop(doc, "is_system")
}

pub fn type_is_hidden(doc: &ObjectDoc) -> bool {
    read_bool_prop(doc, "hidden")
}

pub fn layout_value(layout: &ObjectLayout) -> PropertyValue {
    PropertyValue::Text(object_layout_slug(layout).to_string())
}
