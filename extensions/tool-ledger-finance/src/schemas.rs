use db_core::schema::finance::{receipt_schema, transaction_schema};
use db_core::schema::SchemaRegistry;
use db_core::types::{
    ObjectDoc, ObjectType, PropertyDefinition, PropertyKind, PropertyValue, Visibility,
};

/// Ledger account class injected with `BudgetAccount`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccountKind {
    Asset,
    Liability,
    Equity,
    Income,
    Expense,
}

impl AccountKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Asset => "asset",
            Self::Liability => "liability",
            Self::Equity => "equity",
            Self::Income => "income",
            Self::Expense => "expense",
        }
    }

    pub fn all() -> [Self; 5] {
        [
            Self::Asset,
            Self::Liability,
            Self::Equity,
            Self::Income,
            Self::Expense,
        ]
    }
}

pub fn budget_account_type() -> ObjectType {
    ObjectType::Custom("budget_account".to_string())
}

pub fn budget_account_schema() -> db_core::types::TypeSchema {
    db_core::types::TypeSchema {
        object_type: budget_account_type(),
        display_name: "BudgetAccount".to_string(),
        description: "Named ledger account with an opening balance and optional spending limit."
            .to_string(),
        properties: vec![
            property("name", PropertyKind::Text, true, "Account display name"),
            property(
                "account_path",
                PropertyKind::Text,
                true,
                "Ledger path such as Assets:Checking or Expenses:Software",
            ),
            property(
                "account_kind",
                PropertyKind::Select(
                    AccountKind::all()
                        .into_iter()
                        .map(|kind| kind.as_str().to_string())
                        .collect(),
                ),
                true,
                "Asset, liability, equity, income, or expense",
            ),
            property(
                "opening_balance_cents",
                PropertyKind::Number,
                true,
                "Opening balance in cents",
            ),
            property(
                "budget_limit_cents",
                PropertyKind::Number,
                false,
                "Optional spending limit in cents for expense accounts",
            ),
        ],
    }
}

pub fn budget_account_object(
    id: &str,
    space_id: &str,
    name: &str,
    account_path: &str,
    kind: AccountKind,
    opening_balance_cents: i64,
    budget_limit_cents: Option<i64>,
) -> ObjectDoc {
    let mut doc = ObjectDoc::new(id, space_id, budget_account_type(), Visibility::Private);
    doc.public_properties
        .insert("name".to_string(), PropertyValue::Text(name.to_string()));
    doc.public_properties.insert(
        "account_path".to_string(),
        PropertyValue::Text(account_path.to_string()),
    );
    doc.public_properties.insert(
        "account_kind".to_string(),
        PropertyValue::Select(kind.as_str().to_string()),
    );
    doc.public_properties.insert(
        "opening_balance_cents".to_string(),
        PropertyValue::Number(opening_balance_cents as f64),
    );
    if let Some(limit) = budget_limit_cents {
        doc.public_properties.insert(
            "budget_limit_cents".to_string(),
            PropertyValue::Number(limit as f64),
        );
    }
    doc
}

/// Registers Transaction, BudgetAccount, and Receipt on a Space schema registry.
pub fn inject_ledger_schemas(registry: &mut SchemaRegistry) -> String {
    let schemas = [
        transaction_schema(),
        budget_account_schema(),
        receipt_schema(),
    ];
    let summary = schemas
        .iter()
        .map(|schema| schema.display_name.as_str())
        .collect::<Vec<_>>()
        .join("|");
    for schema in schemas {
        registry.register(schema);
    }
    summary
}

fn property(
    key: &str,
    kind: PropertyKind,
    required: bool,
    description: &str,
) -> PropertyDefinition {
    PropertyDefinition {
        key: key.to_string(),
        kind,
        required,
        default_private: false,
        description: description.to_string(),
    }
}
