use crate::schemas::AccountKind;
use crate::{DoubleEntryPosting, LedgerError};
use db_core::types::{
    Blake3Hash, ObjectDoc, ObjectType, PropertyValue, SortOrder, SortRule, ViewLayoutMode,
    ViewProperties, Visibility,
};

pub fn format_cents(cents: i64) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let absolute = cents.unsigned_abs();
    format!("{sign}${}.{:02}", absolute / 100, absolute % 100)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BudgetAccountSnapshot {
    pub name: String,
    pub kind: AccountKind,
    pub balance_cents: i64,
    pub budget_limit_cents: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetWorthBudgetCard {
    pub assets_cents: i64,
    pub liabilities_cents: i64,
    pub net_worth_cents: i64,
    pub budget_cents: i64,
    pub spent_cents: i64,
    pub remaining_cents: i64,
}

impl NetWorthBudgetCard {
    pub fn accessible_value(&self) -> String {
        format!(
            "net:{}|budget:{}|remaining:{}",
            self.net_worth_cents, self.budget_cents, self.remaining_cents
        )
    }
}

pub fn net_worth_budget(accounts: &[BudgetAccountSnapshot]) -> NetWorthBudgetCard {
    let mut assets_cents = 0_i64;
    let mut liabilities_cents = 0_i64;
    let mut budget_cents = 0_i64;
    let mut spent_cents = 0_i64;
    for account in accounts {
        match account.kind {
            AccountKind::Asset => assets_cents += account.balance_cents,
            AccountKind::Liability => liabilities_cents += account.balance_cents,
            AccountKind::Expense => {
                spent_cents += account.balance_cents;
                if let Some(limit) = account.budget_limit_cents {
                    budget_cents += limit;
                }
            }
            AccountKind::Income | AccountKind::Equity => {}
        }
    }
    NetWorthBudgetCard {
        assets_cents,
        liabilities_cents,
        net_worth_cents: assets_cents - liabilities_cents,
        budget_cents,
        spent_cents,
        remaining_cents: budget_cents - spent_cents,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LedgerEntryRow {
    pub transaction_id: String,
    pub description: String,
    pub debit_account: String,
    pub credit_account: String,
    pub amount_cents: i64,
    pub amount_label: String,
    pub posted_at_ms: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MountedDoubleEntryLedger {
    pub view: ViewProperties,
    pub rows: Vec<LedgerEntryRow>,
    pub total_debits_cents: i64,
    pub total_credits_cents: i64,
    pub is_balanced: bool,
}

impl MountedDoubleEntryLedger {
    pub fn accessible_value(&self) -> String {
        let state = if self.is_balanced {
            "balanced"
        } else {
            "unbalanced"
        };
        let debit = self
            .rows
            .first()
            .map(|row| row.debit_account.as_str())
            .unwrap_or("");
        let credit = self
            .rows
            .first()
            .map(|row| row.credit_account.as_str())
            .unwrap_or("");
        let amount = self.rows.first().map(|row| row.amount_cents).unwrap_or(0);
        format!("{state}|{debit}|{credit}|{amount}|rows:{}", self.rows.len())
    }
}

pub fn mount_double_entry_ledger(
    space_id: &str,
    postings: &[DoubleEntryPosting],
) -> Result<MountedDoubleEntryLedger, LedgerError> {
    let mut rows = Vec::with_capacity(postings.len());
    let mut total_cents = 0_i64;
    for posting in postings {
        let amount_cents = posting.validate_balanced()?;
        total_cents += amount_cents;
        rows.push(LedgerEntryRow {
            transaction_id: posting.transaction_id.clone(),
            description: posting.description.clone(),
            debit_account: posting.debit_account.clone(),
            credit_account: posting.credit_account.clone(),
            amount_cents,
            amount_label: format_cents(amount_cents),
            posted_at_ms: posting.posted_at_ms,
        });
    }
    rows.sort_by_key(|left| std::cmp::Reverse(left.posted_at_ms));
    Ok(MountedDoubleEntryLedger {
        view: mounted_view(
            format!("tol-ldg-ledger:{space_id}"),
            "Double-entry ledger",
            space_id,
            ViewLayoutMode::DoubleEntryLedger,
            ObjectType::Transaction,
            vec![SortRule {
                property_key: "posted_at".to_string(),
                order: SortOrder::Desc,
            }],
        ),
        rows,
        total_debits_cents: total_cents,
        total_credits_cents: total_cents,
        is_balanced: true,
    })
}

#[derive(Debug, Clone, PartialEq)]
pub struct MountedReceiptInspector {
    pub view: ViewProperties,
    pub receipt_id: String,
    pub merchant: String,
    pub total_cents: i64,
    pub total_label: String,
    pub scan_cid: String,
}

impl MountedReceiptInspector {
    pub fn accessible_value(&self) -> String {
        format!("{}|{}|{}", self.merchant, self.total_cents, self.scan_cid)
    }
}

pub fn receipt_object(
    id: &str,
    space_id: &str,
    merchant: &str,
    total_cents: i64,
    scan_cid: &str,
) -> ObjectDoc {
    let mut doc = ObjectDoc::new(id, space_id, ObjectType::Receipt, Visibility::Private);
    doc.public_properties.insert(
        "merchant".to_string(),
        PropertyValue::Text(merchant.to_string()),
    );
    doc.public_properties.insert(
        "total_cents".to_string(),
        PropertyValue::Number(total_cents as f64),
    );
    doc.public_properties.insert(
        "scan_cid".to_string(),
        PropertyValue::CidAttachment(Blake3Hash::from_hex(scan_cid)),
    );
    doc
}

pub fn mount_receipt_inspector(
    space_id: &str,
    receipt: &ObjectDoc,
) -> Result<MountedReceiptInspector, LedgerError> {
    if receipt.object_type != ObjectType::Receipt {
        return Err(LedgerError::NotAReceipt);
    }
    let merchant = required_text(receipt, "merchant")?;
    let total_cents = required_cents(receipt, "total_cents")?;
    let scan_cid = match receipt.public_properties.get("scan_cid") {
        Some(PropertyValue::CidAttachment(cid)) if !cid.as_str().is_empty() => cid.to_string(),
        Some(
            PropertyValue::Text(_)
            | PropertyValue::Number(_)
            | PropertyValue::Boolean(_)
            | PropertyValue::DateTime(_)
            | PropertyValue::Select(_)
            | PropertyValue::MultiSelect(_)
            | PropertyValue::Relation(_)
            | PropertyValue::Objects(_)
            | PropertyValue::Url(_)
            | PropertyValue::Email(_)
            | PropertyValue::Phone(_)
            | PropertyValue::Files(_)
            | PropertyValue::MultiValueConflict(_),
        )
        | Some(PropertyValue::CidAttachment(_))
        | None => {
            return Err(LedgerError::MissingReceiptField { field: "scan_cid" });
        }
    };
    Ok(MountedReceiptInspector {
        view: mounted_view(
            format!("tol-ldg-receipt:{space_id}"),
            "Receipt inspector",
            space_id,
            ViewLayoutMode::ReceiptInspector,
            ObjectType::Receipt,
            Vec::new(),
        ),
        receipt_id: receipt.id.clone(),
        merchant,
        total_cents,
        total_label: format_cents(total_cents),
        scan_cid,
    })
}

fn required_text(doc: &ObjectDoc, key: &'static str) -> Result<String, LedgerError> {
    match doc.public_properties.get(key) {
        Some(PropertyValue::Text(value) | PropertyValue::Select(value)) if !value.is_empty() => {
            Ok(value.clone())
        }
        Some(
            PropertyValue::Text(_)
            | PropertyValue::Select(_)
            | PropertyValue::Number(_)
            | PropertyValue::Boolean(_)
            | PropertyValue::DateTime(_)
            | PropertyValue::MultiSelect(_)
            | PropertyValue::Relation(_)
            | PropertyValue::CidAttachment(_)
            | PropertyValue::Objects(_)
            | PropertyValue::Url(_)
            | PropertyValue::Email(_)
            | PropertyValue::Phone(_)
            | PropertyValue::Files(_)
            | PropertyValue::MultiValueConflict(_),
        )
        | None => Err(LedgerError::MissingReceiptField { field: key }),
    }
}

fn required_cents(doc: &ObjectDoc, key: &'static str) -> Result<i64, LedgerError> {
    match doc.public_properties.get(key) {
        Some(PropertyValue::Number(value)) => Ok(*value as i64),
        Some(
            PropertyValue::Text(_)
            | PropertyValue::Boolean(_)
            | PropertyValue::DateTime(_)
            | PropertyValue::Select(_)
            | PropertyValue::MultiSelect(_)
            | PropertyValue::Relation(_)
            | PropertyValue::CidAttachment(_)
            | PropertyValue::Objects(_)
            | PropertyValue::Url(_)
            | PropertyValue::Email(_)
            | PropertyValue::Phone(_)
            | PropertyValue::Files(_)
            | PropertyValue::MultiValueConflict(_),
        )
        | None => Err(LedgerError::MissingReceiptField { field: key }),
    }
}

fn mounted_view(
    view_id: String,
    name: &str,
    space_id: &str,
    layout_mode: ViewLayoutMode,
    target_type: ObjectType,
    sorts: Vec<SortRule>,
) -> ViewProperties {
    ViewProperties {
        view_id,
        name: name.to_string(),
        space_id: space_id.to_string(),
        layout_mode,
        target_type: Some(target_type),
        filters: Vec::new(),
        sorts,
        group_by: None,
    }
}
