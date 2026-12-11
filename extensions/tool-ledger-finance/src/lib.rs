use db_core::types::{
    ExtensionCapabilityManifest, ObjectDoc, ObjectType, PropertyValue, SpaceId, Visibility,
};
use serde::{Deserialize, Serialize};
use thiserror::Error;

mod mcp;
mod schemas;
mod space;
mod views;

pub use mcp::{
    CategorizeTransactionsOutcome, CategorizedTransaction, LedgerMcpRegistry,
    CATEGORIZE_TRANSACTIONS,
};
pub use schemas::{
    budget_account_object, budget_account_schema, budget_account_type, inject_ledger_schemas,
    AccountKind,
};
pub use space::{activate_ledger_in_space, LedgerSpaceActivation};
pub use views::{
    format_cents, mount_double_entry_ledger, mount_receipt_inspector, net_worth_budget,
    receipt_object, BudgetAccountSnapshot, LedgerEntryRow, MountedDoubleEntryLedger,
    MountedReceiptInspector, NetWorthBudgetCard,
};

#[derive(Debug, Error, PartialEq, Eq)]
pub enum LedgerError {
    #[error("unbalanced double-entry transaction: debit={debit_cents}, credit={credit_cents}")]
    UnbalancedEntry { debit_cents: i64, credit_cents: i64 },
    #[error("mcp tool is not registered: {tool}")]
    ToolNotRegistered { tool: &'static str },
    #[error("receipt inspector expected a receipt object")]
    NotAReceipt,
    #[error("receipt is missing {field}")]
    MissingReceiptField { field: &'static str },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DoubleEntryPosting {
    pub transaction_id: String,
    pub description: String,
    pub debit_account: String,
    pub credit_account: String,
    pub debit_cents: i64,
    pub credit_cents: i64,
    pub posted_at_ms: i64,
}

impl DoubleEntryPosting {
    pub fn validate_balanced(&self) -> Result<i64, LedgerError> {
        if self.debit_cents != self.credit_cents || self.debit_cents <= 0 {
            return Err(LedgerError::UnbalancedEntry {
                debit_cents: self.debit_cents,
                credit_cents: self.credit_cents,
            });
        }
        Ok(self.debit_cents)
    }

    pub fn auto_categorize_1099(&self) -> bool {
        let desc = self.description.to_lowercase();
        self.debit_account.starts_with("Expenses:")
            && (desc.contains("cloud")
                || desc.contains("hosting")
                || desc.contains("software")
                || desc.contains("hardware")
                || desc.contains("contractor"))
    }

    pub fn to_transaction_object(
        &self,
        space_id: impl Into<SpaceId>,
    ) -> Result<ObjectDoc, LedgerError> {
        let amount_cents = self.validate_balanced()?;
        let deductible = self.auto_categorize_1099();

        let mut doc = ObjectDoc::new(
            self.transaction_id.clone(),
            space_id,
            ObjectType::Transaction,
            Visibility::Private,
        );
        doc.public_properties.insert(
            "description".to_string(),
            PropertyValue::Text(self.description.clone()),
        );
        doc.public_properties.insert(
            "amount_cents".to_string(),
            PropertyValue::Number(amount_cents as f64),
        );
        doc.public_properties.insert(
            "debit_account".to_string(),
            PropertyValue::Text(self.debit_account.clone()),
        );
        doc.public_properties.insert(
            "credit_account".to_string(),
            PropertyValue::Text(self.credit_account.clone()),
        );
        doc.public_properties.insert(
            "posted_at".to_string(),
            PropertyValue::DateTime(self.posted_at_ms),
        );
        doc.private_properties.insert(
            "tax_deductible_1099".to_string(),
            PropertyValue::Boolean(deductible),
        );
        Ok(doc)
    }
}

pub fn capability_manifest() -> ExtensionCapabilityManifest {
    ExtensionCapabilityManifest {
        extension_id: "tool-ledger-finance".to_string(),
        name: "Actual-Style Double-Entry Ledger".to_string(),
        version: "0.1.0".to_string(),
        is_connector: false,
        wasm_cid: None,
        allowed_read_types: vec![ObjectType::Transaction, ObjectType::Receipt],
        allowed_emit_types: vec![ObjectType::Transaction],
        allowed_domains: vec![],
        required_packs: vec!["pack-freelance-ops".to_string()],
        required_ucan_capabilities: vec!["object/read".to_string(), "object/write".to_string()],
    }
}
