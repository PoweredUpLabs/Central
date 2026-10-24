use db_core::types::{
    ExtensionCapabilityManifest, ObjectDoc, ObjectId, ObjectType, PropertyValue, SpaceId,
    Visibility,
};

pub fn create_radial_time_block(
    block_id: impl Into<ObjectId>,
    space_id: impl Into<SpaceId>,
    label: &str,
    start_minute_24h: u16,
    duration_minutes: u16,
    billable: bool,
) -> ObjectDoc {
    let mut doc = ObjectDoc::new(block_id, space_id, ObjectType::TimeBlock, Visibility::Private);
    doc.public_properties
        .insert("label".to_string(), PropertyValue::Text(label.to_string()));
    doc.public_properties.insert(
        "start_minute_24h".to_string(),
        PropertyValue::Number(f64::from(start_minute_24h % 1440)),
    );
    doc.public_properties.insert(
        "duration_minutes".to_string(),
        PropertyValue::Number(f64::from(duration_minutes)),
    );
    doc.public_properties
        .insert("billable".to_string(), PropertyValue::Boolean(billable));
    doc
}

pub fn capability_manifest() -> ExtensionCapabilityManifest {
    ExtensionCapabilityManifest {
        extension_id: "tool-time-engine".to_string(),
        name: "24h Radial Time-Blocking Engine".to_string(),
        version: "0.1.0".to_string(),
        is_connector: false,
        wasm_cid: None,
        allowed_read_types: vec![ObjectType::Task, ObjectType::TimeBlock],
        allowed_emit_types: vec![ObjectType::TimeBlock],
        allowed_domains: vec![],
        required_ucan_capabilities: vec!["object/read".to_string(), "object/write".to_string()],
    }
}
