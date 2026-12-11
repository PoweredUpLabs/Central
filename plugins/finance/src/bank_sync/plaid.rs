//! Plaid with your own keys (`PLG.BNK.420.201.DSK`). The user is Plaid's customer under Plaid's
//! terms, with their own client ID and secret (Plaid's Trial plan is free for a few logins).
//! Linking uses Hosted Link: `/link/token/create` returns a URL the user opens in the browser,
//! the app polls `/link/token/get` every 3 seconds for up to 10 minutes for the public token,
//! then `/item/public_token/exchange` gives the access token. Transactions come from
//! `/transactions/sync` with a stored cursor; `/item/remove` ends access on disconnect.
//!
//! The client sits behind [`PlaidBackend`] so the later paid relay (its own work item) adds a
//! `Relay` variant and reuses everything else.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{json, Value};

use super::{
    parse_cents, AccountClass, BankAccount, BankError, BankProvider, Change, FeedItem, FetchResult,
    HttpRequest, HttpTransport,
};

/// `plugin.toml` provider id.
pub const ID: &str = "plaid-direct";
/// Hosted Link poll interval and limit.
pub const POLL_EVERY: Duration = Duration::from_secs(3);
pub const POLL_FOR: Duration = Duration::from_secs(10 * 60);

/// Plaid environment: Sandbox for trying it with test banks, Production for real ones.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaidEnv {
    Sandbox,
    Production,
}

impl PlaidEnv {
    pub fn key(self) -> &'static str {
        match self {
            PlaidEnv::Sandbox => "sandbox",
            PlaidEnv::Production => "production",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        match key {
            "sandbox" => Some(PlaidEnv::Sandbox),
            "production" => Some(PlaidEnv::Production),
            _ => None,
        }
    }

    pub fn base_url(self) -> String {
        format!("https://{}.plaid.com", self.key())
    }
}

/// Who answers Plaid calls. Only `Direct` (your own keys) exists here.
#[derive(Clone, PartialEq, Eq)]
pub enum PlaidBackend {
    Direct { client_id: String, secret: String },
}

impl std::fmt::Debug for PlaidBackend {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("PlaidBackend::Direct { .. }")
    }
}

/// What Hosted Link returned once the user finished.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkResult {
    pub public_token: String,
    pub institution: String,
}

pub struct PlaidClient {
    base: String,
    backend: PlaidBackend,
    transport: Arc<dyn HttpTransport>,
}

impl PlaidClient {
    pub fn new(env: PlaidEnv, backend: PlaidBackend, transport: Arc<dyn HttpTransport>) -> Self {
        Self {
            base: env.base_url(),
            backend,
            transport,
        }
    }

    fn post(&self, path: &str, mut body: Value) -> Result<Value, BankError> {
        let PlaidBackend::Direct { client_id, secret } = &self.backend;
        body["client_id"] = json!(client_id);
        body["secret"] = json!(secret);
        let req = HttpRequest::post(format!("{}{path}", self.base), Some(body.to_string()))
            .header("Content-Type", "application/json");
        let reply = self.transport.send(&req)?;
        let value: Value = serde_json::from_str(&reply.body)
            .map_err(|e| BankError::BadReply(format!("{path}: {e}")))?;
        if reply.ok() {
            return Ok(value);
        }
        let code = value
            .get("error_code")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if matches!(
            code,
            "ITEM_LOGIN_REQUIRED" | "ITEM_NOT_FOUND" | "ACCESS_NOT_GRANTED"
        ) {
            return Err(BankError::NeedsReconnect);
        }
        let text = ["display_message", "error_message"]
            .iter()
            .find_map(|k| value.get(*k).and_then(Value::as_str))
            .filter(|t| !t.is_empty())
            .unwrap_or("request failed");
        Err(BankError::Provider(format!("Plaid: {text}")))
    }

    /// Starts Hosted Link. Returns the link token and the URL to open in the browser.
    pub fn create_hosted_link(&self, user_id: &str) -> Result<(String, String), BankError> {
        let v = self.post(
            "/link/token/create",
            json!({
                "client_name": "Central",
                "language": "en",
                "country_codes": ["US", "CA"],
                "user": { "client_user_id": user_id },
                "products": ["transactions"],
                "hosted_link": {}
            }),
        )?;
        let token = str_at(&v, "/link_token")?;
        let url = str_at(&v, "/hosted_link_url")?;
        Ok((token, url))
    }

    /// The public token once the user finished Hosted Link, or `None` while they haven't.
    pub fn link_result(&self, link_token: &str) -> Result<Option<LinkResult>, BankError> {
        let v = self.post("/link/token/get", json!({ "link_token": link_token }))?;
        for session in v
            .get("link_sessions")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let found = session
                .pointer("/results/item_add_results/0")
                .map(|r| (r.get("public_token"), r.pointer("/institution/name")))
                .or_else(|| {
                    session.get("on_success").map(|s| {
                        (
                            s.get("public_token"),
                            s.pointer("/metadata/institution/name"),
                        )
                    })
                });
            if let Some((Some(Value::String(token)), name)) = found {
                return Ok(Some(LinkResult {
                    public_token: token.clone(),
                    institution: name.and_then(Value::as_str).unwrap_or("Plaid").to_string(),
                }));
            }
        }
        Ok(None)
    }

    /// Polls [`Self::link_result`] every `every` until `limit` has passed.
    pub fn wait_for_link(
        &self,
        link_token: &str,
        every: Duration,
        limit: Duration,
        sleep: &dyn Fn(Duration),
    ) -> Result<Option<LinkResult>, BankError> {
        let tries = (limit.as_millis() / every.as_millis().max(1)).max(1);
        for i in 0..tries {
            if let Some(found) = self.link_result(link_token)? {
                return Ok(Some(found));
            }
            if i + 1 < tries {
                sleep(every);
            }
        }
        Ok(None)
    }

    pub fn exchange(&self, public_token: &str) -> Result<String, BankError> {
        let v = self.post(
            "/item/public_token/exchange",
            json!({ "public_token": public_token }),
        )?;
        str_at(&v, "/access_token")
    }

    /// Every change since `cursor`, following `has_more`. Pending transactions are left out:
    /// Plaid replaces them with posted ones, which arrive as `added`.
    pub fn sync(&self, access_token: &str, cursor: Option<&str>) -> Result<FetchResult, BankError> {
        let mut out = FetchResult::default();
        let mut cursor = cursor.map(str::to_string);
        // A guard against a server that always says `has_more`.
        for _ in 0..50 {
            let mut body = json!({ "access_token": access_token, "count": 500 });
            if let Some(c) = &cursor {
                body["cursor"] = json!(c);
            }
            let v = self.post("/transactions/sync", body)?;
            for a in v
                .get("accounts")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                let id = str_at(a, "/account_id")?;
                if out.accounts.iter().any(|x: &BankAccount| x.id == id) {
                    continue;
                }
                let class = match a.get("type").and_then(Value::as_str) {
                    Some("credit" | "loan") => AccountClass::Liability,
                    _ => AccountClass::Asset,
                };
                out.accounts.push(BankAccount {
                    name: a
                        .get("name")
                        .and_then(Value::as_str)
                        .unwrap_or(&id)
                        .to_string(),
                    org: String::new(),
                    currency: a
                        .pointer("/balances/iso_currency_code")
                        .and_then(Value::as_str)
                        .unwrap_or("USD")
                        .to_string(),
                    class,
                    id,
                });
            }
            for (list, modified) in [("added", false), ("modified", true)] {
                for t in v.get(list).and_then(Value::as_array).into_iter().flatten() {
                    if t.get("pending").and_then(Value::as_bool) == Some(true) {
                        continue;
                    }
                    let item = feed_item(t)?;
                    out.changes.push(if modified {
                        Change::Modified(item)
                    } else {
                        Change::Added(item)
                    });
                }
            }
            for t in v
                .get("removed")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                out.changes.push(Change::Removed {
                    account_id: t
                        .get("account_id")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string(),
                    transaction_id: str_at(t, "/transaction_id")?,
                });
            }
            cursor = Some(str_at(&v, "/next_cursor")?);
            if v.get("has_more").and_then(Value::as_bool) != Some(true) {
                break;
            }
        }
        out.next_cursor = cursor;
        Ok(out)
    }

    pub fn remove(&self, access_token: &str) -> Result<(), BankError> {
        self.post("/item/remove", json!({ "access_token": access_token }))
            .map(|_| ())
    }
}

/// Plaid's amounts are positive for money leaving the account; feed items are the reverse.
fn feed_item(t: &Value) -> Result<FeedItem, BankError> {
    let amount = match t.get("amount") {
        Some(Value::Number(n)) => parse_cents(&n.to_string())?,
        Some(Value::String(s)) => parse_cents(s)?,
        _ => return Err(BankError::BadReply("transaction without amount".into())),
    };
    let date = t.get("date").and_then(Value::as_str).unwrap_or_default();
    let name = t
        .get("merchant_name")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .or_else(|| t.get("name").and_then(Value::as_str))
        .unwrap_or_default()
        .to_string();
    Ok(FeedItem {
        account_id: str_at(t, "/account_id")?,
        transaction_id: str_at(t, "/transaction_id")?,
        amount_cents: -amount,
        currency: t
            .get("iso_currency_code")
            .and_then(Value::as_str)
            .unwrap_or("USD")
            .to_string(),
        posted_at_ms: date_ms(date)?,
        memo: t
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
        payee: name,
    })
}

fn str_at(v: &Value, pointer: &str) -> Result<String, BankError> {
    v.pointer(pointer)
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| BankError::BadReply(format!("missing {}", &pointer[1..])))
}

/// `YYYY-MM-DD` to Unix ms at midnight UTC.
pub fn date_ms(date: &str) -> Result<i64, BankError> {
    let bad = || BankError::BadReply(format!("date `{date}`"));
    let mut parts = date.splitn(3, '-').map(|p| p.parse::<i64>());
    let (Some(Ok(y)), Some(Ok(m)), Some(Ok(d))) = (parts.next(), parts.next(), parts.next()) else {
        return Err(bad());
    };
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return Err(bad());
    }
    // Days from civil (Howard Hinnant's algorithm).
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    Ok(days * 86_400_000)
}

/// A linked Plaid Item, as a [`BankProvider`].
pub struct PlaidDirect {
    client: PlaidClient,
    access_token: String,
    cursor: Mutex<Option<String>>,
    institution: String,
}

impl PlaidDirect {
    pub fn new(
        client: PlaidClient,
        access_token: String,
        cursor: Option<String>,
        institution: String,
    ) -> Self {
        Self {
            client,
            access_token,
            cursor: Mutex::new(cursor),
            institution,
        }
    }
}

impl BankProvider for PlaidDirect {
    fn id(&self) -> &'static str {
        ID
    }

    fn list_accounts(&self) -> Result<Vec<BankAccount>, BankError> {
        Ok(self.fetch_transactions(0, 0)?.accounts)
    }

    fn fetch_transactions(&self, _since: i64, _until: i64) -> Result<FetchResult, BankError> {
        let cursor = self.cursor.lock().expect("plaid cursor").clone();
        let mut got = self.client.sync(&self.access_token, cursor.as_deref())?;
        for a in &mut got.accounts {
            a.org = self.institution.clone();
        }
        *self.cursor.lock().expect("plaid cursor") = got.next_cursor.clone();
        Ok(got)
    }

    fn disconnect(&self) -> Result<(), BankError> {
        self.client.remove(&self.access_token)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_convert_to_utc_midnight() {
        assert_eq!(date_ms("1970-01-01").unwrap(), 0);
        assert_eq!(date_ms("2024-03-01").unwrap(), 1_709_251_200_000);
        assert!(date_ms("2024-13-01").is_err());
        assert!(date_ms("soon").is_err());
    }
}
