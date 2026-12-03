use db_core::schema::{SchemaRegistry, SchemaValidationError};
use db_core::types::{
    ObjectType, PropertyKind, PropertyValue, SortOrder, SpaceConfig, ViewLayoutMode, Visibility,
};
use tool_ledger_finance::{
    activate_ledger_in_space, budget_account_object, budget_account_type, format_cents,
    inject_ledger_schemas, mount_double_entry_ledger, mount_receipt_inspector, net_worth_budget,
    receipt_object, AccountKind, BudgetAccountSnapshot, DoubleEntryPosting, LedgerError,
    LedgerMcpRegistry, CATEGORIZE_TRANSACTIONS,
};

fn personal_vault() -> SpaceConfig {
    SpaceConfig {
        space_id: "space-personal-vault".to_string(),
        name: "Personal Vault".to_string(),
        visibility: Visibility::Private,
        owner_pubkey: "ed25519:local".to_string(),
        ucan_root_cid: "bafy-local".to_string(),
        relay_url: None,
        installed_packs: vec!["pack-journal".to_string()],
    }
}

fn posting(
    id: &str,
    description: &str,
    debit: &str,
    credit: &str,
    cents: i64,
    posted_at_ms: i64,
) -> DoubleEntryPosting {
    DoubleEntryPosting {
        transaction_id: id.to_string(),
        description: description.to_string(),
        debit_account: debit.to_string(),
        credit_account: credit.to_string(),
        debit_cents: cents,
        credit_cents: cents,
        posted_at_ms,
    }
}

/// Dewey: `TOL.LDG.010.201.DSK`
#[test]
fn tol_ldg_010_201_ledger_finance_manifest_space_activation() {
    let mut space = personal_vault();
    let activation = activate_ledger_in_space(&mut space);
    assert!(activation.active);
    assert_eq!(activation.space_id, "space-personal-vault");
    assert_eq!(activation.space_name, "Personal Vault");
    assert_eq!(activation.manifest.extension_id, "tool-ledger-finance");
    assert_eq!(activation.manifest.name, "Actual-Style Double-Entry Ledger");
    assert!(!activation.manifest.is_connector);
    assert!(activation
        .manifest
        .allowed_read_types
        .contains(&ObjectType::Transaction));
    assert!(activation
        .manifest
        .allowed_read_types
        .contains(&ObjectType::Receipt));
    assert_eq!(
        activation.accessible_value(),
        "tool-ledger-finance|Personal Vault|active"
    );
    assert_eq!(
        space.installed_packs,
        vec![
            "pack-journal".to_string(),
            "tool-ledger-finance".to_string()
        ]
    );

    activate_ledger_in_space(&mut space);
    assert_eq!(
        space
            .installed_packs
            .iter()
            .filter(|pack| pack.as_str() == "tool-ledger-finance")
            .count(),
        1
    );
}

/// Dewey: `TOL.LDG.110.201.DSK`
#[test]
fn tol_ldg_110_201_inject_transaction_budget_receipt_schemas() {
    let mut registry = SchemaRegistry::default();
    assert!(registry.get(&ObjectType::Transaction).is_none());
    let summary = inject_ledger_schemas(&mut registry);
    assert_eq!(summary, "Transaction|BudgetAccount|Receipt");
    assert!(registry.get(&ObjectType::Transaction).is_some());
    assert!(registry.get(&ObjectType::Receipt).is_some());
    assert!(registry.get(&budget_account_type()).is_some());

    let transaction = posting(
        "txn-cloud",
        "Cloud hosting",
        "Expenses:Software",
        "Assets:Checking",
        12_500,
        1_000,
    )
    .to_transaction_object("space-personal-vault")
    .unwrap();
    registry.validate(&transaction).unwrap();

    let budget = budget_account_object(
        "budget-software",
        "space-personal-vault",
        "Software",
        "Expenses:Software",
        AccountKind::Expense,
        0,
        Some(200_000),
    );
    registry.validate(&budget).unwrap();

    let mut missing_name = budget.clone();
    missing_name.public_properties.remove("name");
    assert!(matches!(
        registry.validate(&missing_name),
        Err(SchemaValidationError::MissingRequiredProperty { .. })
    ));

    let mut bad_kind = budget.clone();
    bad_kind.public_properties.insert(
        "account_kind".to_string(),
        PropertyValue::Select("checking".to_string()),
    );
    assert!(matches!(
        registry.validate(&bad_kind),
        Err(SchemaValidationError::InvalidPropertyKind { .. })
    ));

    let receipt = receipt_object(
        "receipt-northwind",
        "space-personal-vault",
        "Northwind Market",
        4_820,
        "b3receiptscan",
    );
    registry.validate(&receipt).unwrap();

    let kind = registry
        .get(&budget_account_type())
        .unwrap()
        .properties
        .iter()
        .find(|property| property.key == "account_kind")
        .unwrap();
    match &kind.kind {
        PropertyKind::Select(options) => {
            assert_eq!(
                options,
                &["asset", "liability", "equity", "income", "expense"]
                    .into_iter()
                    .map(str::to_string)
                    .collect::<Vec<_>>()
            );
        }
        PropertyKind::Text
        | PropertyKind::Number
        | PropertyKind::Boolean
        | PropertyKind::DateTime
        | PropertyKind::MultiSelect(_)
        | PropertyKind::Relation(_)
        | PropertyKind::CidAttachment => panic!("account_kind must be a select"),
    }
}

/// Dewey: `TOL.LDG.210.201.DSK`
#[test]
fn tol_ldg_210_201_mount_double_entry_ledger() {
    let older = posting(
        "txn-cloud",
        "Cloud hosting",
        "Expenses:Software",
        "Assets:Checking",
        12_500,
        1_000,
    );
    let newer = posting(
        "txn-rack",
        "Hardware rack",
        "Expenses:Hardware",
        "Assets:Checking",
        4_000,
        2_000,
    );
    let mounted = mount_double_entry_ledger("space-personal-vault", &[older, newer]).unwrap();
    assert_eq!(mounted.view.layout_mode, ViewLayoutMode::DoubleEntryLedger);
    assert_eq!(mounted.view.view_id, "tol-ldg-ledger:space-personal-vault");
    assert_eq!(mounted.view.space_id, "space-personal-vault");
    assert_eq!(mounted.view.target_type, Some(ObjectType::Transaction));
    assert_eq!(mounted.view.sorts.len(), 1);
    assert_eq!(mounted.view.sorts[0].property_key, "posted_at");
    assert_eq!(mounted.view.sorts[0].order, SortOrder::Desc);
    assert!(mounted.is_balanced);
    assert_eq!(mounted.total_debits_cents, 16_500);
    assert_eq!(mounted.total_credits_cents, 16_500);
    assert_eq!(mounted.rows[0].description, "Hardware rack");
    assert_eq!(mounted.rows[0].amount_label, "$40.00");
    assert_eq!(
        mounted.accessible_value(),
        "balanced|Expenses:Hardware|Assets:Checking|4000|rows:2"
    );

    let one = mount_double_entry_ledger(
        "space-personal-vault",
        &[posting(
            "txn-cloud",
            "Cloud hosting",
            "Expenses:Software",
            "Assets:Checking",
            12_500,
            1_700_000_000_000,
        )],
    )
    .unwrap();
    assert_eq!(
        one.accessible_value(),
        "balanced|Expenses:Software|Assets:Checking|12500|rows:1"
    );

    let mut unbalanced = posting(
        "txn-bad",
        "Broken",
        "Expenses:Software",
        "Assets:Checking",
        10,
        1,
    );
    unbalanced.credit_cents = 4;
    assert_eq!(
        mount_double_entry_ledger("space-personal-vault", &[unbalanced]).unwrap_err(),
        LedgerError::UnbalancedEntry {
            debit_cents: 10,
            credit_cents: 4,
        }
    );
}

/// Dewey: `TOL.LDG.220.201.DSK`
#[test]
fn tol_ldg_220_201_mount_receipt_inspector() {
    let receipt = receipt_object(
        "receipt-northwind",
        "space-personal-vault",
        "Northwind Market",
        4_820,
        "b3receiptscan",
    );
    let mounted = mount_receipt_inspector("space-personal-vault", &receipt).unwrap();
    assert_eq!(mounted.view.layout_mode, ViewLayoutMode::ReceiptInspector);
    assert_eq!(mounted.view.view_id, "tol-ldg-receipt:space-personal-vault");
    assert_eq!(mounted.receipt_id, "receipt-northwind");
    assert_eq!(mounted.total_label, "$48.20");
    assert_eq!(format_cents(4_820), "$48.20");
    assert_eq!(
        mounted.accessible_value(),
        "Northwind Market|4820|b3receiptscan"
    );

    let mut note = receipt.clone();
    note.object_type = ObjectType::Note;
    assert_eq!(
        mount_receipt_inspector("space-personal-vault", &note).unwrap_err(),
        LedgerError::NotAReceipt
    );
}

/// Dewey: `TOL.LDG.310.101.DSK`
#[test]
fn tol_ldg_310_101_net_worth_budget_bento() {
    let card = net_worth_budget(&[
        BudgetAccountSnapshot {
            name: "Checking".to_string(),
            kind: AccountKind::Asset,
            balance_cents: 1_000_000,
            budget_limit_cents: None,
        },
        BudgetAccountSnapshot {
            name: "Card".to_string(),
            kind: AccountKind::Liability,
            balance_cents: 100_000,
            budget_limit_cents: None,
        },
        BudgetAccountSnapshot {
            name: "Software".to_string(),
            kind: AccountKind::Expense,
            balance_cents: 50_000,
            budget_limit_cents: Some(200_000),
        },
        BudgetAccountSnapshot {
            name: "Salary".to_string(),
            kind: AccountKind::Income,
            balance_cents: 80_000,
            budget_limit_cents: None,
        },
    ]);
    assert_eq!(card.assets_cents, 1_000_000);
    assert_eq!(card.liabilities_cents, 100_000);
    assert_eq!(card.net_worth_cents, 900_000);
    assert_eq!(card.budget_cents, 200_000);
    assert_eq!(card.spent_cents, 50_000);
    assert_eq!(card.remaining_cents, 150_000);
    assert_eq!(format_cents(card.net_worth_cents), "$9000.00");
    assert_eq!(
        card.accessible_value(),
        "net:900000|budget:200000|remaining:150000"
    );
}

/// Dewey: `TOL.LDG.510.501.DSK`
#[test]
fn tol_ldg_510_501_register_categorize_transactions() {
    let mut registry = LedgerMcpRegistry::default();
    let cloud = posting(
        "txn-cloud",
        "Cloud hosting",
        "Expenses:Software",
        "Assets:Checking",
        12_500,
        1_000,
    );
    assert!(registry.registered_tool_names().is_empty());
    assert_eq!(
        registry
            .categorize_transactions(std::slice::from_ref(&cloud))
            .unwrap_err(),
        LedgerError::ToolNotRegistered {
            tool: CATEGORIZE_TRANSACTIONS,
        }
    );

    registry.register_categorize_transactions();
    assert_eq!(
        registry.registered_tool_names(),
        vec![CATEGORIZE_TRANSACTIONS]
    );
    let outcome = registry.categorize_transactions(&[cloud]).unwrap();
    assert_eq!(outcome.tool, "categorize_transactions");
    assert!(outcome.transactions[0].tax_deductible_1099);
    assert_eq!(outcome.transactions[0].category, "Software");
    assert_eq!(
        outcome.accessible_value(),
        "categorize_transactions|Software|1099:yes"
    );

    let groceries = posting(
        "txn-food",
        "Weekly groceries",
        "Expenses:Groceries",
        "Assets:Checking",
        4_820,
        2_000,
    );
    let groceries = registry.categorize_transactions(&[groceries]).unwrap();
    assert_eq!(groceries.transactions[0].category, "Groceries");
    assert!(!groceries.transactions[0].tax_deductible_1099);
    assert_eq!(
        groceries.accessible_value(),
        "categorize_transactions|Groceries|1099:no"
    );

    let transfer = posting(
        "txn-move",
        "Move to savings",
        "Assets:Savings",
        "Assets:Checking",
        1_000,
        3_000,
    );
    let transfer = registry.categorize_transactions(&[transfer]).unwrap();
    assert_eq!(transfer.transactions[0].category, "Uncategorized");
    assert!(!transfer.transactions[0].tax_deductible_1099);
}
