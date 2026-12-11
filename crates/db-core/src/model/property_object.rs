//! Property objects (`system/property`).

use crate::model::values::{
    property_format_slug, property_format_token, read_bool_prop, read_string_prop,
};
use crate::types::{ObjectDoc, ObjectType, PropertyFormat, PropertyValue};

pub const PROPERTY_KIND: ObjectType = ObjectType::PropertyObject;

pub fn property_key_of(doc: &ObjectDoc) -> Option<String> {
    read_string_prop(doc, "key")
}

pub fn property_name_of(doc: &ObjectDoc) -> String {
    read_string_prop(doc, "name")
        .or_else(|| read_string_prop(doc, "title"))
        .unwrap_or_else(|| "Untitled".to_string())
}

pub fn property_format_of(doc: &ObjectDoc) -> PropertyFormat {
    read_string_prop(doc, "format")
        .map(|token| property_format_token(&token))
        .unwrap_or(PropertyFormat::Text)
}

pub fn property_is_system(doc: &ObjectDoc) -> bool {
    read_bool_prop(doc, "is_system")
}

pub fn property_is_hidden(doc: &ObjectDoc) -> bool {
    read_bool_prop(doc, "hidden")
}

pub fn format_value(format: &PropertyFormat) -> PropertyValue {
    PropertyValue::Text(property_format_slug(format).to_string())
}
