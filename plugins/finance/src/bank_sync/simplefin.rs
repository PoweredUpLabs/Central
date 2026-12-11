//! SimpleFIN (`PLG.BNK.410.201.DSK`). The user pastes a setup token, which is Base64 of a claim
//! URL. One POST to it returns an Access URL with Basic Auth credentials inside, and the token is
//! then spent. Accounts and transactions come from `GET {access}/accounts?version=2`.
//!
//! Protocol: <https://www.simplefin.org/protocol.html>. The claim and access URLs must be https.
//! Hosts under `simplefin.org` are used silently; any other host needs the user's yes first,
//! because a pasted token is untrusted input and the protocol lets banks run their own servers.

use std::sync::Arc;

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use serde_json::Value;

use super::{
    parse_cents, AccountClass, BankAccount, BankError, BankProvider, Change, FeedItem, FetchResult,
    HttpRequest, HttpTransport, SplitUrl,
};

/// `plugin.toml` provider id.
pub const ID: &str = "simplefin";
/// The only host family used without asking.
pub const TRUSTED_DOMAIN: &str = "simplefin.org";

/// Decodes a setup token to its claim URL. Whitespace and URL-safe Base64 are accepted.
pub fn decode_token(token: &str) -> Result<SplitUrl, BankError> {
    let compact: String = token.chars().filter(|c| !c.is_whitespace()).collect();
    if compact.is_empty() {
        return Err(BankError::BadToken("it is empty".into()));
    }
    let normal = compact.replace('-', "+").replace('_', "/");
    let padded = match normal.len() % 4 {
        2 => format!("{normal}=="),
        3 => format!("{normal}="),
        _ => normal,
    };
    let bytes = STANDARD
        .decode(padded.as_bytes())
        .map_err(|_| BankError::BadToken("it is not Base64".into()))?;
    let text = String::from_utf8(bytes)
        .map_err(|_| BankError::BadToken("it does not hold a URL".into()))?;
    SplitUrl::parse(&text).map_err(|_| BankError::BadToken("it does not hold a URL".into()))
}

/// True when `host` is `simplefin.org` or one of its subdomains.
pub fn is_trusted_host(host: &str) -> bool {
    host == TRUSTED_DOMAIN || host.ends_with(&format!(".{TRUSTED_DOMAIN}"))
}

/// https always; the host must be under `simplefin.org` or the one the user approved.
pub fn check_host(url: &SplitUrl, approved_host: Option<&str>) -> Result<(), BankError> {
    if !url.is_https() {
        return Err(BankError::NotHttps);
    }
    if is_trusted_host(&url.host) || approved_host == Some(url.host.as_str()) {
        Ok(())
    } else {
        Err(BankError::HostNeedsApproval(url.host.clone()))
    }
}

/// Claims a setup token and returns the Access URL. The caller stores it in the secret store
/// and nowhere else.
pub fn claim(
    token: &str,
    approved_host: Option<&str>,
    transport: &dyn HttpTransport,
) -> Result<String, BankError> {
    let claim_url = decode_token(token)?;
    check_host(&claim_url, approved_host)?;
    let reply = transport
        .send(&HttpRequest::post(claim_url.public(), None).header("Content-Length", "0"))?;
    match reply.status {
        200..=299 => {}
        403 => return Err(BankError::TokenCompromised),
        status => return Err(BankError::Provider(format!("claim answered {status}"))),
    }
    let access = reply.body.trim().to_string();
    let parsed =
        SplitUrl::parse(&access).map_err(|_| BankError::BadReply("no Access URL".into()))?;
    if parsed.user.is_none() {
        return Err(BankError::BadReply(
            "the Access URL has no credentials".into(),
        ));
    }
    // The Access URL must pass the same host check as the token, so a claim server can't point
    // the app at a third host.
    check_host(&parsed, approved_host)?;
    Ok(access)
}

/// A claimed SimpleFIN connection.
pub struct SimpleFin {
    access: SplitUrl,
    transport: Arc<dyn HttpTransport>,
}

impl SimpleFin {
    pub fn new(
        access_url: &str,
        approved_host: Option<&str>,
        transport: Arc<dyn HttpTransport>,
    ) -> Result<Self, BankError> {
        let access = SplitUrl::parse(access_url)?;
        check_host(&access, approved_host)?;
        Ok(Self { access, transport })
    }

    fn get_accounts(&self, query: &str) -> Result<Value, BankError> {
        let base = self.access.public();
        let url = format!("{}/accounts?version=2{query}", base.trim_end_matches('/'));
        let user = self.access.user.clone().unwrap_or_default();
        let pass = self.access.password.clone().unwrap_or_default();
        let auth = STANDARD.encode(format!("{user}:{pass}"));
        let reply = self
            .transport
            .send(&HttpRequest::get(url).header("Authorization", format!("Basic {auth}")))?;
        match reply.status {
            200..=299 => {}
            402 => return Err(BankError::PaymentRequired),
            403 => return Err(BankError::NeedsReconnect),
            status => return Err(BankError::Provider(format!("accounts answered {status}"))),
        }
        serde_json::from_str(&reply.body).map_err(|e| BankError::BadReply(e.to_string()))
    }
}

impl BankProvider for SimpleFin {
    fn id(&self) -> &'static str {
        ID
    }

    fn list_accounts(&self) -> Result<Vec<BankAccount>, BankError> {
        let body = self.get_accounts("&balances-only=1")?;
        Ok(read_feed(&body)?.accounts)
    }

    fn fetch_transactions(&self, since_ms: i64, until_ms: i64) -> Result<FetchResult, BankError> {
        let query = format!(
            "&start-date={}&end-date={}",
            since_ms.div_euclid(1000),
            until_ms.div_euclid(1000)
        );
        read_feed(&self.get_accounts(&query)?)
    }

    /// SimpleFIN has no revoke call: the user disables the token at the Bridge.
    fn disconnect(&self) -> Result<(), BankError> {
        Ok(())
    }
}

/// Maps an `/accounts` reply (protocol v1 or v2) to accounts, posted transactions and the
/// errors the app must show. Pending transactions are skipped: their ids are not stable.
pub fn read_feed(body: &Value) -> Result<FetchResult, BankError> {
    let mut out = FetchResult::default();
    for key in ["errlist", "errors"] {
        for e in body
            .get(key)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let text = match e {
                Value::String(s) => s.clone(),
                other => other
                    .get("msg")
                    .or_else(|| other.get("message"))
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string(),
            };
            if !text.trim().is_empty() {
                out.messages.push(text);
            }
        }
    }
    let connections = body.get("connections").and_then(Value::as_array);
    let org_of = |account: &Value| -> String {
        if let Some(name) = account.pointer("/org/name").and_then(Value::as_str) {
            return name.to_string();
        }
        let conn = account.get("conn_id").and_then(Value::as_str);
        connections
            .into_iter()
            .flatten()
            .find(|c| c.get("conn_id").and_then(Value::as_str) == conn && conn.is_some())
            .and_then(|c| c.get("name").or_else(|| c.get("org_name")))
            .and_then(Value::as_str)
            .unwrap_or("Bank")
            .to_string()
    };
    let accounts = body
        .get("accounts")
        .and_then(Value::as_array)
        .ok_or_else(|| BankError::BadReply("no accounts list".into()))?;
    for a in accounts {
        let id = text(a, "id").ok_or_else(|| BankError::BadReply("account without id".into()))?;
        let name = text(a, "name").unwrap_or_else(|| id.clone());
        let currency = text(a, "currency").unwrap_or_else(|| "USD".into());
        out.accounts.push(BankAccount {
            id: id.clone(),
            class: class_of(&name),
            name,
            org: org_of(a),
            currency: currency.clone(),
        });
        for t in a
            .get("transactions")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let posted = t.get("posted").and_then(Value::as_i64).unwrap_or(0);
            if t.get("pending").and_then(Value::as_bool) == Some(true) || posted <= 0 {
                continue;
            }
            let tx_id = text(t, "id")
                .ok_or_else(|| BankError::BadReply("transaction without id".into()))?;
            let amount = match t.get("amount") {
                Some(Value::String(s)) => parse_cents(s)?,
                Some(Value::Number(n)) => parse_cents(&n.to_string())?,
                _ => return Err(BankError::BadReply("transaction without amount".into())),
            };
            let description = text(t, "description").unwrap_or_default();
            out.changes.push(Change::Added(FeedItem {
                account_id: id.clone(),
                transaction_id: tx_id,
                amount_cents: amount,
                currency: currency.clone(),
                posted_at_ms: posted.saturating_mul(1000),
                payee: text(t, "payee")
                    .filter(|p| !p.trim().is_empty())
                    .unwrap_or_else(|| description.clone()),
                memo: text(t, "memo").unwrap_or(description),
            }));
        }
    }
    Ok(out)
}

fn text(v: &Value, key: &str) -> Option<String> {
    match v.get(key)? {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

/// SimpleFIN gives no account type. Names that say card, credit or loan are liabilities;
/// everything else is an asset. The user can change the BudgetAccount afterwards.
fn class_of(name: &str) -> AccountClass {
    let n = name.to_ascii_lowercase();
    if ["credit", "card", "loan", "mortgage"]
        .iter()
        .any(|w| n.contains(w))
    {
        AccountClass::Liability
    } else {
        AccountClass::Asset
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bank_sync::FixtureTransport;

    fn token_for(url: &str) -> String {
        STANDARD.encode(url)
    }

    /// Dewey: `PLG.BNK.410.201.DSK`
    #[test]
    fn plg_bnk_410_201_simplefin_claim_and_fetch() {
        // Fake credentials only: nothing here is a real token or Access URL.
        let claim_url = "https://beta-bridge.simplefin.org/simplefin/claim/FAKE-CLAIM";
        let access = "https://fakeuser:fakepass@beta-bridge.simplefin.org/simplefin";
        let http = Arc::new(FixtureTransport::new());
        http.on("POST", claim_url, 200, access)
            .on("POST", claim_url, 403, "");

        // Claim: POST once, get the Access URL; a second claim is refused as compromised.
        let token = token_for(claim_url);
        assert_eq!(claim(&token, None, http.as_ref()).unwrap(), access);
        assert_eq!(
            claim(&token, None, http.as_ref()),
            Err(BankError::TokenCompromised)
        );
        assert!(BankError::TokenCompromised
            .to_string()
            .contains("may be compromised"));

        // Host check: not https, or not simplefin.org without a yes, is refused before any call.
        let before = http.requests().len();
        assert_eq!(
            claim(
                &token_for("http://beta-bridge.simplefin.org/c"),
                None,
                http.as_ref()
            ),
            Err(BankError::NotHttps)
        );
        let other = token_for("https://bank.example.com/claim/x");
        assert_eq!(
            claim(&other, None, http.as_ref()),
            Err(BankError::HostNeedsApproval("bank.example.com".into()))
        );
        assert_eq!(http.requests().len(), before, "refused tokens make no call");
        assert!(matches!(
            claim("not a token!", None, http.as_ref()),
            Err(BankError::BadToken(_))
        ));
        // With the user's yes for that exact host, the claim goes ahead.
        http.on(
            "POST",
            "https://bank.example.com/claim/x",
            200,
            "https://u:p@bank.example.com/sf",
        );
        assert_eq!(
            claim(&other, Some("bank.example.com"), http.as_ref()).unwrap(),
            "https://u:p@bank.example.com/sf"
        );
        // A claim server that answers with a third host is refused too.
        http.on(
            "POST",
            "https://beta-bridge.simplefin.org/simplefin/claim/HOP",
            200,
            "https://u:p@evil.example.net/sf",
        );
        assert_eq!(
            claim(
                &token_for("https://beta-bridge.simplefin.org/simplefin/claim/HOP"),
                None,
                http.as_ref()
            ),
            Err(BankError::HostNeedsApproval("evil.example.net".into()))
        );

        // Fetch: version 2, the window in seconds, Basic auth from the Access URL; pending
        // skipped; errlist reaches the user; signs kept.
        let accounts_url = "https://beta-bridge.simplefin.org/simplefin/accounts";
        http.on(
            "GET",
            accounts_url,
            200,
            r#"{"errlist":[{"code":"con.auth","msg":"Reauthenticate with Demo Bank"}],
                "connections":[{"conn_id":"C1","name":"Demo Bank"}],
                "accounts":[
                  {"id":"A1","name":"Checking","conn_id":"C1","currency":"USD","balance":"10",
                   "transactions":[
                     {"id":"T1","posted":1700000000,"amount":"12.34","description":"Pay"},
                     {"id":"T2","posted":1700000100,"amount":"-5.00","description":"Coffee",
                      "payee":"Cafe"},
                     {"id":"T3","posted":0,"amount":"-1.00","description":"Pending","pending":true}
                   ]},
                  {"id":"A2","name":"Visa Credit Card","org":{"name":"Demo Bank"},
                   "transactions":[{"id":"T1","posted":1700000200,"amount":"-7.5"}]}
                ]}"#,
        );
        // Later calls on the same route: revoked, then payment due.
        http.on("GET", accounts_url, 403, "")
            .on("GET", accounts_url, 402, "");
        let sf = SimpleFin::new(access, None, http.clone()).unwrap();
        let got = sf.fetch_transactions(1_000_000, 1_700_000_999_000).unwrap();
        let req = http.requests().last().cloned().unwrap();
        assert_eq!(
            req.url,
            "https://beta-bridge.simplefin.org/simplefin/accounts?version=2\
             &start-date=1000&end-date=1700000999"
        );
        let auth = STANDARD.encode("fakeuser:fakepass");
        assert!(req
            .headers
            .contains(&("Authorization".into(), format!("Basic {auth}"))));
        assert!(
            !req.url.contains("fakepass"),
            "credentials stay out of URLs"
        );
        assert_eq!(got.messages, ["Reauthenticate with Demo Bank"]);
        assert_eq!(got.accounts.len(), 2);
        assert_eq!(got.accounts[0].org, "Demo Bank");
        assert_eq!(got.accounts[0].class, AccountClass::Asset);
        assert_eq!(got.accounts[1].class, AccountClass::Liability);
        let amounts: Vec<(String, String, i64, String)> = got
            .changes
            .iter()
            .map(|c| match c {
                Change::Added(f) => (
                    f.account_id.clone(),
                    f.transaction_id.clone(),
                    f.amount_cents,
                    f.payee.clone(),
                ),
                other => panic!("{other:?}"),
            })
            .collect();
        assert_eq!(
            amounts,
            [
                ("A1".into(), "T1".into(), 1234, "Pay".into()),
                ("A1".into(), "T2".into(), -500, "Cafe".into()),
                ("A2".into(), "T1".into(), -750, String::new()),
            ]
        );

        // 403 on /accounts: revoked, reconnect. 402: payment.
        assert_eq!(sf.fetch_transactions(0, 1), Err(BankError::NeedsReconnect));
        assert_eq!(sf.fetch_transactions(0, 1), Err(BankError::PaymentRequired));
        assert!(BankError::PaymentRequired.to_string().contains("payment"));
    }
}
