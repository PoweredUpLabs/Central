use db_core::types::{
    ExtensionCapabilityManifest, ObjectDoc, ObjectType, PropertyValue,
};

pub fn record_topic_vote(doc: &mut ObjectDoc, is_upvote: bool) -> i64 {
    let key = if is_upvote { "upvotes" } else { "downvotes" };
    let current = doc
        .public_properties
        .get(key)
        .and_then(PropertyValue::as_number)
        .unwrap_or(0.0) as i64;
    let updated = current + 1;
    doc.public_properties
        .insert(key.to_string(), PropertyValue::Number(updated as f64));

    let up = doc
        .public_properties
        .get("upvotes")
        .and_then(PropertyValue::as_number)
        .unwrap_or(0.0) as i64;
    let down = doc
        .public_properties
        .get("downvotes")
        .and_then(PropertyValue::as_number)
        .unwrap_or(0.0) as i64;
    up - down
}

pub fn capability_manifest() -> ExtensionCapabilityManifest {
    ExtensionCapabilityManifest {
        extension_id: "tool-community-engine".to_string(),
        name: "Axiom Decentralized Discourse & Voting Engine".to_string(),
        version: "0.1.0".to_string(),
        is_connector: false,
        wasm_cid: None,
        allowed_read_types: vec![ObjectType::VotingTopic],
        allowed_emit_types: vec![ObjectType::VotingTopic],
        allowed_domains: vec![],
        required_ucan_capabilities: vec!["object/read".to_string(), "object/write".to_string()],
    }
}
