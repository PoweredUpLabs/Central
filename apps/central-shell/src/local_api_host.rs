//! Host glue for the local HTTP API and settings-api surface.

use std::cell::RefCell;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::rc::Rc;
use std::sync::Arc;

use db_core::{LocalApiKeyAccess, VaultManager};
use local_api::{AuthState, LocalApiConfig, LocalApiServer};
use slint::{ComponentHandle, Global, ModelRc, SharedString, VecModel};
use ui_bridge::{apply_settings_intent, SettingsIntent, SettingsState};

use crate::{CentralShell, SettingsApiBridge, SettingsApiHost, SettingsApiKeyRow};

struct HostSlot {
    vault: Arc<std::sync::Mutex<VaultManager>>,
    auth: AuthState,
    settings: SettingsState,
    running: bool,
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
        let _ = vault.create_local_api_key(&[space], LocalApiKeyAccess::Read);
    }
    let vault = Arc::new(std::sync::Mutex::new(vault));
    let auth = AuthState::new();
    let mut settings = SettingsState::new(data_dir);
    settings.local_api_enabled = false;
    settings.local_api_challenge = auth.current_challenge();
    let slot = Rc::new(RefCell::new(HostSlot {
        vault,
        auth,
        settings,
        running: false,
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
    settings.local_api_challenge = auth.current_challenge();
    let slot = Rc::new(RefCell::new(HostSlot {
        vault,
        auth,
        settings,
        running: false,
    }));
    publish(window, &slot.borrow());
    wire_callbacks(window, slot);
}

/// Start the loopback API when settings have it enabled (login path).
pub async fn maybe_start_on_login(
    vault: Arc<std::sync::Mutex<VaultManager>>,
    enabled: bool,
) -> Result<Option<LocalApiServer>, local_api::ApiError> {
    if !enabled {
        return Ok(None);
    }
    let cfg = LocalApiConfig {
        bind: SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 31009),
        enabled: true,
    };
    Ok(Some(LocalApiServer::start(vault, cfg).await?))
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
    bridge.set_bind_label(SharedString::from("127.0.0.1:31009"));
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
            SettingsApiKeyRow {
                key_id: SharedString::from(k.key_id),
                prefix: SharedString::from(prefix),
                access: SharedString::from(k.access.as_str()),
                spaces: SharedString::from(k.space_ids.join(",")),
            }
        })
        .collect();
    bridge.set_keys(ModelRc::new(VecModel::from(rows)));
}
