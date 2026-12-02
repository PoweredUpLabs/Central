use db_core::types::{
    ObjectDoc, ObjectType, PropertyValue, ViewLayoutMode, ViewProperties, Visibility,
};

pub fn format_cents(cents: i64) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let absolute = cents.unsigned_abs();
    format!("{sign}${}.{:02}", absolute / 100, absolute % 100)
}

pub fn invoice_total_cents(doc: &ObjectDoc) -> Option<i64> {
    match doc.public_properties.get("total_cents") {
        Some(PropertyValue::Number(value)) => Some(*value as i64),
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
        | None => None,
    }
}

pub fn invoice_object(
    id: &str,
    space_id: &str,
    invoice_number: &str,
    client_id: &str,
    total_cents: i64,
    status: &str,
    issued_at_ms: i64,
) -> ObjectDoc {
    let mut doc = ObjectDoc::new(id, space_id, ObjectType::Invoice, Visibility::Private);
    doc.public_properties.insert(
        "invoice_number".to_string(),
        PropertyValue::Text(invoice_number.to_string()),
    );
    doc.public_properties.insert(
        "client_id".to_string(),
        PropertyValue::Relation(client_id.to_string()),
    );
    doc.public_properties.insert(
        "total_cents".to_string(),
        PropertyValue::Number(total_cents as f64),
    );
    doc.public_properties.insert(
        "status".to_string(),
        PropertyValue::Select(status.to_string()),
    );
    doc.public_properties.insert(
        "issued_at".to_string(),
        PropertyValue::DateTime(issued_at_ms),
    );
    doc
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvoiceBoardRow {
    pub invoice_id: String,
    pub invoice_number: String,
    pub client_id: String,
    pub total_cents: i64,
    pub total_label: String,
    pub status: String,
    pub unpaid: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MountedInvoiceBoard {
    pub view: ViewProperties,
    pub rows: Vec<InvoiceBoardRow>,
}

impl MountedInvoiceBoard {
    pub fn accessible_value(&self) -> String {
        let number = self
            .rows
            .first()
            .map(|row| row.invoice_number.as_str())
            .unwrap_or("");
        let status = self
            .rows
            .first()
            .map(|row| row.status.as_str())
            .unwrap_or("");
        let total = self.rows.first().map(|row| row.total_cents).unwrap_or(0);
        format!("{number}|{status}|{total}|rows:{}", self.rows.len())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnpaidInvoicesWidget {
    pub count: u32,
    pub total_cents: i64,
    pub amount_label: String,
    pub headline: String,
    pub invoice_numbers: Vec<String>,
}

impl UnpaidInvoicesWidget {
    pub fn accessible_value(&self) -> String {
        format!("count:{}|total:{}", self.count, self.total_cents)
    }
}

pub fn mount_invoice_preview(space_id: &str, invoices: &[ObjectDoc]) -> MountedInvoiceBoard {
    MountedInvoiceBoard {
        view: ViewProperties {
            view_id: format!("tol-bil-invoices:{space_id}"),
            name: "Invoice preview".to_string(),
            space_id: space_id.to_string(),
            layout_mode: ViewLayoutMode::InvoicePreview,
            target_type: Some(ObjectType::Invoice),
            filters: Vec::new(),
            sorts: Vec::new(),
            group_by: None,
        },
        rows: invoice_rows(invoices),
    }
}

pub fn unpaid_invoices(invoices: &[ObjectDoc]) -> UnpaidInvoicesWidget {
    let unpaid: Vec<InvoiceBoardRow> = invoice_rows(invoices)
        .into_iter()
        .filter(|row| row.unpaid)
        .collect();
    let total_cents = unpaid
        .iter()
        .fold(0_i64, |sum, row| sum.saturating_add(row.total_cents));
    let count = u32::try_from(unpaid.len()).unwrap_or(u32::MAX);
    UnpaidInvoicesWidget {
        count,
        total_cents,
        amount_label: format_cents(total_cents),
        headline: format!("{count} unpaid"),
        invoice_numbers: unpaid.into_iter().map(|row| row.invoice_number).collect(),
    }
}

fn invoice_rows(invoices: &[ObjectDoc]) -> Vec<InvoiceBoardRow> {
    invoices
        .iter()
        .filter(|doc| doc.object_type == ObjectType::Invoice)
        .map(|doc| {
            let status = match doc.public_properties.get("status") {
                Some(PropertyValue::Text(value) | PropertyValue::Select(value)) => value.clone(),
                Some(
                    PropertyValue::Number(_)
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
                | None => String::new(),
            };
            let total_cents = invoice_total_cents(doc).unwrap_or(0);
            InvoiceBoardRow {
                invoice_id: doc.id.clone(),
                invoice_number: text_or_relation(doc, "invoice_number"),
                client_id: text_or_relation(doc, "client_id"),
                total_cents,
                total_label: format_cents(total_cents),
                unpaid: !status.eq_ignore_ascii_case("paid"),
                status,
            }
        })
        .collect()
}

fn text_or_relation(doc: &ObjectDoc, key: &str) -> String {
    match doc.public_properties.get(key) {
        Some(PropertyValue::Text(value) | PropertyValue::Select(value)) => value.clone(),
        Some(PropertyValue::Relation(value)) => value.clone(),
        Some(
            PropertyValue::Number(_)
            | PropertyValue::Boolean(_)
            | PropertyValue::DateTime(_)
            | PropertyValue::MultiSelect(_)
            | PropertyValue::CidAttachment(_)
            | PropertyValue::Objects(_)
            | PropertyValue::Url(_)
            | PropertyValue::Email(_)
            | PropertyValue::Phone(_)
            | PropertyValue::Files(_)
            | PropertyValue::MultiValueConflict(_),
        )
        | None => String::new(),
    }
}
