//! Connections and their flows: connect, sync, sync at start, disconnect. Each connection is
//! one Connector object holding the provider id, the secret's name, status, sync bookkeeping
//! and, for Plaid, the transactions cursor. The secret itself is only in the secret store.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use central_plugin_sdk::{Host, ObjectQuery, ObjectSnapshot};
use serde_json::{json, Value};

use super::ingest::{self, IngestReport, SPACE};
use super::plaid::{self, PlaidBackend, PlaidClient, PlaidDirect, PlaidEnv};
use super::schedule::SyncState;
use super::simplefin::{self, SimpleFin};
use super::{secrets, BankError, BankProvider, HttpTransport};

pub const CONNECTOR_TYPE: &str = "system/connector";
const KEY_PREFIX: &str = "plg.bnk.conn.";

/// Connection statuses shown in the panel.
pub mod status {
    pub const CONNECTED: &str = "connected";
    pub const LINKING: &str = "linking";
    pub const NEEDS_RECONNECT: &str = "needs-reconnect";
    pub const PAYMENT_REQUIRED: &str = "payment-required";
    pub const DISCONNECTED: &str = "disconnected";
}

pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
        .unwrap_or(0)
}

/// One bank connection, read from its Connector object.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Connection {
    pub id: String,
    pub object_id: String,
    pub provider: String,
    pub label: String,
    pub status: String,
    /// The last thing the provider or the sync asked the user to read.
    pub message: String,
    pub state: SyncState,
    /// A non-simplefin.org host the user said yes to.
    pub approved_host: Option<String>,
    pub institution: String,
    pub env: String,
    pub cursor: Option<String>,
}

impl Connection {
    fn from_object(o: &ObjectSnapshot) -> Option<Self> {
        let key = text(o, "surface_key")?;
        let id = key.strip_prefix(KEY_PREFIX)?.to_string();
        let num = |k: &str| {
            o.properties
                .get(k)
                .and_then(Value::as_f64)
                .map(|f| f as i64)
        };
        Some(Self {
            id,
            object_id: o.id.clone(),
            provider: text(o, "provider").unwrap_or_default(),
            label: o.title.clone(),
            status: text(o, "status").unwrap_or_default(),
            message: text(o, "message").unwrap_or_default(),
            state: SyncState {
                last_sync_ms: num("last_sync_ms").filter(|v| *v > 0),
                calls_day: num("calls_day").unwrap_or(0),
                calls_today: num("calls_today").unwrap_or(0).clamp(0, 1000) as u32,
            },
            approved_host: text(o, "approved_host").filter(|h| !h.is_empty()),
            institution: text(o, "institution").unwrap_or_default(),
            env: text(o, "plaid_env").unwrap_or_default(),
            cursor: text(o, "cursor").filter(|c| !c.is_empty()),
        })
    }
}

fn text(o: &ObjectSnapshot, key: &str) -> Option<String> {
    o.properties
        .get(key)
        .and_then(Value::as_str)
        .map(str::to_string)
}

/// What a sync did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SyncOutcome {
    pub report: IngestReport,
    pub messages: Vec<String>,
}

/// Bank sync for one host: the panel and app start call this.
pub struct BankSync<'a> {
    host: &'a dyn Host,
    transport: Arc<dyn HttpTransport>,
}

impl<'a> BankSync<'a> {
    pub fn new(host: &'a dyn Host, transport: Arc<dyn HttpTransport>) -> Self {
        Self { host, transport }
    }

    fn store_err(e: central_plugin_sdk::HostError) -> BankError {
        BankError::Store(e.to_string())
    }

    pub fn connections(&self) -> Result<Vec<Connection>, BankError> {
        let rows = self
            .host
            .query(&ObjectQuery::of_type(CONNECTOR_TYPE))
            .map_err(Self::store_err)?;
        Ok(rows.iter().filter_map(Connection::from_object).collect())
    }

    pub fn connection(&self, id: &str) -> Result<Connection, BankError> {
        self.connections()?
            .into_iter()
            .find(|c| c.id == id)
            .ok_or_else(|| BankError::Store(format!("no bank connection {id}")))
    }

    fn create(
        &self,
        id: &str,
        provider: &str,
        label: &str,
        extra: BTreeMap<String, Value>,
    ) -> Result<(), BankError> {
        let mut props: BTreeMap<String, Value> = [
            ("title", json!(label)),
            ("surface_key", json!(format!("{KEY_PREFIX}{id}"))),
            ("provider", json!(provider)),
            // The name only; the value is in the secret store.
            ("secret_name", json!(secrets::secret_name(id))),
            ("status", json!(status::CONNECTED)),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v))
        .collect();
        props.extend(extra);
        self.host
            .create_object(SPACE, CONNECTOR_TYPE, props)
            .map_err(Self::store_err)?;
        Ok(())
    }

    fn save(&self, conn: &Connection) -> Result<(), BankError> {
        let props: BTreeMap<String, Value> = [
            ("status", json!(conn.status)),
            ("message", json!(conn.message)),
            ("last_sync_ms", json!(conn.state.last_sync_ms.unwrap_or(0))),
            ("calls_day", json!(conn.state.calls_day)),
            ("calls_today", json!(conn.state.calls_today)),
            ("institution", json!(conn.institution)),
            ("cursor", json!(conn.cursor.clone().unwrap_or_default())),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v))
        .collect();
        self.host
            .update_properties(&conn.object_id, props)
            .map_err(Self::store_err)
    }

    /// Claims a SimpleFIN setup token, stores the Access URL and runs the first sync.
    /// `approved_host` is a non-simplefin.org host the user said yes to.
    pub fn connect_simplefin(
        &self,
        token: &str,
        approved_host: Option<&str>,
        now: i64,
    ) -> Result<(String, Result<SyncOutcome, BankError>), BankError> {
        let access = simplefin::claim(token, approved_host, self.transport.as_ref())?;
        let id = format!("{}-{now}", simplefin::ID);
        secrets::store(self.host, &id, &access)?;
        let mut extra = BTreeMap::new();
        if let Some(h) = approved_host {
            extra.insert("approved_host".into(), json!(h));
        }
        if let Err(e) = self.create(&id, simplefin::ID, "SimpleFIN", extra) {
            let _ = secrets::delete(self.host, &id);
            return Err(e);
        }
        let first = self.sync(&id, now);
        Ok((id, first))
    }

    /// Stores the user's Plaid keys and starts Hosted Link. Returns the connection id and the
    /// URL the user opens in their browser.
    pub fn start_plaid(
        &self,
        client_id: &str,
        secret: &str,
        env: PlaidEnv,
        now: i64,
    ) -> Result<(String, String), BankError> {
        if client_id.trim().is_empty() || secret.trim().is_empty() {
            return Err(BankError::Provider(
                "Enter your Plaid client ID and secret first.".into(),
            ));
        }
        let id = format!("{}-{now}", plaid::ID);
        let client = PlaidClient::new(
            env,
            PlaidBackend::Direct {
                client_id: client_id.trim().into(),
                secret: secret.trim().into(),
            },
            self.transport.clone(),
        );
        let (link_token, url) = client.create_hosted_link(&id)?;
        let blob = PlaidSecret {
            client_id: client_id.trim().into(),
            secret: secret.trim().into(),
            link_token,
            access_token: String::new(),
        };
        secrets::store(self.host, &id, &blob.to_json())?;
        let mut extra = BTreeMap::new();
        extra.insert("plaid_env".into(), json!(env.key()));
        extra.insert("status".into(), json!(status::LINKING));
        if let Err(e) = self.create(&id, plaid::ID, "Plaid with your own keys", extra) {
            let _ = secrets::delete(self.host, &id);
            return Err(e);
        }
        Ok((id, url))
    }

    fn plaid_parts(&self, conn: &Connection) -> Result<(PlaidSecret, PlaidClient), BankError> {
        let blob = secrets::read(self.host, &conn.id)?.ok_or(BankError::NeedsReconnect)?;
        let blob = PlaidSecret::from_json(&blob)?;
        let env = PlaidEnv::from_key(&conn.env).unwrap_or(PlaidEnv::Sandbox);
        let client = PlaidClient::new(
            env,
            PlaidBackend::Direct {
                client_id: blob.client_id.clone(),
                secret: blob.secret.clone(),
            },
            self.transport.clone(),
        );
        Ok((blob, client))
    }

    /// Checks Hosted Link, polling with `sleep` up to `limit`. Once the user has finished,
    /// exchanges the public token, stores the access token and runs the first sync. Returns
    /// whether the bank is linked.
    pub fn finish_plaid_link(
        &self,
        id: &str,
        every: std::time::Duration,
        limit: std::time::Duration,
        sleep: &dyn Fn(std::time::Duration),
        now: &dyn Fn() -> i64,
    ) -> Result<bool, BankError> {
        let mut conn = self.connection(id)?;
        let (mut blob, client) = self.plaid_parts(&conn)?;
        if !blob.access_token.is_empty() {
            return Ok(true);
        }
        let Some(found) = client.wait_for_link(&blob.link_token, every, limit, sleep)? else {
            return Ok(false);
        };
        blob.access_token = client.exchange(&found.public_token)?;
        blob.link_token.clear();
        secrets::store(self.host, id, &blob.to_json())?;
        conn.institution = found.institution;
        conn.status = status::CONNECTED.into();
        self.save(&conn)?;
        let _ = self.sync(id, now());
        Ok(true)
    }

    fn provider(&self, conn: &Connection) -> Result<Box<dyn BankProvider>, BankError> {
        match conn.provider.as_str() {
            simplefin::ID => {
                let access =
                    secrets::read(self.host, &conn.id)?.ok_or(BankError::NeedsReconnect)?;
                Ok(Box::new(SimpleFin::new(
                    &access,
                    conn.approved_host.as_deref(),
                    self.transport.clone(),
                )?))
            }
            plaid::ID => {
                let (blob, client) = self.plaid_parts(conn)?;
                if blob.access_token.is_empty() {
                    return Err(BankError::Provider(
                        "Finish linking your bank in the browser first.".into(),
                    ));
                }
                Ok(Box::new(PlaidDirect::new(
                    client,
                    blob.access_token,
                    conn.cursor.clone(),
                    conn.institution.clone(),
                )))
            }
            other => Err(BankError::Provider(format!("unknown bank option {other}"))),
        }
    }

    /// One sync now (Sync now, or app start), within the call budget and the 90-day window.
    pub fn sync(&self, id: &str, now: i64) -> Result<SyncOutcome, BankError> {
        let mut conn = self.connection(id)?;
        if conn.status == status::DISCONNECTED {
            return Err(BankError::NeedsReconnect);
        }
        let provider = self.provider(&conn)?;
        conn.state.take_call(now)?;
        // Count the call before making it, so a failure still spends it.
        self.save(&conn)?;
        let (since, until) = conn.state.window(now);
        let result = provider
            .fetch_transactions(since, until)
            .and_then(|fetch| Ok((ingest::ingest(self.host, &conn.provider, &fetch)?, fetch)));
        match result {
            Ok((report, fetch)) => {
                conn.state.synced(now);
                conn.status = status::CONNECTED.into();
                conn.message = fetch.messages.join("\n");
                if fetch.next_cursor.is_some() {
                    conn.cursor = fetch.next_cursor;
                }
                self.save(&conn)?;
                Ok(SyncOutcome {
                    report,
                    messages: fetch.messages,
                })
            }
            Err(e) => {
                match e {
                    BankError::NeedsReconnect => conn.status = status::NEEDS_RECONNECT.into(),
                    BankError::PaymentRequired => conn.status = status::PAYMENT_REQUIRED.into(),
                    _ => {}
                }
                conn.message = e.to_string();
                self.save(&conn)?;
                Err(e)
            }
        }
    }

    /// App start: syncs each connected connection whose last sync is over 12 hours old.
    pub fn sync_due(&self, now: i64) -> Vec<(String, Result<SyncOutcome, BankError>)> {
        let Ok(list) = self.connections() else {
            return Vec::new();
        };
        list.into_iter()
            .filter(|c| c.status == status::CONNECTED && c.state.due_on_start(now))
            .map(|c| {
                let r = self.sync(&c.id, now);
                (c.id, r)
            })
            .collect()
    }

    /// Ends the connection: Plaid's `/item/remove`, then the local secret is deleted whatever
    /// the provider answered. Returns the provider's error, if any, for the user to read.
    pub fn disconnect(&self, id: &str) -> Result<Option<BankError>, BankError> {
        let mut conn = self.connection(id)?;
        let remote = match self.provider(&conn) {
            Ok(p) => p.disconnect().err(),
            Err(_) => None,
        };
        secrets::delete(self.host, id)?;
        conn.status = status::DISCONNECTED.into();
        conn.cursor = None;
        conn.message = remote.as_ref().map(ToString::to_string).unwrap_or_default();
        self.save(&conn)?;
        Ok(remote)
    }
}

/// What a Plaid connection keeps in the secret store, as one JSON value.
struct PlaidSecret {
    client_id: String,
    secret: String,
    link_token: String,
    access_token: String,
}

impl PlaidSecret {
    fn to_json(&self) -> String {
        json!({
            "client_id": self.client_id,
            "secret": self.secret,
            "link_token": self.link_token,
            "access_token": self.access_token,
        })
        .to_string()
    }

    fn from_json(text: &str) -> Result<Self, BankError> {
        let v: Value =
            serde_json::from_str(text).map_err(|_| BankError::Secret("unreadable".into()))?;
        let get = |k: &str| {
            v.get(k)
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string()
        };
        Ok(Self {
            client_id: get("client_id"),
            secret: get("secret"),
            link_token: get("link_token"),
            access_token: get("access_token"),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bank_sync::test_host::TestHost;
    use crate::bank_sync::FixtureTransport;
    use base64::engine::general_purpose::STANDARD;
    use base64::Engine as _;
    use std::time::Duration;

    const NOW: i64 = 1_765_400_000_000;

    /// Dewey: `PLG.BNK.610.401.DSK`
    #[test]
    fn plg_bnk_610_401_bank_secrets_stay_in_the_secret_store() {
        // Fake values only: no real token or Access URL.
        let claim_url = "https://beta-bridge.simplefin.org/simplefin/claim/FAKE";
        let access = "https://fakeuser:fakepass9@beta-bridge.simplefin.org/simplefin";
        let http = Arc::new(FixtureTransport::new());
        http.on("POST", claim_url, 200, access).on(
            "GET",
            "https://beta-bridge.simplefin.org/simplefin/accounts",
            200,
            r#"{"accounts":[{"id":"A1","name":"Checking","org":{"name":"Demo"},
                "transactions":[{"id":"T1","posted":1765300000,"amount":"-3.00"}]}]}"#,
        );
        let host = TestHost::default();
        let sync = BankSync::new(&host, http.clone());

        let (id, first) = sync
            .connect_simplefin(&STANDARD.encode(claim_url), None, NOW)
            .unwrap();
        assert_eq!(first.unwrap().report.added, 1);

        // Round trip: the Access URL is in the secret store under the connection's name...
        let name = secrets::secret_name(&id);
        assert_eq!(host.secrets.lock().unwrap().get(&name).unwrap(), access);
        assert_eq!(secrets::read(&host, &id).unwrap().as_deref(), Some(access));
        // ...and in no object property; the Connector keeps only the secret's name.
        let everything = host.all_property_text();
        for leak in [access, "fakepass9", "fakeuser"] {
            assert!(!everything.contains(leak), "{leak} leaked into objects");
        }
        let conn = sync.connection(&id).unwrap();
        assert_eq!(conn.provider, "simplefin");
        assert!(everything.contains(&name));
        // Requests never carry credentials in the URL.
        assert!(http.requests().iter().all(|r| !r.url.contains("fakepass9")));

        // Disconnect deletes the secret; a later sync can't run.
        assert_eq!(sync.disconnect(&id).unwrap(), None);
        assert!(host.secrets.lock().unwrap().is_empty());
        assert_eq!(sync.connection(&id).unwrap().status, status::DISCONNECTED);
        assert!(sync.sync(&id, NOW + 1).is_err());
    }

    /// Dewey: `PLG.BNK.420.201.DSK`
    #[test]
    fn plg_bnk_420_201_plaid_with_your_own_keys() {
        let base = "https://sandbox.plaid.com";
        let http = Arc::new(FixtureTransport::new());
        http.on(
            "POST",
            &format!("{base}/link/token/create"),
            200,
            r#"{"link_token":"link-sandbox-fake","hosted_link_url":"https://hosted.plaid.com/link/fake"}"#,
        )
        // Not finished on the first poll, finished on the second.
        .on("POST", &format!("{base}/link/token/get"), 200, r#"{"link_sessions":[]}"#)
        .on(
            "POST",
            &format!("{base}/link/token/get"),
            200,
            r#"{"link_sessions":[{"results":{"item_add_results":[
                {"public_token":"public-sandbox-fake","institution":{"name":"First Platypus Bank"}}]}}]}"#,
        )
        .on(
            "POST",
            &format!("{base}/item/public_token/exchange"),
            200,
            r#"{"access_token":"access-sandbox-fake","item_id":"item-1"}"#,
        )
        // First sync: two pages (has_more), then a later sync with modified and removed.
        .on(
            "POST",
            &format!("{base}/transactions/sync"),
            200,
            r#"{"accounts":[{"account_id":"acc1","name":"Plaid Checking","type":"depository",
                 "balances":{"iso_currency_code":"USD"}}],
                "added":[{"transaction_id":"t1","account_id":"acc1","amount":12.34,
                 "date":"2026-12-01","name":"Uber","iso_currency_code":"USD"}],
                "modified":[],"removed":[],"next_cursor":"c1","has_more":true}"#,
        )
        .on(
            "POST",
            &format!("{base}/transactions/sync"),
            200,
            r#"{"accounts":[],"added":[
                 {"transaction_id":"t2","account_id":"acc1","amount":-500,"date":"2026-12-02",
                  "name":"Payroll"},
                 {"transaction_id":"t3","account_id":"acc1","amount":1,"date":"2026-12-02",
                  "name":"Pending","pending":true}],
                "modified":[],"removed":[],"next_cursor":"c2","has_more":false}"#,
        )
        .on(
            "POST",
            &format!("{base}/transactions/sync"),
            200,
            r#"{"accounts":[],"added":[],
                "modified":[{"transaction_id":"t1","account_id":"acc1","amount":15,
                 "date":"2026-12-01","name":"Uber"}],
                "removed":[{"transaction_id":"t2","account_id":"acc1"}],
                "next_cursor":"c3","has_more":false}"#,
        )
        .on("POST", &format!("{base}/item/remove"), 200, r#"{"request_id":"r"}"#);

        let host = TestHost::default();
        let sync = BankSync::new(&host, http.clone());
        let (id, url) = sync
            .start_plaid("fake-client-id", "fake-secret-xyz", PlaidEnv::Sandbox, NOW)
            .unwrap();
        assert_eq!(url, "https://hosted.plaid.com/link/fake");
        assert_eq!(sync.connection(&id).unwrap().status, status::LINKING);

        // Poll every 3 s; the second poll finds the public token.
        let slept = std::sync::Mutex::new(Vec::new());
        let linked = sync
            .finish_plaid_link(
                &id,
                plaid::POLL_EVERY,
                plaid::POLL_FOR,
                &|d| slept.lock().unwrap().push(d),
                &|| NOW,
            )
            .unwrap();
        assert!(linked);
        assert_eq!(*slept.lock().unwrap(), [Duration::from_secs(3)]);
        let conn = sync.connection(&id).unwrap();
        assert_eq!(conn.status, status::CONNECTED);
        assert_eq!(conn.institution, "First Platypus Bank");
        assert_eq!(
            conn.cursor.as_deref(),
            Some("c2"),
            "cursor stored after the first sync"
        );

        // Keys and access token are in the secret store only.
        let stored = host
            .secrets
            .lock()
            .unwrap()
            .get(&secrets::secret_name(&id))
            .cloned();
        assert!(stored.unwrap().contains("access-sandbox-fake"));
        let everything = host.all_property_text();
        for leak in [
            "fake-secret-xyz",
            "access-sandbox-fake",
            "fake-client-id",
            "public-sandbox",
        ] {
            assert!(!everything.contains(leak), "{leak} leaked into objects");
        }
        // Every call carried the keys in the body, never the URL.
        assert!(http
            .requests()
            .iter()
            .all(|r| !r.url.contains("fake-secret")));

        // Plaid's sign is reversed: 12.34 out is an expense; -500 in is income. Pending skipped.
        let txs = host.of_type(ingest::TRANSACTION_TYPE);
        assert_eq!(txs.len(), 2);
        let get = |key: &str, prop: &str| {
            txs.iter()
                .find(|t| t.properties.get("surface_key") == Some(&json!(key)))
                .and_then(|t| t.properties.get(prop).cloned())
                .unwrap()
        };
        let path = "Assets:First Platypus Bank:Plaid Checking";
        assert_eq!(
            get("plg.bnk.tx.plaid-direct.acc1.t1", "debit_account"),
            json!(ingest::EXPENSES)
        );
        assert_eq!(
            get("plg.bnk.tx.plaid-direct.acc1.t1", "credit_account"),
            json!(path)
        );
        assert_eq!(
            get("plg.bnk.tx.plaid-direct.acc1.t2", "debit_account"),
            json!(path)
        );
        assert_eq!(
            get("plg.bnk.tx.plaid-direct.acc1.t2", "amount_cents").as_f64(),
            Some(50_000.0)
        );

        // Next sync resumes from the cursor: modified and removed.
        let out = sync.sync(&id, NOW + 60_000).unwrap();
        assert_eq!((out.report.updated, out.report.removed), (1, 1));
        let last = http.requests().last().cloned().unwrap();
        assert!(last.body.unwrap().contains(r#""cursor":"c2""#));
        assert_eq!(sync.connection(&id).unwrap().cursor.as_deref(), Some("c3"));

        // Disconnect calls /item/remove and deletes the secret.
        assert_eq!(sync.disconnect(&id).unwrap(), None);
        assert!(http
            .requests()
            .iter()
            .any(|r| r.url == format!("{base}/item/remove")));
        assert!(host.secrets.lock().unwrap().is_empty());
    }
}
