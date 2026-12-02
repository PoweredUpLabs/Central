//! Select option objects (`system/option`).

use crate::model::values::read_string_prop;
use crate::types::{ObjectDoc, ObjectType};

pub const OPTION_KIND: ObjectType = ObjectType::OptionObject;

pub fn option_property_id(doc: &ObjectDoc) -> Option<String> {
    read_string_prop(doc, "property_id")
}

pub fn option_name(doc: &ObjectDoc) -> String {
    read_string_prop(doc, "name")
        .or_else(|| read_string_prop(doc, "title"))
        .unwrap_or_else(|| "Untitled".to_string())
}

pub fn option_color(doc: &ObjectDoc) -> String {
    read_string_prop(doc, "color").unwrap_or_else(|| "gray".to_string())
}

pub fn option_order(doc: &ObjectDoc) -> String {
    read_string_prop(doc, "order").unwrap_or_else(|| "a0".to_string())
}
