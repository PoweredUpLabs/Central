//! Finance: Central's finance plugin. It pulls bank transactions into the Space as ledger
//! objects through two labelled options, SimpleFIN and Plaid with your own keys
//! (`PLG.BNK`, issue #212). Bank code lives here, never in Central's core.
//!
//! The UI is one panel, `bank.connect`, built from the SDK's panel nodes: the Connect a bank
//! picker (one card per option with cost, "as of" date and data path, `PLG.BNK.410.001.DSK`),
//! the SimpleFIN paste-token form (`PLG.BNK.410.201.DSK`), the Plaid keys form
//! (`PLG.BNK.420.201.DSK`) and the connection list with Sync now and Disconnect
//! (`PLG.BNK.610.101.DSK`, `PLG.BNK.610.401.DSK`). Node ids are the Dewey code, then `@` and the
//! control's value, the form shell tests select by.

use std::sync::{Arc, Mutex};

use central_plugin_sdk::{
    export_plugin, EventKind, Host, Manifest, NodeKind, PanelEvent, PanelView, Panels, Plugin,
    PluginError, Seam,
};

pub mod bank_sync;
pub mod catalog;

use bank_sync::plaid::{self, PlaidEnv};
use bank_sync::service::{now_ms, status, BankSync};
use bank_sync::{BankError, HttpTransport, UreqTransport};

export_plugin!(Finance::default);

/// The panel's id in `plugin.toml`.
pub const PANEL: &str = "bank.connect";
pub const PICKER: &str = "PLG.BNK.410.001.DSK";
pub const SIMPLEFIN: &str = "PLG.BNK.410.201.DSK";
pub const PLAID: &str = "PLG.BNK.420.201.DSK";
pub const SYNC: &str = "PLG.BNK.610.101.DSK";
pub const SECRETS: &str = "PLG.BNK.610.401.DSK";

pub struct Finance {
    transport: Arc<dyn HttpTransport>,
    form: Mutex<Form>,
}

impl Default for Finance {
    fn default() -> Self {
        Self::with_transport(Arc::new(UreqTransport::default()))
    }
}

/// What the user has typed and what the panel shows next. Secrets typed here stay in memory
/// only until they are stored.
#[derive(Default)]
struct Form {
    /// Which option's form is open: `simplefin` or `plaid-direct`.
    open: Option<String>,
    token: String,
    /// A non-simplefin.org host waiting for the user's yes, with its token.
    pending_host: Option<String>,
    plaid_client_id: String,
    plaid_secret: String,
    plaid_env: String,
    /// Connection id and Hosted Link URL while the user links in the browser.
    plaid_link: Option<(String, String)>,
    note: String,
}

impl Finance {
    pub fn with_transport(transport: Arc<dyn HttpTransport>) -> Self {
        Self {
            transport,
            form: Mutex::new(Form::default()),
        }
    }

    fn sync<'a>(&self, host: &'a dyn Host) -> BankSync<'a> {
        BankSync::new(host, self.transport.clone())
    }

    fn connect_simplefin(&self, host: &dyn Host, approved: Option<String>) -> String {
        let token = self.form.lock().expect("finance form").token.clone();
        match self
            .sync(host)
            .connect_simplefin(&token, approved.as_deref(), now_ms())
        {
            Ok((_, first)) => {
                let mut f = self.form.lock().expect("finance form");
                f.token.clear();
                f.pending_host = None;
                f.open = None;
                match first {
                    Ok(out) => format!(
                        "SimpleFIN connected: {} new transactions.{}",
                        out.report.added,
                        notes(&out.messages)
                    ),
                    Err(e) => format!("SimpleFIN connected, but the first sync failed. {e}"),
                }
            }
            Err(BankError::HostNeedsApproval(host)) => {
                self.form.lock().expect("finance form").pending_host = Some(host.clone());
                BankError::HostNeedsApproval(host).to_string()
            }
            Err(e) => e.to_string(),
        }
    }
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
}

fn node(view: PanelView, id: String, kind: NodeKind) -> PanelView {
    view.node(id, kind)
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

impl Panels for Finance {
    fn view(&self, host: &dyn Host, panel_id: &str) -> Result<PanelView, PluginError> {
        if panel_id != PANEL {
            return Err(PluginError::UnknownId(panel_id.into()));
        }
        let form = self.form.lock().expect("finance form");
        let mut v = PanelView::new("Bank sync").node(
            "heading",
            NodeKind::Heading {
                text: "Connect a bank".into(),
            },
        );

        // The picker: one card per option, cost and data path exactly as in plugin.toml.
        for p in catalog::providers() {
            v = node(
                v,
                format!("{PICKER}@{}", p.id),
                NodeKind::Row {
                    icon: "landmark".into(),
                    title: p.label.clone(),
                    subtitle: format!(
                        "{} (as of {}). Data path: {}.",
                        p.cost, p.cost_as_of, p.data_path
                    ),
                    trailing: if p.available { "" } else { "Coming soon" }.into(),
                },
            );
            if p.available {
                v = node(
                    v,
                    format!("{PICKER}@connect:{}", p.id),
                    button(&format!("Connect with {}", p.label), false),
                );
            }
        }

        match form.open.as_deref() {
            Some(bank_sync::simplefin::ID) => {
                v = node(v, format!("{SIMPLEFIN}@divider"), NodeKind::Divider);
                v = node(
                    v,
                    format!("{SIMPLEFIN}@help"),
                    text(
                        "Make a setup token at SimpleFIN Bridge, then paste it here. Central \
                         claims it once and keeps the access in your system's secret store.",
                    ),
                );
                v = node(
                    v,
                    format!("{SIMPLEFIN}@token"),
                    NodeKind::TextInput {
                        placeholder: "SimpleFIN setup token".into(),
                        value: String::new(),
                    },
                );
                v = node(
                    v,
                    format!("{SIMPLEFIN}@claim"),
                    button("Connect SimpleFIN", true),
                );
                if let Some(h) = &form.pending_host {
                    v = node(
                        v,
                        format!("{SIMPLEFIN}@approve-host"),
                        button(&format!("I trust {h}, connect"), false),
                    );
                }
            }
            Some(plaid::ID) => {
                v = node(v, format!("{PLAID}@divider"), NodeKind::Divider);
                v = node(
                    v,
                    format!("{PLAID}@terms"),
                    text(
                        "You use your own Plaid account and keys, so you are Plaid's customer \
                         under Plaid's terms. Plaid's Trial plan is free for a few bank logins; \
                         sign up at plaid.com to get a client ID and secret.",
                    ),
                );
                v = node(
                    v,
                    format!("{PLAID}@client-id"),
                    NodeKind::TextInput {
                        placeholder: "Plaid client ID".into(),
                        value: form.plaid_client_id.clone(),
                    },
                );
                // The secret is never echoed back into the field.
                v = node(
                    v,
                    format!("{PLAID}@secret"),
                    NodeKind::TextInput {
                        placeholder: if form.plaid_secret.is_empty() {
                            "Plaid secret".into()
                        } else {
                            "Plaid secret (entered)".into()
                        },
                        value: String::new(),
                    },
                );
                v = node(
                    v,
                    format!("{PLAID}@env"),
                    NodeKind::Select {
                        label: "Plaid environment".into(),
                        options: vec!["sandbox".into(), "production".into()],
                        value: if form.plaid_env.is_empty() {
                            "sandbox".into()
                        } else {
                            form.plaid_env.clone()
                        },
                    },
                );
                match &form.plaid_link {
                    None => {
                        v = node(v, format!("{PLAID}@start"), button("Link a bank", true));
                    }
                    Some((_, url)) => {
                        v = node(
                            v,
                            format!("{PLAID}@link-url"),
                            text(format!(
                                "Open this page in your browser to link your bank: {url}"
                            )),
                        );
                        v = node(
                            v,
                            format!("{PLAID}@check"),
                            button("I've finished linking", true),
                        );
                    }
                }
            }
            _ => {}
        }

        // Connections.
        let connections = self.sync(host).connections().unwrap_or_default();
        let live: Vec<_> = connections
            .iter()
            .filter(|c| c.status != status::DISCONNECTED)
            .collect();
        if !live.is_empty() {
            v = node(v, format!("{SYNC}@divider"), NodeKind::Divider);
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
            v = node(
                v,
                format!("{SYNC}@conn:{}", c.id),
                NodeKind::Row {
                    icon: "landmark".into(),
                    title: label,
                    subtitle: format!("{state}, {last}"),
                    trailing: String::new(),
                },
            );
            if !c.message.is_empty() {
                v = node(
                    v,
                    format!("{SYNC}@message:{}", c.id),
                    text(c.message.clone()),
                );
            }
            v = node(
                v,
                format!("{SYNC}@sync:{}", c.id),
                button("Sync now", false),
            );
            v = node(
                v,
                format!("{SECRETS}@disconnect:{}", c.id),
                button("Disconnect", false),
            );
        }

        if !form.note.is_empty() {
            v = node(
                v,
                format!("{SYNC}@note"),
                NodeKind::Message {
                    author: "Finance".into(),
                    text: form.note.clone(),
                },
            );
        }
        Ok(v)
    }

    fn on_event(&self, host: &dyn Host, event: PanelEvent) -> Result<(), PluginError> {
        if event.panel_id != PANEL {
            return Err(PluginError::UnknownId(event.panel_id));
        }
        let (code, value) = event
            .node_id
            .split_once('@')
            .ok_or_else(|| PluginError::UnknownId(event.node_id.clone()))?;
        let note = match (code, value, event.kind) {
            (PICKER, v, EventKind::Pressed) if v.starts_with("connect:") => {
                let id = &v["connect:".len()..];
                let entry = catalog::provider(id)
                    .filter(|p| p.available)
                    .ok_or_else(|| PluginError::UnknownId(id.into()))?;
                let mut f = self.form.lock().expect("finance form");
                f.open = Some(entry.id.clone());
                f.pending_host = None;
                String::new()
            }
            (SIMPLEFIN, "token", EventKind::Submitted(t)) => {
                {
                    let mut f = self.form.lock().expect("finance form");
                    f.token = t;
                    f.pending_host = None;
                }
                self.connect_simplefin(host, None)
            }
            (SIMPLEFIN, "claim", EventKind::Pressed) => self.connect_simplefin(host, None),
            (SIMPLEFIN, "approve-host", EventKind::Pressed) => {
                let approved = self.form.lock().expect("finance form").pending_host.clone();
                self.connect_simplefin(host, approved)
            }
            (PLAID, "client-id", EventKind::Submitted(t)) => {
                self.form.lock().expect("finance form").plaid_client_id = t;
                String::new()
            }
            (PLAID, "secret", EventKind::Submitted(t)) => {
                self.form.lock().expect("finance form").plaid_secret = t;
                String::new()
            }
            (PLAID, "env", EventKind::Selected(t)) => {
                self.form.lock().expect("finance form").plaid_env = t;
                String::new()
            }
            (PLAID, "start", EventKind::Pressed) => {
                let (id, secret, env) = {
                    let f = self.form.lock().expect("finance form");
                    (
                        f.plaid_client_id.clone(),
                        f.plaid_secret.clone(),
                        PlaidEnv::from_key(&f.plaid_env).unwrap_or(PlaidEnv::Sandbox),
                    )
                };
                match self.sync(host).start_plaid(&id, &secret, env, now_ms()) {
                    Ok(link) => {
                        let mut f = self.form.lock().expect("finance form");
                        f.plaid_secret.clear();
                        f.plaid_link = Some(link);
                        "Open the link in your browser, link your bank, then come back.".into()
                    }
                    Err(e) => e.to_string(),
                }
            }
            (PLAID, "check", EventKind::Pressed) => {
                let link = self.form.lock().expect("finance form").plaid_link.clone();
                let Some((conn, _)) = link else {
                    return Ok(());
                };
                match self.sync(host).finish_plaid_link(
                    &conn,
                    plaid::POLL_EVERY,
                    plaid::POLL_FOR,
                    &std::thread::sleep,
                    &now_ms,
                ) {
                    Ok(true) => {
                        let mut f = self.form.lock().expect("finance form");
                        f.plaid_link = None;
                        f.open = None;
                        "Your bank is linked through Plaid and the first sync ran.".into()
                    }
                    Ok(false) => "Plaid hasn't seen the link finish yet. Try again after \
                                  finishing in the browser."
                        .into(),
                    Err(e) => e.to_string(),
                }
            }
            (SYNC, v, EventKind::Pressed) if v.starts_with("sync:") => {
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
            (SECRETS, v, EventKind::Pressed) if v.starts_with("disconnect:") => {
                match self.sync(host).disconnect(&v["disconnect:".len()..]) {
                    Ok(None) => "Disconnected. The bank secret is deleted from this device.".into(),
                    Ok(Some(e)) => format!(
                        "Disconnected here and the secret is deleted, but the provider said: {e}"
                    ),
                    Err(e) => e.to_string(),
                }
            }
            _ => return Err(PluginError::UnknownId(event.node_id)),
        };
        self.form.lock().expect("finance form").note = note;
        host.refresh(Seam::Panel(PANEL.into()));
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
