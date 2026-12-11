use db_core::types::{
    ExtensionCapabilityManifest, ObjectDoc, ObjectType, PropertyValue, SpaceId, Visibility,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExternalBankFeedItem {
    pub external_id: String,
    pub provider: String,
    pub payee: String,
    pub amount_cents: i64,
    pub posted_at_ms: i64,
}

pub fn ingest_feed_item_to_transaction(
    space_id: impl Into<SpaceId>,
    item: &ExternalBankFeedItem,
) -> ObjectDoc {
    let mut doc = ObjectDoc::new(
        format!("tx-{}-{}", item.provider.to_lowercase(), item.external_id),
        space_id,
        ObjectType::Transaction,
        Visibility::Private,
    );
    doc.public_properties.insert(
        "description".to_string(),
        PropertyValue::Text(item.payee.clone()),
    );
    doc.public_properties.insert(
        "amount_cents".to_string(),
        PropertyValue::Number(item.amount_cents.abs() as f64),
    );
    doc.public_properties.insert(
        "debit_account".to_string(),
        PropertyValue::Text("Expenses:Uncategorized".to_string()),
    );
    doc.public_properties.insert(
        "credit_account".to_string(),
        PropertyValue::Text("Assets:Checking".to_string()),
    );
    doc.public_properties.insert(
        "posted_at".to_string(),
        PropertyValue::DateTime(item.posted_at_ms),
    );
    doc
}

pub fn capability_manifest() -> ExtensionCapabilityManifest {
    ExtensionCapabilityManifest {
        extension_id: "conn-banking-sync".to_string(),
        name: "SimpleFIN / Teller / Plaid Bank Feed Connector".to_string(),
        version: "0.1.0".to_string(),
        is_connector: true,
        wasm_cid: None,
        allowed_read_types: vec![ObjectType::Connector],
        allowed_emit_types: vec![ObjectType::Transaction],
        allowed_domains: vec![
            "bridge.simplefin.org".to_string(),
            "api.teller.io".to_string(),
            "production.plaid.com".to_string(),
        ],
        required_packs: Vec::new(),
        required_ucan_capabilities: vec!["connector/net".to_string(), "object/write".to_string()],
    }
}
