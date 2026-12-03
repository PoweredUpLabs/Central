//! Space member objects (`system/member`).

use crate::model::values::read_string_prop;
use crate::types::{ObjectDoc, ObjectType};

pub const MEMBER_KIND: ObjectType = ObjectType::MemberObject;

pub fn member_public_key(doc: &ObjectDoc) -> Option<String> {
    read_string_prop(doc, "public_key")
}

pub fn member_role(doc: &ObjectDoc) -> String {
    read_string_prop(doc, "role").unwrap_or_else(|| "member".to_string())
}
