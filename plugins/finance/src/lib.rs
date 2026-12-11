//! Finance: Central's finance plugin. It pulls bank transactions into the Space as ledger
//! objects through two labelled options, SimpleFIN and Plaid with your own keys
//! (`PLG.BNK`, issue #212). Bank code lives here, never in Central's core.
//!
//! The UI is two panels built from the SDK's panel nodes, both shown in the shell's setup modal
//! (`CVS.PNL.030`, CNTRL-F-050):
//!
//! - `bank.setup`, three steps: choose SimpleFIN or Plaid and enter the token or keys
//!   (`PLG.BNK.410.001.DSK`, `PLG.BNK.410.201.DSK`, `PLG.BNK.420.201.DSK`), log in to the bank
//!   (`PLG.BNK.410.301.DSK`), then map each bank account to a budget account
//!   (`PLG.BNK.410.401.DSK`).
//! - `bank.connect`, the connected banks list with Sync now and Disconnect per bank
//!   (`PLG.BNK.510.101.DSK`) and Add bank (`PLG.BNK.510.201.DSK`).
//!
//! Node ids are the Dewey code, then `@` and the control's value, the form shell tests select by.
//! Ctrl+K has "Connect a bank" and "Bank connections".

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use central_plugin_sdk::setup::Footer;
use central_plugin_sdk::{
    export_plugin, Command, CommandOutcome, Commands, EventKind, Host, Manifest, NodeKind,
    ObjectQuery, PanelEvent, PanelView, Panels, Plugin, PluginError, Seam,
};
use serde_json::{json, Value};

pub mod bank_sync;
pub mod catalog;

use bank_sync::ingest::ACCOUNT_TYPE;
use bank_sync::plaid::{self, PlaidEnv};
use bank_sync::service::{now_ms, status, BankSync};
use bank_sync::{BankError, HttpTransport, UreqTransport};

export_plugin!(Finance::default);

/// The connected banks list panel's id in `plugin.toml`.
pub const PANEL: &str = "bank.connect";
/// The bank setup modal's panel id in `plugin.toml`.
pub const SETUP_PANEL: &str = "bank.setup";
/// Ctrl+K: Connect a bank.
pub const CONNECT_COMMAND: &str = "bank.connect-a-bank";
/// Ctrl+K: Bank connections.
pub const LIST_COMMAND: &str = "bank.connections";
pub const PICKER: &str = "PLG.BNK.410.001.DSK";
pub const SIMPLEFIN: &str = "PLG.BNK.410.201.DSK";
pub const HANDOFF: &str = "PLG.BNK.410.301.DSK";
pub const MAP: &str = "PLG.BNK.410.401.DSK";
pub const PLAID: &str = "PLG.BNK.420.201.DSK";
pub const LIST: &str = "PLG.BNK.510.101.DSK";
pub const ADD: &str = "PLG.BNK.510.201.DSK";
pub const SYNC: &str = "PLG.BNK.610.101.DSK";
pub const SECRETS: &str = "PLG.BNK.610.401.DSK";

const STEPS: u32 = 3;

pub struct Finance {
    transport: Arc<dyn HttpTransport>,
    setup: Mutex<Setup>,
    /// The last result the connected banks list shows.
    list_note: Mutex<String>,
}

impl Default for Finance {
    fn default() -> Self {
        Self::with_transport(Arc::new(UreqTransport::default()))
    }
}

/// The bank setup modal's draft. Secrets typed here stay in memory only until they are stored,
/// and Cancel throws the draft away.
#[derive(Default)]
struct Setup {
    /// 1 choose and enter keys, 2 log in to the bank, 3 map accounts.
    step: u32,
    /// The chosen option: `simplefin` or `plaid-direct`.
    provider: Option<String>,
    token: String,
    /// A non-simplefin.org host waiting for the user's yes.
    pending_host: Option<String>,
    plaid_client_id: String,
    plaid_secret: String,
    plaid_env: String,
    /// The connection this setup made, so Cancel can undo it.
    connection: Option<String>,
    /// The Hosted Link URL while the user links in the browser.
    plaid_url: Option<String>,
    linked: bool,
    /// Budget account object id to the path the user picked.
    map: BTreeMap<String, String>,
    note: String,
}

impl Setup {
    fn fresh() -> Self {
        Self {
            step: 1,
            ..Self::default()
        }
    }
}

/// One bank account in Map bank accounts.
struct MapRow {
    object_id: String,
    name: String,
    path: String,
}

impl Finance {
    pub fn with_transport(transport: Arc<dyn HttpTransport>) -> Self {
        Self {
            transport,
            setup: Mutex::new(Setup::fresh()),
            list_note: Mutex::new(String::new()),
        }
    }

    fn sync<'a>(&self, host: &'a dyn Host) -> BankSync<'a> {
        BankSync::new(host, self.transport.clone())
    }

    fn draft(&self) -> std::sync::MutexGuard<'_, Setup> {
        self.setup.lock().expect("bank setup")
    }

    /// Starts a new setup and asks the shell to show it.
    fn open_setup(&self, host: &dyn Host) {
        *self.draft() = Setup::fresh();
        host.open_panel(SETUP_PANEL);
    }

    /// Step 1's Next: claims the SimpleFIN token or starts Plaid's Hosted Link.
    fn connect(&self, host: &dyn Host, approved: Option<String>) -> String {
        let (provider, token, id, secret, env, existing) = {
            let d = self.draft();
            (
                d.provider.clone(),
                d.token.clone(),
                d.plaid_client_id.clone(),
                d.plaid_secret.clone(),
                PlaidEnv::from_key(&d.plaid_env).unwrap_or(PlaidEnv::Sandbox),
                d.connection.clone(),
            )
        };
        if existing.is_some() {
            // Back from step 2 and Next again: the connection is already made.
            self.draft().step = 2;
            return String::new();
        }
        match provider.as_deref() {
            Some(bank_sync::simplefin::ID) => {
                match self
                    .sync(host)
                    .connect_simplefin(&token, approved.as_deref(), now_ms())
                {
                    Ok((conn, first)) => {
                        let mut d = self.draft();
                        d.token.clear();
                        d.pending_host = None;
                        d.connection = Some(conn);
                        d.linked = true;
                        d.step = 2;
                        match first {
                            Ok(out) => format!(
                                "SimpleFIN connected: {} new transactions.{}",
                                out.report.added,
                                notes(&out.messages)
                            ),
                            Err(e) => {
                                format!("SimpleFIN connected, but the first sync failed. {e}")
                            }
                        }
                    }
                    Err(BankError::HostNeedsApproval(h)) => {
                        self.draft().pending_host = Some(h.clone());
                        BankError::HostNeedsApproval(h).to_string()
                    }
                    Err(e) => e.to_string(),
                }
            }
            Some(plaid::ID) => match self.sync(host).start_plaid(&id, &secret, env, now_ms()) {
                Ok((conn, url)) => {
                    let mut d = self.draft();
                    d.plaid_secret.clear();
                    d.connection = Some(conn);
                    d.plaid_url = Some(url);
                    d.linked = false;
                    d.step = 2;
                    "Open the link in your browser, link your bank, then press Check.".into()
                }
                Err(e) => e.to_string(),
            },
            _ => "Choose SimpleFIN or Plaid first.".into(),
        }
    }

    /// Step 2's Check: has the user finished linking in the browser?
    fn check_link(&self, host: &dyn Host) -> String {
        let (conn, provider) = {
            let d = self.draft();
            (d.connection.clone(), d.provider.clone())
        };
        let Some(conn) = conn else {
            return "Go back and connect first.".into();
        };
        if provider.as_deref() != Some(plaid::ID) {
            self.draft().linked = true;
            return String::new();
        }
        match self.sync(host).finish_plaid_link(
            &conn,
            plaid::POLL_EVERY,
            plaid::POLL_FOR,
            &std::thread::sleep,
            &now_ms,
        ) {
            Ok(true) => {
                self.draft().linked = true;
                "Your bank is linked through Plaid and the first sync ran.".into()
            }
            Ok(false) => "Plaid hasn't seen the link finish yet. Finish in the browser, then \
                          press Check again."
                .into(),
            Err(e) => e.to_string(),
        }
    }

    /// The bank accounts the chosen option brought in, with their current paths.
    fn map_rows(&self, host: &dyn Host, provider: &str) -> Vec<MapRow> {
        let prefix = format!("plg.bnk.acct.{provider}.");
        let text = |o: &central_plugin_sdk::ObjectSnapshot, k: &str| {
            o.properties
                .get(k)
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string()
        };
        host.query(&ObjectQuery::of_type(ACCOUNT_TYPE))
            .unwrap_or_default()
            .into_iter()
            .filter(|o| text(o, "surface_key").starts_with(&prefix))
            .map(|o| MapRow {
                name: o.title.clone(),
                path: text(&o, "account_path"),
                object_id: o.id,
            })
            .collect()
    }

    /// Every account path in the Space, for the Map bank accounts menus.
    fn all_paths(host: &dyn Host) -> Vec<String> {
        let mut paths: Vec<String> = host
            .query(&ObjectQuery::of_type(ACCOUNT_TYPE))
            .unwrap_or_default()
            .into_iter()
            .filter_map(|o| {
                o.properties
                    .get("account_path")
                    .and_then(Value::as_str)
                    .map(str::to_string)
            })
            .filter(|p| !p.trim().is_empty())
            .collect();
        paths.sort();
        paths.dedup();
        paths
    }

    /// Done: saves the account mapping and shows the bank in the list.
    fn finish(&self, host: &dyn Host) -> Result<(), PluginError> {
        let map = std::mem::take(&mut self.draft().map);
        let current: BTreeMap<String, String> = host
            .query(&ObjectQuery::of_type(ACCOUNT_TYPE))
            .unwrap_or_default()
            .into_iter()
            .map(|o| {
                let path = o
                    .properties
                    .get("account_path")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string();
                (o.id, path)
            })
            .collect();
        for (object_id, path) in map {
            if current.get(&object_id) == Some(&path) {
                continue;
            }
            let props: BTreeMap<String, Value> = [
                ("account_path".to_string(), json!(path)),
                ("mapped_path".to_string(), json!(path)),
            ]
            .into_iter()
            .collect();
            host.update_properties(&object_id, props)?;
        }
        *self.draft() = Setup::fresh();
        *self.list_note.lock().expect("bank list note") = "Bank connected.".into();
        host.open_panel(PANEL);
        Ok(())
    }

    /// Cancel: nothing this setup made stays connected, and the draft is thrown away.
    fn cancel(&self, host: &dyn Host) {
        let made = std::mem::replace(&mut *self.draft(), Setup::fresh()).connection;
        if let Some(conn) = made {
            let _ = self.sync(host).disconnect(&conn);
        }
    }

    fn setup_view(&self, host: &dyn Host) -> PanelView {
        let d = self.draft();
        let mut v = PanelView::new("Connect a bank");
        match d.step {
            2 => {
                v = v.step(2, STEPS, "Log in to your bank");
                match (&d.plaid_url, d.linked) {
                    (_, true) => {
                        v = v.node(
                            format!("{HANDOFF}@linked"),
                            text("Your bank is linked. Press Next to match its accounts."),
                        );
                    }
                    (Some(url), false) => {
                        v = v
                            .node(
                                format!("{HANDOFF}@url"),
                                text(format!(
                                    "Open this page in your browser to link your bank: {url}"
                                )),
                            )
                            .node(format!("{HANDOFF}@waiting"), text("Waiting for your bank…"))
                            .node(format!("{HANDOFF}@check"), button("Check", false));
                    }
                    (None, false) => {
                        v = v
                            .node(format!("{HANDOFF}@waiting"), text("Waiting for your bank…"))
                            .node(format!("{HANDOFF}@check"), button("Check", false));
                    }
                }
                v = note(v, &d.note)
                    .footer(Footer::Back, "Back", false)
                    .footer(Footer::Cancel, "Cancel", false)
                    .footer(Footer::Next, "Next", true);
            }
            3 => {
                v = v.step(3, STEPS, "Match your accounts").node(
                    format!("{MAP}@help"),
                    text(
                        "Pick the budget account each bank account books into. New accounts \
                         start under Assets or Liabilities.",
                    ),
                );
                let provider = d.provider.clone().unwrap_or_default();
                let rows = self.map_rows(host, &provider);
                if rows.is_empty() {
                    v = v.node(
                        format!("{MAP}@empty"),
                        text("No accounts came back yet. They show up here after the first sync."),
                    );
                }
                let paths = Self::all_paths(host);
                for row in rows {
                    let value = d
                        .map
                        .get(&row.object_id)
                        .cloned()
                        .unwrap_or(row.path.clone());
                    let mut options = paths.clone();
                    if !options.contains(&value) {
                        options.push(value.clone());
                    }
                    v = v.node(
                        format!("{MAP}@{}", row.object_id),
                        NodeKind::Select {
                            label: row.name,
                            options,
                            value,
                        },
                    );
                }
                v = note(v, &d.note)
                    .footer(Footer::Back, "Back", false)
                    .footer(Footer::Cancel, "Cancel", false)
                    .footer(Footer::Done, "Done", true);
            }
            _ => {
                v = v.step(1, STEPS, "Choose how to connect");
                // One card per option, cost and data path exactly as in plugin.toml.
                for p in catalog::providers() {
                    let chosen = d.provider.as_deref() == Some(p.id.as_str());
                    v = v.node(
                        format!("{PICKER}@{}", p.id),
                        NodeKind::Row {
                            icon: "landmark".into(),
                            title: p.label.clone(),
                            subtitle: format!(
                                "{} (as of {}). Data path: {}.",
                                p.cost, p.cost_as_of, p.data_path
                            ),
                            trailing: match (p.available, chosen) {
                                (false, _) => "Coming soon",
                                (true, true) => "Chosen",
                                (true, false) => "",
                            }
                            .into(),
                        },
                    );
                    if p.available && !chosen {
                        v = v.node(
                            format!("{PICKER}@connect:{}", p.id),
                            button("Choose", false),
                        );
                    }
                }
                v = provider_form(v, &d);
                v = note(v, &d.note)
                    .footer(Footer::Cancel, "Cancel", false)
                    .footer(Footer::Next, "Next", true);
            }
        }
        v
    }

    fn list_view(&self, host: &dyn Host) -> PanelView {
        let mut v = PanelView::new("Bank connections").node(
            "heading",
            NodeKind::Heading {
                text: "Connected banks".into(),
            },
        );
        let connections = self.sync(host).connections().unwrap_or_default();
        let live: Vec<_> = connections
            .iter()
            .filter(|c| c.status != status::DISCONNECTED)
            .collect();
        if live.is_empty() {
            v = v.node(format!("{LIST}@empty"), text("No banks connected yet."));
        }
        for c in live {
            let last = match c.state.last_sync_ms {
                Some(ms) => format!("last sync {}", bank_sync_time(ms)),
                None => "not synced yet".into(),
            };
            let state = match c.status.as_str() {
                status::NEEDS_RECONNECT => "needs to be connected again",
                status::PAYMENT_REQUIRED => "SimpleFIN needs payment",
                status::LINKING => "waiting for you to finish linking",
                _ => "connected",
            };
            let label = if c.institution.is_empty() {
                c.label.clone()
            } else {
                format!("{} ({})", c.label, c.institution)
            };
            v = v.node(
                format!("{LIST}@conn:{}", c.id),
                NodeKind::Row {
                    icon: "landmark".into(),
                    title: label,
                    subtitle: format!("{state}, {last}"),
                    trailing: String::new(),
                },
            );
            if !c.message.is_empty() {
                v = v.node(format!("{LIST}@message:{}", c.id), text(c.message.clone()));
            }
            v = v
                .node(format!("{LIST}@sync:{}", c.id), button("Sync now", false))
                .node(
                    format!("{LIST}@disconnect:{}", c.id),
                    button("Disconnect", false),
                );
        }
        v = v.node(format!("{ADD}@add"), button("Add bank", true));
        let list_note = self.list_note.lock().expect("bank list note").clone();
        note(v, &list_note).footer(Footer::Done, "Close", false)
    }

    fn setup_event(
        &self,
        host: &dyn Host,
        code: &str,
        value: &str,
        kind: EventKind,
    ) -> Result<String, PluginError> {
        if let Some(button) = Footer::from_node_id(&format!("{code}@{value}")) {
            let step = self.draft().step;
            return Ok(match (button, step) {
                (Footer::Cancel, _) => {
                    self.cancel(host);
                    return Ok(String::new());
                }
                (Footer::Back, s) => {
                    self.draft().step = s.saturating_sub(1).max(1);
                    String::new()
                }
                (Footer::Next, 1) => self.connect(host, None),
                (Footer::Next, 2) => {
                    if self.draft().linked {
                        self.draft().step = 3;
                        String::new()
                    } else {
                        "Your bank isn't linked yet. Finish in the browser, then press Check."
                            .into()
                    }
                }
                (Footer::Done, _) => {
                    self.finish(host)?;
                    return Ok(String::new());
                }
                _ => String::new(),
            });
        }
        let note = match (code, value, kind) {
            (PICKER, v, EventKind::Pressed) if v.starts_with("connect:") => {
                let id = &v["connect:".len()..];
                let entry = catalog::provider(id)
                    .filter(|p| p.available)
                    .ok_or_else(|| PluginError::UnknownId(id.into()))?;
                let made = {
                    let mut d = self.draft();
                    d.provider = Some(entry.id.clone());
                    d.pending_host = None;
                    d.connection.take()
                };
                // Changing the option drops a connection made with the other one.
                if let Some(conn) = made {
                    let _ = self.sync(host).disconnect(&conn);
                }
                String::new()
            }
            (SIMPLEFIN, "token", EventKind::Submitted(t)) => {
                let mut d = self.draft();
                d.token = t;
                d.pending_host = None;
                String::new()
            }
            (SIMPLEFIN, "approve-host", EventKind::Pressed) => {
                let approved = self.draft().pending_host.clone();
                self.connect(host, approved)
            }
            (PLAID, "client-id", EventKind::Submitted(t)) => {
                self.draft().plaid_client_id = t;
                String::new()
            }
            (PLAID, "secret", EventKind::Submitted(t)) => {
                self.draft().plaid_secret = t;
                String::new()
            }
            (PLAID, "env", EventKind::Selected(t)) => {
                self.draft().plaid_env = t;
                String::new()
            }
            (HANDOFF, "check", EventKind::Pressed) => self.check_link(host),
            (MAP, object_id, EventKind::Selected(path)) => {
                self.draft().map.insert(object_id.to_string(), path);
                String::new()
            }
            _ => return Err(PluginError::UnknownId(format!("{code}@{value}"))),
        };
        Ok(note)
    }

    fn list_event(&self, host: &dyn Host, code: &str, value: &str) -> Result<String, PluginError> {
        Ok(match (code, value) {
            (ADD, "add") => {
                self.list_note.lock().expect("bank list note").clear();
                self.open_setup(host);
                String::new()
            }
            (LIST, v) if v.starts_with("sync:") => {
                match self.sync(host).sync(&v["sync:".len()..], now_ms()) {
                    Ok(out) => format!(
                        "Synced: {} new, {} updated.{}",
                        out.report.added,
                        out.report.updated,
                        notes(&out.messages)
                    ),
                    Err(e) => e.to_string(),
                }
            }
            (LIST, v) if v.starts_with("disconnect:") => {
                match self.sync(host).disconnect(&v["disconnect:".len()..]) {
                    Ok(None) => "Disconnected. The bank secret is deleted from this device.".into(),
                    Ok(Some(e)) => format!(
                        "Disconnected here and the secret is deleted, but the provider said: {e}"
                    ),
                    Err(e) => e.to_string(),
                }
            }
            (central_plugin_sdk::setup::FOOTER, "done") => String::new(),
            _ => return Err(PluginError::UnknownId(format!("{code}@{value}"))),
        })
    }
}

/// Step 1's form for the chosen option.
fn provider_form(mut v: PanelView, d: &Setup) -> PanelView {
    match d.provider.as_deref() {
        Some(bank_sync::simplefin::ID) => {
            v = v
                .node(format!("{SIMPLEFIN}@divider"), NodeKind::Divider)
                .node(
                    format!("{SIMPLEFIN}@help"),
                    text(
                        "Make a setup token at SimpleFIN Bridge, then paste it here. Central \
                         claims it once and keeps the access in your system's secret store.",
                    ),
                )
                .node(
                    format!("{SIMPLEFIN}@token"),
                    NodeKind::TextInput {
                        placeholder: "SimpleFIN setup token".into(),
                        value: String::new(),
                    },
                );
            if let Some(h) = &d.pending_host {
                v = v.node(
                    format!("{SIMPLEFIN}@approve-host"),
                    button(&format!("I trust {h}, connect"), false),
                );
            }
        }
        Some(plaid::ID) => {
            v = v
                .node(format!("{PLAID}@divider"), NodeKind::Divider)
                .node(
                    format!("{PLAID}@terms"),
                    text(
                        "You use your own Plaid account and keys, so you are Plaid's customer \
                         under Plaid's terms. Plaid's Trial plan is free for a few bank logins; \
                         sign up at plaid.com to get a client ID and secret.",
                    ),
                )
                .node(
                    format!("{PLAID}@client-id"),
                    NodeKind::TextInput {
                        placeholder: "Plaid client ID".into(),
                        value: d.plaid_client_id.clone(),
                    },
                )
                // The secret is never echoed back into the field.
                .node(
                    format!("{PLAID}@secret"),
                    NodeKind::TextInput {
                        placeholder: if d.plaid_secret.is_empty() {
                            "Plaid secret".into()
                        } else {
                            "Plaid secret (entered)".into()
                        },
                        value: String::new(),
                    },
                )
                .node(
                    format!("{PLAID}@env"),
                    NodeKind::Select {
                        label: "Plaid environment".into(),
                        options: vec!["sandbox".into(), "production".into()],
                        value: if d.plaid_env.is_empty() {
                            "sandbox".into()
                        } else {
                            d.plaid_env.clone()
                        },
                    },
                );
        }
        _ => {}
    }
    v
}

fn note(v: PanelView, note: &str) -> PanelView {
    if note.is_empty() {
        return v;
    }
    v.node(
        format!("{LIST}@note"),
        NodeKind::Message {
            author: "Finance".into(),
            text: note.into(),
        },
    )
}

fn notes(messages: &[String]) -> String {
    if messages.is_empty() {
        String::new()
    } else {
        format!(" SimpleFIN says: {}", messages.join(" "))
    }
}

impl Plugin for Finance {
    fn manifest(&self) -> &Manifest {
        plugin_manifest()
    }

    /// App start: sync connections whose last sync is over 12 hours old.
    fn activate(&self, host: &dyn Host) -> Result<(), PluginError> {
        self.sync(host).sync_due(now_ms());
        Ok(())
    }

    fn panels(&self) -> Option<&dyn Panels> {
        Some(self)
    }

    fn commands(&self) -> Option<&dyn Commands> {
        Some(self)
    }
}

fn button(label: &str, primary: bool) -> NodeKind {
    NodeKind::Button {
        label: label.into(),
        primary,
    }
}

fn text(t: impl Into<String>) -> NodeKind {
    NodeKind::Text { text: t.into() }
}

impl Commands for Finance {
    fn list(&self) -> Vec<Command> {
        vec![
            Command::new(CONNECT_COMMAND, "Connect a bank", "landmark"),
            Command::new(LIST_COMMAND, "Bank connections", "landmark"),
        ]
    }

    fn run(&self, _host: &dyn Host, id: &str) -> Result<CommandOutcome, PluginError> {
        match id {
            CONNECT_COMMAND => {
                *self.draft() = Setup::fresh();
                Ok(CommandOutcome::OpenPanel(SETUP_PANEL.into()))
            }
            LIST_COMMAND => Ok(CommandOutcome::OpenPanel(PANEL.into())),
            other => Err(PluginError::UnknownId(other.into())),
        }
    }
}

impl Panels for Finance {
    fn view(&self, host: &dyn Host, panel_id: &str) -> Result<PanelView, PluginError> {
        match panel_id {
            SETUP_PANEL => Ok(self.setup_view(host)),
            PANEL => Ok(self.list_view(host)),
            other => Err(PluginError::UnknownId(other.into())),
        }
    }

    fn on_event(&self, host: &dyn Host, event: PanelEvent) -> Result<(), PluginError> {
        let (code, value) = event
            .node_id
            .split_once('@')
            .ok_or_else(|| PluginError::UnknownId(event.node_id.clone()))?;
        match event.panel_id.as_str() {
            SETUP_PANEL => {
                let note = self.setup_event(host, code, value, event.kind)?;
                self.draft().note = note;
                host.refresh(Seam::Panel(SETUP_PANEL.into()));
            }
            PANEL => {
                let note = self.list_event(host, code, value)?;
                *self.list_note.lock().expect("bank list note") = note;
                host.refresh(Seam::Panel(PANEL.into()));
            }
            other => return Err(PluginError::UnknownId(other.into())),
        }
        Ok(())
    }
}

/// `YYYY-MM-DD HH:MM UTC` for the connection list.
fn bank_sync_time(ms: i64) -> String {
    let days = ms.div_euclid(86_400_000);
    let mins = ms.rem_euclid(86_400_000) / 60_000;
    // Civil from days (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02} UTC", mins / 60, mins % 60)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bank_sync::test_host::TestHost;
    use bank_sync::FixtureTransport;

    /// Dewey: `PLG.BNK.410.001.DSK`
    #[test]
    fn plg_bnk_410_001_connect_a_bank_picker() {
        let finance = Finance::with_transport(Arc::new(FixtureTransport::new()));
        let host = TestHost::default();
        let view = finance.view(&host, PANEL).unwrap();

        // Two cards, one per option, with cost, "as of" date and data path from plugin.toml.
        let cards: Vec<_> = view
            .nodes
            .iter()
            .filter(|n| n.id.starts_with(PICKER) && matches!(n.kind, NodeKind::Row { .. }))
            .collect();
        assert_eq!(cards.len(), 2);
        for (card, entry) in cards.iter().zip(catalog::providers()) {
            assert_eq!(card.id, format!("{PICKER}@{}", entry.id));
            let NodeKind::Row {
                title, subtitle, ..
            } = &card.kind
            else {
                unreachable!()
            };
            assert_eq!(title, &entry.label);
            assert!(subtitle.contains(&entry.cost), "{subtitle}");
            assert!(subtitle.contains(&format!("as of {}", entry.cost_as_of)));
            assert!(subtitle.contains(&entry.data_path));
        }
        assert!(view
            .nodes
            .iter()
            .all(|n| n.id == "heading" || n.id.starts_with("PLG.BNK.")));

        // Choosing SimpleFIN opens its paste-token form.
        finance
            .on_event(
                &host,
                PanelEvent::new(
                    PANEL,
                    format!("{PICKER}@connect:simplefin"),
                    EventKind::Pressed,
                ),
            )
            .unwrap();
        let view = finance.view(&host, PANEL).unwrap();
        assert!(view
            .nodes
            .iter()
            .any(|n| n.id == format!("{SIMPLEFIN}@token")));

        // A token for a host outside simplefin.org asks for a yes and makes no call.
        let off = base64::Engine::encode(
            &base64::engine::general_purpose::STANDARD,
            "https://bank.example.com/claim/x",
        );
        finance
            .on_event(
                &host,
                PanelEvent::new(
                    PANEL,
                    format!("{SIMPLEFIN}@token"),
                    EventKind::Submitted(off),
                ),
            )
            .unwrap();
        let view = finance.view(&host, PANEL).unwrap();
        assert!(view
            .nodes
            .iter()
            .any(|n| n.id == format!("{SIMPLEFIN}@approve-host")));

        // Choosing Plaid opens the keys form, with Plaid's terms on it.
        finance
            .on_event(
                &host,
                PanelEvent::new(
                    PANEL,
                    format!("{PICKER}@connect:plaid-direct"),
                    EventKind::Pressed,
                ),
            )
            .unwrap();
        let view = finance.view(&host, PANEL).unwrap();
        for id in ["client-id", "secret", "env", "start", "terms"] {
            assert!(
                view.nodes.iter().any(|n| n.id == format!("{PLAID}@{id}")),
                "{id}"
            );
        }
        assert_eq!(bank_sync_time(0), "1970-01-01 00:00 UTC");
    }
}
