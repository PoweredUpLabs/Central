//! Bank sync: one [`BankProvider`] trait with an implementation per option, the feed types the
//! ingest code reads, a decimal-to-cents parser and the HTTP seam (`PLG.BNK`).
//!
//! Providers know nothing of objects or the UI, and the picker, scheduler and ingest code know
//! nothing of providers, so a new option is one more `BankProvider`.

pub mod ingest;
pub mod plaid;
pub mod schedule;
pub mod secrets;
pub mod service;
pub mod simplefin;
#[cfg(test)]
pub(crate) mod test_host;

use std::collections::VecDeque;
use std::fmt;
use std::sync::Mutex;
use std::time::Duration;

/// Whether a bank account holds money (asset) or owes it (credit card, loan).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccountClass {
    Asset,
    Liability,
}

/// One account at a bank, as a provider reports it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BankAccount {
    /// The provider's account id, stable across syncs.
    pub id: String,
    pub name: String,
    /// Bank or institution name.
    pub org: String,
    /// ISO 4217 code; empty when the provider does not say.
    pub currency: String,
    pub class: AccountClass,
}

/// One posted transaction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeedItem {
    pub account_id: String,
    pub transaction_id: String,
    /// Signed: positive is money into the account, negative is money out.
    pub amount_cents: i64,
    pub currency: String,
    /// Posted time, Unix milliseconds.
    pub posted_at_ms: i64,
    pub payee: String,
    pub memo: String,
}

/// One change in a provider's feed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    /// New, or seen before and still the same.
    Added(FeedItem),
    /// Seen before; the bank changed it.
    Modified(FeedItem),
    /// The bank withdrew it.
    Removed {
        account_id: String,
        transaction_id: String,
    },
}

/// What one fetch returned.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FetchResult {
    pub accounts: Vec<BankAccount>,
    pub changes: Vec<Change>,
    /// Problems the provider asks the app to show the user (SimpleFIN `errlist`).
    pub messages: Vec<String>,
    /// Position to resume from next time (Plaid `/transactions/sync` cursor).
    pub next_cursor: Option<String>,
}

/// A bank sync option. Implementations hold their own credentials and transport.
pub trait BankProvider: Send + Sync {
    /// The `plugin.toml` provider id (`simplefin`, `plaid-direct`).
    fn id(&self) -> &'static str;
    fn list_accounts(&self) -> Result<Vec<BankAccount>, BankError>;
    /// Posted transactions between two Unix-millisecond times. Cursor-based providers return
    /// what changed since their stored cursor and ignore the window.
    fn fetch_transactions(&self, since_ms: i64, until_ms: i64) -> Result<FetchResult, BankError>;
    /// Ends access at the provider where it has an API for that. Local secrets are deleted by
    /// the caller.
    fn disconnect(&self) -> Result<(), BankError>;
}

/// Errors, worded for the user. None of them carries a secret.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BankError {
    /// The pasted text is not a setup token.
    BadToken(String),
    /// A URL is not https.
    NotHttps,
    /// The host is not one the option trusts; the user may approve it.
    HostNeedsApproval(String),
    /// SimpleFIN refused the claim: the token was used already or someone else has it.
    TokenCompromised,
    /// Access was revoked at the provider; the connection needs to be set up again.
    NeedsReconnect,
    /// The SimpleFIN subscription needs payment.
    PaymentRequired,
    /// The per-day call budget for this connection is spent.
    QuotaReached,
    /// The provider answered with an error the user should read.
    Provider(String),
    /// The network failed.
    Network(String),
    /// The reply could not be read.
    BadReply(String),
    /// The OS secret store failed.
    Secret(String),
    /// Reading or writing vault objects failed.
    Store(String),
}

impl fmt::Display for BankError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BankError::BadToken(why) => write!(f, "That is not a SimpleFIN setup token ({why})."),
            BankError::NotHttps => f.write_str("Bank sync only connects over https."),
            BankError::HostNeedsApproval(host) => write!(
                f,
                "This token points to {host}, which is not simplefin.org. Connect only if you \
                 trust that server."
            ),
            BankError::TokenCompromised => f.write_str(
                "SimpleFIN refused this token. It may have been used already, or someone else \
                 may have it: the token may be compromised. Disable it at SimpleFIN Bridge and \
                 make a new one.",
            ),
            BankError::NeedsReconnect => f.write_str(
                "The bank connection was revoked at the provider. Connect it again to keep \
                 syncing.",
            ),
            BankError::PaymentRequired => {
                f.write_str("Your SimpleFIN subscription needs payment before it can sync.")
            }
            BankError::QuotaReached => f.write_str(
                "This connection has synced the most times allowed today. Try tomorrow.",
            ),
            BankError::Provider(text) => write!(f, "The bank provider says: {text}"),
            BankError::Network(text) => write!(f, "Could not reach the bank provider: {text}"),
            BankError::BadReply(text) => {
                write!(f, "The bank provider's reply was unreadable: {text}")
            }
            BankError::Secret(text) => write!(f, "The system secret store failed: {text}"),
            BankError::Store(text) => write!(f, "Could not save bank data to your vault: {text}"),
        }
    }
}

impl std::error::Error for BankError {}

/// Parses a decimal amount (`"-12.34"`, `"+5"`, `"0.5"`, `"1,234.50"`) to integer cents
/// without floats, keeping the sign. More than two decimals must be zeros.
pub fn parse_cents(text: &str) -> Result<i64, BankError> {
    let bad = || BankError::BadReply(format!("amount `{text}`"));
    let t = text.trim();
    let (negative, digits) = match t.as_bytes().first() {
        Some(b'-') => (true, &t[1..]),
        Some(b'+') => (false, &t[1..]),
        _ => (false, t),
    };
    let digits = digits.replace(',', "");
    let (whole, frac) = digits.split_once('.').unwrap_or((&digits, ""));
    if whole.is_empty() && frac.is_empty() {
        return Err(bad());
    }
    if !whole.bytes().all(|b| b.is_ascii_digit()) || !frac.bytes().all(|b| b.is_ascii_digit()) {
        return Err(bad());
    }
    let mut frac_cents = 0i64;
    for (i, b) in frac.bytes().enumerate() {
        let d = i64::from(b - b'0');
        match i {
            0 => frac_cents += d * 10,
            1 => frac_cents += d,
            _ if d != 0 => return Err(bad()),
            _ => {}
        }
    }
    let whole: i64 = if whole.is_empty() {
        0
    } else {
        whole.parse().map_err(|_| bad())?
    };
    let cents = whole
        .checked_mul(100)
        .and_then(|w| w.checked_add(frac_cents))
        .ok_or_else(bad)?;
    Ok(if negative { -cents } else { cents })
}

// ---- URLs -----------------------------------------------------------------------------------

/// A URL split into the parts bank sync needs. Userinfo is percent-decoded.
#[derive(Clone, PartialEq, Eq)]
pub struct SplitUrl {
    pub scheme: String,
    pub user: Option<String>,
    pub password: Option<String>,
    /// Lowercase host, without port.
    pub host: String,
    pub port: Option<u16>,
    /// Path, query and fragment, starting with `/` (or empty).
    pub rest: String,
}

impl fmt::Debug for SplitUrl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SplitUrl")
            .field("scheme", &self.scheme)
            .field("host", &self.host)
            .field("port", &self.port)
            .field("credentials", &self.user.as_ref().map(|_| "<redacted>"))
            .finish()
    }
}

impl SplitUrl {
    pub fn parse(url: &str) -> Result<SplitUrl, BankError> {
        let bad = |why: &str| BankError::BadReply(format!("not a URL ({why})"));
        let url = url.trim();
        let (scheme, after) = url.split_once("://").ok_or_else(|| bad("no scheme"))?;
        let end = after.find(['/', '?', '#']).unwrap_or(after.len());
        let (authority, rest) = after.split_at(end);
        let (userinfo, hostport) = match authority.rsplit_once('@') {
            Some((u, h)) => (Some(u), h),
            None => (None, authority),
        };
        let (user, password) = match userinfo {
            Some(u) => {
                let (name, pass) = u.split_once(':').unwrap_or((u, ""));
                (Some(percent_decode(name)), Some(percent_decode(pass)))
            }
            None => (None, None),
        };
        let (host, port) = match hostport.rsplit_once(':') {
            Some((h, p)) if !h.ends_with(']') || hostport.starts_with('[') => {
                (h, Some(p.parse::<u16>().map_err(|_| bad("bad port"))?))
            }
            _ => (hostport, None),
        };
        if host.is_empty() || host.contains(char::is_whitespace) {
            return Err(bad("no host"));
        }
        Ok(SplitUrl {
            scheme: scheme.to_ascii_lowercase(),
            user,
            password,
            host: host.to_ascii_lowercase(),
            port,
            rest: rest.to_string(),
        })
    }

    pub fn is_https(&self) -> bool {
        self.scheme == "https"
    }

    /// The URL with no userinfo: safe to send and to show.
    pub fn public(&self) -> String {
        let port = self.port.map(|p| format!(":{p}")).unwrap_or_default();
        format!("{}://{}{}{}", self.scheme, self.host, port, self.rest)
    }
}

fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex = |b: u8| (b as char).to_digit(16);
            if let (Some(hi), Some(lo)) = (hex(bytes[i + 1]), hex(bytes[i + 2])) {
                out.push((hi * 16 + lo) as u8);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

// ---- HTTP -----------------------------------------------------------------------------------

/// One HTTP request. `Debug` shows neither headers nor body, which may hold secrets.
#[derive(Clone, PartialEq, Eq)]
pub struct HttpRequest {
    pub method: &'static str,
    /// Never carries userinfo; credentials go in headers.
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Option<String>,
}

impl fmt::Debug for HttpRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let host = SplitUrl::parse(&self.url)
            .map(|u| u.host)
            .unwrap_or_default();
        write!(f, "HttpRequest({} {host}, <redacted>)", self.method)
    }
}

impl HttpRequest {
    pub fn get(url: impl Into<String>) -> Self {
        Self {
            method: "GET",
            url: url.into(),
            headers: Vec::new(),
            body: None,
        }
    }
    pub fn post(url: impl Into<String>, body: Option<String>) -> Self {
        Self {
            method: "POST",
            url: url.into(),
            headers: Vec::new(),
            body,
        }
    }
    pub fn header(mut self, name: &str, value: impl Into<String>) -> Self {
        self.headers.push((name.to_string(), value.into()));
        self
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct HttpResponse {
    pub status: u16,
    pub body: String,
}

impl fmt::Debug for HttpResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "HttpResponse({}, <redacted>)", self.status)
    }
}

impl HttpResponse {
    pub fn new(status: u16, body: impl Into<String>) -> Self {
        Self {
            status,
            body: body.into(),
        }
    }
    pub fn ok(&self) -> bool {
        (200..300).contains(&self.status)
    }
}

/// Sends HTTP. Any status code is a reply; only network failures are errors.
pub trait HttpTransport: Send + Sync {
    fn send(&self, req: &HttpRequest) -> Result<HttpResponse, BankError>;
}

/// The real transport: `ureq` with TLS, no redirects (so credentials never follow a redirect
/// to another host), 60 second timeout.
pub struct UreqTransport {
    agent: ureq::Agent,
}

impl Default for UreqTransport {
    fn default() -> Self {
        Self {
            agent: ureq::AgentBuilder::new()
                .timeout(Duration::from_secs(60))
                .redirects(0)
                .build(),
        }
    }
}

impl HttpTransport for UreqTransport {
    fn send(&self, req: &HttpRequest) -> Result<HttpResponse, BankError> {
        let mut call = self.agent.request(req.method, &req.url);
        for (name, value) in &req.headers {
            call = call.set(name, value);
        }
        let result = match &req.body {
            Some(body) => call.send_string(body),
            None if req.method == "POST" => call.send_string(""),
            None => call.call(),
        };
        let response = match result {
            Ok(r) => r,
            Err(ureq::Error::Status(_, r)) => r,
            Err(ureq::Error::Transport(t)) => {
                return Err(BankError::Network(t.kind().to_string()));
            }
        };
        let status = response.status();
        let body = response
            .into_string()
            .map_err(|e| BankError::Network(e.kind().to_string()))?;
        Ok(HttpResponse { status, body })
    }
}

/// A transport that answers from canned replies, for tests. Routes match on method and URL
/// prefix; each route answers its replies in order and then repeats the last one.
#[derive(Default)]
pub struct FixtureTransport {
    routes: Mutex<Vec<Route>>,
    seen: Mutex<Vec<HttpRequest>>,
}

struct Route {
    method: &'static str,
    prefix: String,
    replies: VecDeque<HttpResponse>,
}

impl FixtureTransport {
    pub fn new() -> Self {
        Self::default()
    }

    /// Queues a reply for requests whose URL starts with `prefix`.
    pub fn on(&self, method: &'static str, prefix: &str, status: u16, body: &str) -> &Self {
        let mut routes = self.routes.lock().expect("fixture routes");
        let reply = HttpResponse::new(status, body);
        match routes
            .iter_mut()
            .find(|r| r.method == method && r.prefix == prefix)
        {
            Some(route) => route.replies.push_back(reply),
            None => routes.push(Route {
                method,
                prefix: prefix.to_string(),
                replies: VecDeque::from([reply]),
            }),
        }
        self
    }

    /// Every request sent so far.
    pub fn requests(&self) -> Vec<HttpRequest> {
        self.seen.lock().expect("fixture log").clone()
    }
}

impl HttpTransport for FixtureTransport {
    fn send(&self, req: &HttpRequest) -> Result<HttpResponse, BankError> {
        self.seen.lock().expect("fixture log").push(req.clone());
        let mut routes = self.routes.lock().expect("fixture routes");
        let route = routes
            .iter_mut()
            .filter(|r| r.method == req.method && req.url.starts_with(&r.prefix))
            .max_by_key(|r| r.prefix.len())
            .ok_or_else(|| BankError::Network(format!("no fixture for {req:?}")))?;
        let reply = if route.replies.len() > 1 {
            route.replies.pop_front()
        } else {
            route.replies.front().cloned()
        };
        reply.ok_or_else(|| BankError::Network("fixture route is empty".into()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cents_parse_without_floats_and_keep_the_sign() {
        assert_eq!(parse_cents("12.34").unwrap(), 1234);
        assert_eq!(parse_cents("-12.34").unwrap(), -1234);
        assert_eq!(parse_cents("+0.5").unwrap(), 50);
        assert_eq!(parse_cents("-0.05").unwrap(), -5);
        assert_eq!(parse_cents("1,234.50").unwrap(), 123_450);
        assert_eq!(parse_cents("7").unwrap(), 700);
        assert_eq!(parse_cents(".99").unwrap(), 99);
        assert_eq!(parse_cents("3.100").unwrap(), 310);
        // 0.1 + 0.2 in floats is 0.30000000000000004; here it is exact.
        assert_eq!(
            parse_cents("0.1").unwrap() + parse_cents("0.2").unwrap(),
            30
        );
        assert_eq!(parse_cents("92233720368547758.07").unwrap(), i64::MAX);
        for bad in [
            "",
            "-",
            "1.234",
            "abc",
            "1e5",
            "12.3.4",
            "92233720368547758.08",
        ] {
            assert!(parse_cents(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn urls_split_and_hide_credentials() {
        let u = SplitUrl::parse("https://ab%40c:s3cr%2Ft@Bridge.SimpleFIN.org/simplefin").unwrap();
        assert_eq!(u.user.as_deref(), Some("ab@c"));
        assert_eq!(u.password.as_deref(), Some("s3cr/t"));
        assert_eq!(u.host, "bridge.simplefin.org");
        assert_eq!(u.public(), "https://bridge.simplefin.org/simplefin");
        assert!(!format!("{u:?}").contains("s3cr"));
        let p = SplitUrl::parse("http://127.0.0.1:8080/x?y=1").unwrap();
        assert!(!p.is_https());
        assert_eq!(p.port, Some(8080));
        assert_eq!(p.public(), "http://127.0.0.1:8080/x?y=1");
        assert!(SplitUrl::parse("no scheme").is_err());
        let req = HttpRequest::get("https://h.example/a").header("Authorization", "Basic zzz");
        assert!(!format!("{req:?}").contains("zzz"));
    }
}
