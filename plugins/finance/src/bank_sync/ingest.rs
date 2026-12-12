//! Feed items to ledger objects (`PLG.BNK.610.201.DSK`), moved here from Central's core
//! (`conn-banking-sync`, `installed-surfaces::banking`) and fixed:
//!
//! - Each bank account becomes a BudgetAccount (`TOL.LDG` schema) with path
//!   `Assets:<Org>:<Account>`, or `Liabilities:` for cards and loans.
//! - The sign decides the entry (the old code took `abs()` and booked everything as spending):
//!   an outflow debits `Expenses:Uncategorized` and credits the account; an inflow debits the
//!   account and credits `Income:Uncategorized`. `amount_cents` is the size of the entry.
//! - The dedupe key is `plg.bnk.tx.<provider>.<account id>.<transaction id>`, so one
//!   transaction id in two accounts makes two objects.

use std::collections::BTreeMap;

use central_plugin_sdk::{Host, ObjectQuery};
use serde_json::{json, Value};

use super::{AccountClass, BankAccount, BankError, Change, FeedItem, FetchResult};

/// The Space bank objects go into.
pub const SPACE: &str = "space-personal-vault";
pub const ACCOUNT_TYPE: &str = "budget_account";
pub const TRANSACTION_TYPE: &str = "transaction";
pub const EXPENSES: &str = "Expenses:Uncategorized";
pub const INCOME: &str = "Income:Uncategorized";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct IngestReport {
    pub new_accounts: usize,
    pub added: usize,
    pub updated: usize,
    pub removed: usize,
}

pub fn account_key(provider: &str, account_id: &str) -> String {
    format!("plg.bnk.acct.{provider}.{account_id}")
}

pub fn transaction_key(provider: &str, account_id: &str, transaction_id: &str) -> String {
    format!("plg.bnk.tx.{provider}.{account_id}.{transaction_id}")
}

/// `Assets:<Org>:<Account>` or `Liabilities:<Org>:<Account>`. Colons in names would add levels,
/// so they become dashes.
pub fn account_path(account: &BankAccount) -> String {
    let part = |s: &str| {
        let t = s.replace(':', "-");
        let t = t.trim();
        if t.is_empty() {
            "Bank".to_string()
        } else {
            t.to_string()
        }
    };
    let root = match account.class {
        AccountClass::Asset => "Assets",
        AccountClass::Liability => "Liabilities",
    };
    format!("{root}:{}:{}", part(&account.org), part(&account.name))
}

/// Debit account, credit account and entry size for one signed amount.
pub fn entry(path: &str, amount_cents: i64) -> (String, String, i64) {
    if amount_cents < 0 {
        (EXPENSES.to_string(), path.to_string(), -amount_cents)
    } else {
        (path.to_string(), INCOME.to_string(), amount_cents)
    }
}

/// Writes one fetch into the Space. Safe to run again: known accounts and transactions are
/// updated, not duplicated.
pub fn ingest(
    host: &dyn Host,
    provider: &str,
    fetch: &FetchResult,
) -> Result<IngestReport, BankError> {
    let store = |e: central_plugin_sdk::HostError| BankError::Store(e.to_string());
    let mut report = IngestReport::default();

    let mut accounts = keyed(host, ACCOUNT_TYPE).map_err(store)?;
    let mapped = mapped_paths(host).map_err(store)?;
    let mut paths: BTreeMap<String, String> = BTreeMap::new();
    for account in &fetch.accounts {
        let key = account_key(provider, &account.id);
        // A path the user picked in Map bank accounts (`PLG.BNK.410.401.DSK`) wins.
        let path = mapped
            .get(&key)
            .cloned()
            .unwrap_or_else(|| account_path(account));
        let kind = match account.class {
            AccountClass::Asset => "asset",
            AccountClass::Liability => "liability",
        };
        let props = props([
            ("name", json!(account.name)),
            ("account_path", json!(path)),
            ("account_kind", json!(kind)),
            ("currency", json!(account.currency)),
        ]);
        match accounts.get(&key) {
            Some(id) => host.update_properties(id, props).map_err(store)?,
            None => {
                let mut props = props;
                props.insert("title".into(), json!(account.name));
                props.insert("opening_balance_cents".into(), json!(0));
                props.insert("surface_key".into(), json!(key));
                let id = host
                    .create_object(SPACE, ACCOUNT_TYPE, props)
                    .map_err(store)?;
                accounts.insert(key, id);
                report.new_accounts += 1;
            }
        }
        paths.insert(account.id.clone(), path);
    }

    let mut transactions = keyed(host, TRANSACTION_TYPE).map_err(store)?;
    for change in &fetch.changes {
        match change {
            Change::Added(item) | Change::Modified(item) => {
                let key = transaction_key(provider, &item.account_id, &item.transaction_id);
                let path = match paths.get(&item.account_id) {
                    Some(p) => p.clone(),
                    None => stored_path(host, provider, &item.account_id)?,
                };
                let props = transaction_props(item, &path);
                match transactions.get(&key) {
                    Some(id) => {
                        host.update_properties(id, props).map_err(store)?;
                        report.updated += 1;
                    }
                    None => {
                        let mut props = props;
                        props.insert("surface_key".into(), json!(key));
                        let id = host
                            .create_object(SPACE, TRANSACTION_TYPE, props)
                            .map_err(store)?;
                        transactions.insert(key, id);
                        report.added += 1;
                    }
                }
            }
            Change::Removed {
                account_id,
                transaction_id,
            } => {
                let key = transaction_key(provider, account_id, transaction_id);
                if let Some(id) = transactions.get(&key) {
                    // The SDK has no delete; the bank withdrew it, so it is marked and kept.
                    host.update_properties(id, props([("status", json!("Removed"))]))
                        .map_err(store)?;
                    report.removed += 1;
                }
            }
        }
    }
    Ok(report)
}

fn transaction_props(item: &FeedItem, path: &str) -> BTreeMap<String, Value> {
    let (debit, credit, size) = entry(path, item.amount_cents);
    let title = if item.payee.trim().is_empty() {
        item.memo.clone()
    } else {
        item.payee.clone()
    };
    props([
        ("title", json!(title)),
        ("description", json!(title)),
        ("memo", json!(item.memo)),
        ("amount_cents", json!(size)),
        ("debit_account", json!(debit)),
        ("credit_account", json!(credit)),
        ("posted_at", json!(item.posted_at_ms)),
        ("currency", json!(item.currency)),
        ("status", json!("Posted")),
    ])
}

fn props<const N: usize>(pairs: [(&str, Value); N]) -> BTreeMap<String, Value> {
    pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect()
}

/// `surface_key` → the `mapped_path` the user picked, for bank accounts that have one.
fn mapped_paths(
    host: &dyn Host,
) -> Result<BTreeMap<String, String>, central_plugin_sdk::HostError> {
    Ok(host
        .query(&ObjectQuery::of_type(ACCOUNT_TYPE))?
        .into_iter()
        .filter_map(|o| {
            let key = o.properties.get("surface_key")?.as_str()?.to_string();
            let path = o
                .properties
                .get("mapped_path")?
                .as_str()?
                .trim()
                .to_string();
            (key.starts_with("plg.bnk.") && !path.is_empty()).then_some((key, path))
        })
        .collect())
}

/// `surface_key` → object id for every object of a type this plugin made.
fn keyed(
    host: &dyn Host,
    type_key: &str,
) -> Result<BTreeMap<String, String>, central_plugin_sdk::HostError> {
    Ok(host
        .query(&ObjectQuery::of_type(type_key))?
        .into_iter()
        .filter_map(|o| {
            let key = o.properties.get("surface_key")?.as_str()?.to_string();
            key.starts_with("plg.bnk.").then_some((key, o.id))
        })
        .collect())
}

fn stored_path(host: &dyn Host, provider: &str, account_id: &str) -> Result<String, BankError> {
    let key = account_key(provider, account_id);
    host.query(&ObjectQuery::of_type(ACCOUNT_TYPE))
        .map_err(|e| BankError::Store(e.to_string()))?
        .into_iter()
        .find(|o| o.properties.get("surface_key").and_then(Value::as_str) == Some(&key))
        .and_then(|o| {
            o.properties
                .get("account_path")
                .and_then(Value::as_str)
                .map(str::to_string)
        })
        .ok_or_else(|| BankError::BadReply(format!("transaction for unknown account {account_id}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bank_sync::test_host::TestHost;

    fn item(account: &str, tx: &str, cents: i64) -> Change {
        Change::Added(FeedItem {
            account_id: account.into(),
            transaction_id: tx.into(),
            amount_cents: cents,
            currency: "USD".into(),
            posted_at_ms: 1_700_000_000_000,
            payee: format!("Payee {tx}"),
            memo: String::new(),
        })
    }

    fn account(id: &str, name: &str, class: AccountClass) -> BankAccount {
        BankAccount {
            id: id.into(),
            name: name.into(),
            org: "Demo: Bank".into(),
            currency: "USD".into(),
            class,
        }
    }

    fn get<'a>(o: &'a central_plugin_sdk::ObjectSnapshot, key: &str) -> &'a Value {
        o.properties.get(key).unwrap_or(&Value::Null)
    }

    /// Dewey: `PLG.BNK.610.201.DSK`
    #[test]
    fn plg_bnk_610_201_ingest_feed_into_ledger_objects() {
        let host = TestHost::default();
        let fetch = FetchResult {
            accounts: vec![
                account("A1", "Checking", AccountClass::Asset),
                account("A2", "Visa", AccountClass::Liability),
            ],
            changes: vec![
                item("A1", "T1", 1234),  // inflow
                item("A1", "T2", -1234), // outflow
                item("A2", "T1", -500),  // same id, other account
            ],
            ..FetchResult::default()
        };

        let first = ingest(&host, "simplefin", &fetch).unwrap();
        assert_eq!(first.new_accounts, 2);
        assert_eq!(first.added, 3);

        // Accounts: BudgetAccount objects with ledger paths.
        let accounts = host.of_type(ACCOUNT_TYPE);
        let paths: Vec<&Value> = accounts.iter().map(|a| get(a, "account_path")).collect();
        assert_eq!(
            paths,
            [
                &json!("Assets:Demo- Bank:Checking"),
                &json!("Liabilities:Demo- Bank:Visa")
            ]
        );
        assert_eq!(get(&accounts[1], "account_kind"), &json!("liability"));

        // Signs: an inflow of 12.34 debits the account and credits income; an outflow is the
        // reverse with expenses. The entry size is positive either way.
        let txs = host.of_type(TRANSACTION_TYPE);
        let by_key = |k: &str| {
            txs.iter()
                .find(|t| get(t, "surface_key") == &json!(k))
                .unwrap_or_else(|| panic!("no {k}"))
        };
        let inflow = by_key("plg.bnk.tx.simplefin.A1.T1");
        assert_eq!(get(inflow, "amount_cents").as_f64(), Some(1234.0));
        assert_eq!(
            get(inflow, "debit_account"),
            &json!("Assets:Demo- Bank:Checking")
        );
        assert_eq!(get(inflow, "credit_account"), &json!(INCOME));
        let outflow = by_key("plg.bnk.tx.simplefin.A1.T2");
        assert_eq!(get(outflow, "amount_cents").as_f64(), Some(1234.0));
        assert_eq!(get(outflow, "debit_account"), &json!(EXPENSES));
        assert_eq!(
            get(outflow, "credit_account"),
            &json!("Assets:Demo- Bank:Checking")
        );
        // Same transaction id in two accounts: two objects.
        let card = by_key("plg.bnk.tx.simplefin.A2.T1");
        assert_eq!(
            get(card, "credit_account"),
            &json!("Liabilities:Demo- Bank:Visa")
        );
        assert_eq!(txs.len(), 3);

        // Dedupe: a second run updates, never duplicates.
        let second = ingest(&host, "simplefin", &fetch).unwrap();
        assert_eq!(
            (second.new_accounts, second.added, second.updated),
            (0, 0, 3)
        );
        assert_eq!(host.of_type(TRANSACTION_TYPE).len(), 3);
        assert_eq!(host.of_type(ACCOUNT_TYPE).len(), 2);

        // Modified and removed (Plaid's sync lists), with no accounts in the fetch.
        let later = FetchResult {
            changes: vec![
                Change::Modified(FeedItem {
                    amount_cents: -999,
                    ..match item("A1", "T2", 0) {
                        Change::Added(f) => f,
                        _ => unreachable!(),
                    }
                }),
                Change::Removed {
                    account_id: "A2".into(),
                    transaction_id: "T1".into(),
                },
            ],
            ..FetchResult::default()
        };
        let third = ingest(&host, "simplefin", &later).unwrap();
        assert_eq!((third.updated, third.removed), (1, 1));
        let txs = host.of_type(TRANSACTION_TYPE);
        let t2 = txs
            .iter()
            .find(|t| get(t, "surface_key") == &json!("plg.bnk.tx.simplefin.A1.T2"))
            .unwrap();
        assert_eq!(get(t2, "amount_cents").as_f64(), Some(999.0));
        let card = txs
            .iter()
            .find(|t| get(t, "surface_key") == &json!("plg.bnk.tx.simplefin.A2.T1"))
            .unwrap();
        assert_eq!(get(card, "status"), &json!("Removed"));
    }
}
