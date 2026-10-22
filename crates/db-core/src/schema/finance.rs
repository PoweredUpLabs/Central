use crate::types::{ObjectType, PropertyDefinition, PropertyKind, TypeSchema};

pub fn transaction_schema() -> TypeSchema {
    TypeSchema {
        object_type: ObjectType::Transaction,
        display_name: "Transaction".to_string(),
        description: "Double-entry ledger transaction record (Actual Budget style)".to_string(),
        properties: vec![
            PropertyDefinition {
                key: "description".to_string(),
                kind: PropertyKind::Text,
                required: true,
                default_private: false,
                description: "Payee or memo description".to_string(),
            },
            PropertyDefinition {
                key: "amount_cents".to_string(),
                kind: PropertyKind::Number,
                required: true,
                default_private: false,
                description: "Signed integer amount in cents (debit/credit balanced)".to_string(),
            },
            PropertyDefinition {
                key: "debit_account".to_string(),
                kind: PropertyKind::Text,
                required: true,
                default_private: false,
                description: "Debit ledger account path (e.g. Expenses:Software)".to_string(),
            },
            PropertyDefinition {
                key: "credit_account".to_string(),
                kind: PropertyKind::Text,
                required: true,
                default_private: false,
                description: "Credit ledger account path (e.g. Assets:Checking)".to_string(),
            },
            PropertyDefinition {
                key: "posted_at".to_string(),
                kind: PropertyKind::DateTime,
                required: true,
                default_private: false,
                description: "Settlement timestamp".to_string(),
            },
            PropertyDefinition {
                key: "tax_deductible_1099".to_string(),
                kind: PropertyKind::Boolean,
                required: false,
                default_private: true,
                description: "Schedule C / 1099 tax deduction flag".to_string(),
            },
            PropertyDefinition {
                key: "receipt_id".to_string(),
                kind: PropertyKind::Relation(ObjectType::Receipt),
                required: false,
                default_private: false,
                description: "Linked Receipt object".to_string(),
            },
        ],
    }
}

pub fn invoice_schema() -> TypeSchema {
    TypeSchema {
        object_type: ObjectType::Invoice,
        display_name: "Invoice".to_string(),
        description: "1099 / freelance contractor billing record".to_string(),
        properties: vec![
            PropertyDefinition {
                key: "invoice_number".to_string(),
                kind: PropertyKind::Text,
                required: true,
                default_private: false,
                description: "Sequential invoice code".to_string(),
            },
            PropertyDefinition {
                key: "client_id".to_string(),
                kind: PropertyKind::Relation(ObjectType::Person),
                required: true,
                default_private: false,
                description: "Billed client or organization".to_string(),
            },
            PropertyDefinition {
                key: "total_cents".to_string(),
                kind: PropertyKind::Number,
                required: true,
                default_private: false,
                description: "Total invoice amount in cents".to_string(),
            },
            PropertyDefinition {
                key: "status".to_string(),
                kind: PropertyKind::Select(vec![
                    "Draft".to_string(),
                    "Sent".to_string(),
                    "Paid".to_string(),
                    "Overdue".to_string(),
                ]),
                required: true,
                default_private: false,
                description: "Invoice lifecycle status".to_string(),
            },
            PropertyDefinition {
                key: "issued_at".to_string(),
                kind: PropertyKind::DateTime,
                required: true,
                default_private: false,
                description: "Invoice issue date".to_string(),
            },
        ],
    }
}

pub fn receipt_schema() -> TypeSchema {
    TypeSchema {
        object_type: ObjectType::Receipt,
        display_name: "Receipt".to_string(),
        description: "Itemized merchant receipt backed by a CAS image/PDF".to_string(),
        properties: vec![
            PropertyDefinition {
                key: "merchant".to_string(),
                kind: PropertyKind::Text,
                required: true,
                default_private: false,
                description: "Merchant name".to_string(),
            },
            PropertyDefinition {
                key: "total_cents".to_string(),
                kind: PropertyKind::Number,
                required: true,
                default_private: false,
                description: "Receipt total in cents".to_string(),
            },
            PropertyDefinition {
                key: "scan_cid".to_string(),
                kind: PropertyKind::CidAttachment,
                required: true,
                default_private: false,
                description: "BLAKE3 CID of receipt scan image".to_string(),
            },
        ],
    }
}
