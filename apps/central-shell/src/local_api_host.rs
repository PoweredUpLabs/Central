//! Host glue for the local HTTP API and settings-api surface.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex as StdMutex};

use db_core::{LocalApiKeyAccess, VaultManager};
use local_api::{loopback_bind, AuthState, LocalApiConfig, LocalApiServer};
use slint::{ComponentHandle, Global, ModelRc, SharedString, VecModel};
use ui_bridge::{apply_settings_intent, SettingsIntent, SettingsState};

use crate::{CentralShell, SettingsApiBridge, SettingsApiHost, SettingsApiKeyRow};

struct HostSlot {
    vault: Arc<std::sync::Mutex<VaultManager>>,
    auth: AuthState,
    settings: SettingsState,
    running: bool,
    port_error: Option<String>,
}

/// Wire the standalone Settings API host used by acceptance tests.
pub fn wire_settings_api_host(window: &SettingsApiHost) -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|e| e.to_string())?;
    let vault = VaultManager::init_or_load(dir.path()).map_err(|e| e.to_string())?;
    let data_dir = vault.data_dir().to_path_buf();
    // Seed one space-scoped key so the list/revoke UI has a row.
    {
        let space = vault
            .list_spaces()
            .map_err(|e| e.to_string())?
            .into_iter()
            .next()
            .ok_or_else(|| "no space".to_string())?
            .space_id;
        let _ = vault.create_local_api_key_with_grant(
            &[space],
            LocalApiKeyAccess::ReadWrite,
            &db_core::LocalApiKeyGrant {
                label: Some("Claude".into()),
                ..db_core::LocalApiKeyGrant::default()
            },
        );
    }
    let vault = Arc::new(std::sync::Mutex::new(vault));
    let auth = AuthState::new();
    let mut settings = SettingsState::new(data_dir);
    settings.local_api_enabled = false;
    settings.local_api_port = local_api::DEFAULT_PORT;
    settings.local_api_challenge = auth.current_challenge();
    let slot = Rc::new(RefCell::new(HostSlot {
        vault,
        auth,
        settings,
        running: false,
        port_error: None,
    }));
    std::mem::forget(dir);
    publish(window, &slot.borrow());
    wire_callbacks(window, slot);
    Ok(())
}

/// Wire settings-api onto the live shell (user vault).
pub fn wire_settings_api_shell(window: &CentralShell, vault: Arc<std::sync::Mutex<VaultManager>>) {
    let data_dir = vault
        .lock()
        .ok()
        .map(|v| v.data_dir().to_path_buf())
        .unwrap_or_default();
    let auth = AuthState::new();
    let mut settings = SettingsState::new(data_dir);
    settings.local_api_enabled = vault
        .lock()
        .ok()
        .map(|v| local_api_enabled(&v))
        .unwrap_or(false);
    settings.local_api_port = vault
        .lock()
        .ok()
        .map(|v| local_api_port(&v))
        .unwrap_or(local_api::DEFAULT_PORT);
    settings.local_api_challenge = auth.current_challenge();
    let slot = Rc::new(RefCell::new(HostSlot {
        vault,
        auth,
        settings,
        running: false,
        port_error: None,
    }));
    publish(window, &slot.borrow());
    wire_callbacks(window, slot);
}

/// Why the last start failed (for example the port is in use), shown in Settings.
static LAST_START_ERROR: StdMutex<Option<String>> = StdMutex::new(None);

fn set_start_error(err: Option<String>) {
    if let Ok(mut slot) = LAST_START_ERROR.lock() {
        *slot = err;
    }
}

fn start_error() -> Option<String> {
    LAST_START_ERROR.lock().ok().and_then(|s| s.clone())
}

/// Start the loopback API when settings have it enabled (login path), on the
/// saved port (`ENG.SRV.050.205.SVR`). A port in use is an error, never a
/// silent move to another port. With the `ai` feature the AI plugin's
/// `POST /mcp` rides on the same listener.
pub async fn maybe_start_on_login(
    vault: Arc<std::sync::Mutex<VaultManager>>,
    enabled: bool,
) -> Result<Option<LocalApiServer>, local_api::ApiError> {
    if !enabled {
        return Ok(None);
    }
    let port = vault
        .lock()
        .ok()
        .map(|v| local_api_port(&v))
        .unwrap_or(local_api::DEFAULT_PORT);
    let cfg = LocalApiConfig {
        bind: loopback_bind(port),
        enabled: true,
    };
    #[cfg(feature = "plugin-ai")]
    let started = LocalApiServer::start_with_routes(
        vault.clone(),
        cfg,
        central_plugin_ai::mcp::router(vault),
    )
    .await;
    #[cfg(not(feature = "plugin-ai"))]
    let started = LocalApiServer::start(vault, cfg).await;
    match started {
        Ok(server) => {
            set_start_error(None);
            Ok(Some(server))
        }
        Err(err) => {
            set_start_error(Some(match &err {
                local_api::ApiError::Io(e) if e.kind() == std::io::ErrorKind::AddrInUse => {
                    format!("Port {port} is in use. Pick another port and restart Central.")
                }
                other => format!("Local API did not start: {other}"),
            }));
            Err(err)
        }
    }
}

/// Saved loopback port, or the default 47231.
pub fn local_api_port(vault: &VaultManager) -> u16 {
    vault
        .get_object("account-settings")
        .ok()
        .flatten()
        .and_then(|doc| match doc.public_properties.get("local_api_port") {
            Some(db_core::PropertyValue::Number(n)) => ui_bridge::valid_local_api_port(*n),
            _ => None,
        })
        .unwrap_or(local_api::DEFAULT_PORT)
}

pub fn local_api_enabled(vault: &VaultManager) -> bool {
    vault
        .get_object("account-settings")
        .ok()
        .flatten()
        .and_then(|doc| {
            doc.public_properties
                .get("local_api_enabled")
                .and_then(db_core::PropertyValue::as_bool)
        })
        .unwrap_or(false)
}

fn wire_callbacks<W>(window: &W, slot: Rc<RefCell<HostSlot>>)
where
    W: ComponentHandle + 'static,
    for<'a> SettingsApiBridge<'a>: Global<'a, W>,
{
    {
        let slot = slot.clone();
        let weak = window.as_weak();
        window
            .global::<SettingsApiBridge>()
            .on_toggle_enabled(move || {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                let mut host = slot.borrow_mut();
                let next = !host.settings.local_api_enabled;
                {
                    let vault = host.vault.clone();
                    let guard = vault.lock().expect("vault");
                    let _ = apply_settings_intent(
                        Some(&guard),
                        &mut host.settings,
                        &SettingsIntent::SetLocalApiEnabled { enabled: next },
                    );
                }
                if next {
                    let _ = apply_settings_intent(
                        None,
                        &mut host.settings,
                        &SettingsIntent::StartLocalApi,
                    );
                    host.running = true;
                    host.settings.local_api_challenge = host.auth.current_challenge();
                } else {
                    let _ = apply_settings_intent(
                        None,
                        &mut host.settings,
                        &SettingsIntent::StopLocalApi,
                    );
                    host.running = false;
                }
                publish(&window, &host);
            });
    }
    {
        let slot = slot.clone();
        let weak = window.as_weak();
        window
            .global::<SettingsApiBridge>()
            .on_refresh_challenge(move || {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                let mut host = slot.borrow_mut();
                host.settings.local_api_challenge = host.auth.refresh();
                let _ = apply_settings_intent(
                    None,
                    &mut host.settings,
                    &SettingsIntent::RefreshLocalApiChallenge,
                );
                publish(&window, &host);
            });
    }
    {
        let slot = slot.clone();
        let weak = window.as_weak();
        window
            .global::<SettingsApiBridge>()
            .on_revoke_key(move |key_id| {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                let mut host = slot.borrow_mut();
                let key_id = key_id.to_string();
                {
                    let vault = host.vault.clone();
                    let guard = vault.lock().expect("vault");
                    let _ = apply_settings_intent(
                        Some(&guard),
                        &mut host.settings,
                        &SettingsIntent::RevokeLocalApiKey {
                            key_id: key_id.clone(),
                        },
                    );
                    let _ = guard.revoke_local_api_key(&key_id);
                }
                publish(&window, &host);
            });
    }
    {
        let slot = slot.clone();
        let weak = window.as_weak();
        window
            .global::<SettingsApiBridge>()
            .on_set_port(move |text| {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                let mut host = slot.borrow_mut();
                let result = text
                    .trim()
                    .parse::<u16>()
                    .map_err(|_| "Enter a port from 1024 to 65535.".to_string())
                    .and_then(|port| {
                        let vault = host.vault.clone();
                        let guard = vault.lock().expect("vault");
                        apply_settings_intent(
                            Some(&guard),
                            &mut host.settings,
                            &SettingsIntent::SetLocalApiPort { port },
                        )
                        .map(|_| ())
                        .map_err(|e| e.to_string())
                    });
                host.port_error = result.err();
                publish(&window, &host);
            });
    }
    {
        let slot = slot.clone();
        let weak = window.as_weak();
        window
            .global::<SettingsApiBridge>()
            .on_toggle_scope(move |key_id, scope| {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                let host = slot.borrow();
                {
                    let guard = host.vault.lock().expect("vault");
                    if let Ok(Some(key)) = guard.get_local_api_key(key_id.as_str()) {
                        let mut scopes = key.effective_scopes();
                        let scope = scope.to_string();
                        if let Some(pos) = scopes.iter().position(|s| *s == scope) {
                            scopes.remove(pos);
                        } else {
                            scopes.push(scope);
                        }
                        let _ = guard.set_local_api_key_scopes(&key.key_id, &scopes);
                    }
                }
                publish(&window, &host);
            });
    }
    {
        let slot = slot.clone();
        let weak = window.as_weak();
        window.global::<SettingsApiBridge>().on_start_api(move || {
            let Some(window) = weak.upgrade() else {
                return;
            };
            let mut host = slot.borrow_mut();
            host.running = true;
            host.settings.local_api_enabled = true;
            publish(&window, &host);
        });
    }
    {
        let slot = slot.clone();
        let weak = window.as_weak();
        window.global::<SettingsApiBridge>().on_stop_api(move || {
            let Some(window) = weak.upgrade() else {
                return;
            };
            let mut host = slot.borrow_mut();
            host.running = false;
            host.settings.local_api_enabled = false;
            publish(&window, &host);
        });
    }
}

fn publish<W>(window: &W, host: &HostSlot)
where
    W: ComponentHandle,
    for<'a> SettingsApiBridge<'a>: Global<'a, W>,
{
    let bridge = window.global::<SettingsApiBridge>();
    bridge.set_api_enabled(host.settings.local_api_enabled);
    let port = host.settings.local_api_port;
    bridge.set_bind_label(SharedString::from(format!("127.0.0.1:{port}")));
    bridge.set_port_text(SharedString::from(port.to_string()));
    bridge.set_port_error(SharedString::from(
        host.port_error
            .clone()
            .or_else(start_error)
            .unwrap_or_default(),
    ));
    bridge.set_challenge(SharedString::from(
        host.settings.local_api_challenge.clone(),
    ));
    let keys = host
        .vault
        .lock()
        .expect("vault")
        .list_local_api_keys()
        .unwrap_or_default();
    let summary = format!("keys:{}", keys.len());
    bridge.set_keys_summary(SharedString::from(summary));
    bridge.set_status_line(SharedString::from(
        if host.running || host.settings.local_api_enabled {
            "Local API listening on loopback"
        } else {
            "Local API is off"
        },
    ));
    let rows: Vec<SettingsApiKeyRow> = keys
        .into_iter()
        .map(|k| {
            let prefix = k.display_prefix();
            let scopes = k.effective_scopes();
            let has = |s: &str| scopes.iter().any(|x| x == s);
            // A key made before tiers counts as public remote (no private read).
            let tier = k.tier.unwrap_or(db_core::AiTier::PublicRemote);
            SettingsApiKeyRow {
                key_id: SharedString::from(k.key_id.clone()),
                prefix: SharedString::from(prefix),
                access: SharedString::from(k.access.as_str()),
                spaces: SharedString::from(space_names(&host.vault, &k.space_ids)),
                label: SharedString::from(k.label.clone().unwrap_or_default()),
                tier: SharedString::from(tier.label()),
                can_write: k.access == LocalApiKeyAccess::ReadWrite,
                may_read_private: tier.may_read_private(),
                objects_read: has(db_core::SCOPE_OBJECTS_READ),
                objects_write: has(db_core::SCOPE_OBJECTS_WRITE),
                tasks_write: has(db_core::SCOPE_TASKS_WRITE),
                private_read: has(db_core::SCOPE_PRIVATE_READ),
            }
        })
        .collect();
    bridge.set_keys(ModelRc::new(VecModel::from(rows)));
}

/// Space names for a key row, in the key's order.
fn space_names(vault: &Arc<std::sync::Mutex<VaultManager>>, ids: &[String]) -> String {
    let spaces = vault
        .lock()
        .ok()
        .and_then(|v| v.list_spaces().ok())
        .unwrap_or_default();
    ids.iter()
        .map(|id| {
            spaces
                .iter()
                .find(|s| &s.space_id == id)
                .map(|s| s.name.clone())
                .unwrap_or_else(|| id.clone())
        })
        .collect::<Vec<_>>()
        .join(", ")
}
