use db_core::types::{
    ExtensionCapabilityManifest, ObjectDoc, ObjectId, ObjectType, PropertyValue, SpaceId,
    Visibility,
};

mod mcp;
mod schemas;
mod slash;
mod views;

pub use mcp::{BillbotError, BillbotMcpRegistry, GenerateInvoiceRequest, GENERATE_INVOICE};
pub use schemas::inject_invoice_schemas;
pub use slash::{parse_invoice_slash, InvoiceSlashEmbed, INVOICE_SLASH};
pub use views::{
    format_cents, invoice_object, invoice_total_cents, mount_invoice_preview, unpaid_invoices,
    InvoiceBoardRow, MountedInvoiceBoard, UnpaidInvoicesWidget,
};

pub fn generate_invoice_from_time_blocks(
    invoice_id: impl Into<ObjectId>,
    space_id: impl Into<SpaceId>,
    invoice_number: &str,
    client_id: &str,
    hourly_rate_cents: i64,
    billable_minutes: u32,
    issued_at_ms: i64,
) -> ObjectDoc {
    let total_cents = (i64::from(billable_minutes) * hourly_rate_cents) / 60;
    let mut doc = ObjectDoc::new(
        invoice_id,
        space_id,
        ObjectType::Invoice,
        Visibility::Private,
    );
    doc.public_properties.insert(
        "invoice_number".to_string(),
        PropertyValue::Text(invoice_number.to_string()),
    );
    doc.public_properties.insert(
        "client_id".to_string(),
        PropertyValue::Object(client_id.to_string()),
    );
    doc.public_properties.insert(
        "total_cents".to_string(),
        PropertyValue::Number(total_cents as f64),
    );
    doc.public_properties.insert(
        "status".to_string(),
        PropertyValue::Select("Draft".to_string()),
    );
    doc.public_properties.insert(
        "issued_at".to_string(),
        PropertyValue::DateTime(issued_at_ms),
    );
    doc
}

pub fn capability_manifest() -> ExtensionCapabilityManifest {
    ExtensionCapabilityManifest {
        extension_id: "tool-billbot".to_string(),
        name: "BillBot 1099 Invoicing Engine".to_string(),
        version: "0.1.0".to_string(),
        is_connector: false,
        wasm_cid: None,
        allowed_read_types: vec![ObjectType::TimeBlock, ObjectType::Person],
        allowed_emit_types: vec![ObjectType::Invoice],
        allowed_domains: vec![],
        required_packs: vec!["pack-freelance-ops".to_string()],
        required_ucan_capabilities: vec!["object/read".to_string(), "object/write".to_string()],
    }
}
