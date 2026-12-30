//! Sprint 50 — settings panels wiring (vault, devices, network, PIN).

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use db_core::VaultManager;
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use ui_bridge::{
    apply_settings_intent, is_vault_key, lock_for_startup, refresh_from_vault, NetworkMode,
    SettingsIntent, SettingsState,
};

use crate::onboarding::turn_on_lock;
use crate::vault_key_blur;
use crate::{CentralShell, SettingsUiBridge, UiCatalogRow, UiDeviceRow};

struct SettingsSlot {
    state: SettingsState,
    vault: Arc<Mutex<VaultManager>>,
}

pub fn wire_settings_ui(window: &CentralShell, vault: Arc<Mutex<VaultManager>>) {
    let data_dir = vault.lock().expect("vault").data_dir().to_path_buf();
    let mut state = SettingsState::new(data_dir);
    if let Ok(v) = vault.lock() {
        let _ = refresh_from_vault(&v, &mut state);
    }
    // SHL.SET.060.001/002 — with a PIN or password set, the app opens locked.
    lock_for_startup(&mut state);
    let slot = Rc::new(RefCell::new(SettingsSlot { state, vault }));
    publish(window, &slot.borrow().state);

    wire_unit(
        window,
        &slot,
        |bridge, cb| bridge.on_reveal_phrase(cb),
        |s| SettingsIntent::RevealPhrase,
    );
    wire_unit(
        window,
        &slot,
        |bridge, cb| bridge.on_copy_phrase(cb),
        |_| SettingsIntent::CopyPhrase,
    );
    wire_unit(
        window,
        &slot,
        |bridge, cb| bridge.on_set_network_default(cb),
        |_| SettingsIntent::SetNetworkMode {
            mode: NetworkMode::DefaultRelay,
        },
    );
    {
        let slot = slot.clone();
        let weak = window.as_weak();
        window
            .global::<SettingsUiBridge>()
            .on_set_network_self_hosted(move || {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                // File picker for client config when available; tests import via callback arg.
                let toml = match crate::pick_file_via_portal() {
                    Some(path) => std::fs::read_to_string(&path).unwrap_or_default(),
                    None => window
                        .global::<SettingsUiBridge>()
                        .get_node_config_toml()
                        .to_string(),
                };
                if toml.trim().is_empty() {
                    return;
                }
                apply_and_publish(&window, &slot, SettingsIntent::ImportNodeConfig { toml });
            });
    }
    {
        let slot = slot.clone();
        let weak = window.as_weak();
        window
            .global::<SettingsUiBridge>()
            .on_import_node_config(move |toml| {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                apply_and_publish(
                    &window,
                    &slot,
                    SettingsIntent::ImportNodeConfig {
                        toml: toml.to_string(),
                    },
                );
            });
    }
    wire_unit(
        window,
        &slot,
        |bridge, cb| bridge.on_request_local_only(cb),
        |_| SettingsIntent::SetLocalOnly { confirmed: false },
    );
    wire_unit(
        window,
        &slot,
        |bridge, cb| bridge.on_confirm_local_only(cb),
        |_| SettingsIntent::SetLocalOnly { confirmed: true },
    );
    wire_unit(
        window,
        &slot,
        |bridge, cb| bridge.on_refresh_devices(cb),
        |_| SettingsIntent::ListDevices,
    );
    {
        let slot = slot.clone();
        let weak = window.as_weak();
        window
            .global::<SettingsUiBridge>()
            .on_revoke_device(move |device_pub| {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                apply_and_publish(
                    &window,
                    &slot,
                    SettingsIntent::RevokeDevice {
                        device_pub: device_pub.to_string(),
                    },
                );
            });
    }
    {
        let slot = slot.clone();
        let weak = window.as_weak();
        window
            .global::<SettingsUiBridge>()
            .on_rename_device(move |device_pub, name| {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                apply_and_publish(
                    &window,
                    &slot,
                    SettingsIntent::RenameDevice {
                        device_pub: device_pub.to_string(),
                        name: name.to_string(),
                    },
                );
            });
    }
    {
        let slot = slot.clone();
        let weak = window.as_weak();
        window.global::<SettingsUiBridge>().on_hide_phrase(move || {
            let Some(window) = weak.upgrade() else {
                return;
            };
            let mut slot = slot.borrow_mut();
            slot.state.phrase_revealed = None;
            slot.state.phrase_copied = false;
            let bridge = window.global::<SettingsUiBridge>();
            bridge.set_phrase_key_revealed(false);
            publish(&window, &slot.state);
        });
    }
    {
        let slot = slot.clone();
        let weak = window.as_weak();
        window.global::<SettingsUiBridge>().on_set_pin(move |pin| {
            let Some(window) = weak.upgrade() else {
                return;
            };
            apply_and_publish(
                &window,
                &slot,
                SettingsIntent::SetPin {
                    pin: pin.to_string(),
                },
            );
        });
    }
    {
        let slot = slot.clone();
        let weak = window.as_weak();
        window
            .global::<SettingsUiBridge>()
            .on_set_password(move |password| {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                apply_and_publish(
                    &window,
                    &slot,
                    SettingsIntent::SetPassword {
                        password: password.to_string(),
                    },
                );
            });
    }
    wire_lock_screen(window, &slot);
    wire_sign_out(window, &slot);
    wire_preferences(window, &slot.borrow().vault);
    {
        let weak = window.as_weak();
        window
            .global::<SettingsUiBridge>()
            .on_load_catalog(move |types| {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                let source: &[(&str, &str)] = if types {
                    &crate::catalog_synonyms::TYPE_CATALOG
                } else {
                    &crate::catalog_synonyms::PROPERTY_CATALOG
                };
                let rows: Vec<UiCatalogRow> = source
                    .iter()
                    .map(|(code, label)| UiCatalogRow {
                        code: (*code).into(),
                        label: (*label).into(),
                    })
                    .collect();
                window
                    .global::<SettingsUiBridge>()
                    .set_catalog_rows(ModelRc::new(VecModel::from(rows)));
            });
    }
    wire_switch_vault(window, &slot);
    wire_unit(
        window,
        &slot,
        |bridge, cb| bridge.on_lock_now(cb),
        |_| SettingsIntent::Lock,
    );
    wire_unit(
        window,
        &slot,
        |bridge, cb| bridge.on_clear_pin(cb),
        |_| SettingsIntent::ClearPin,
    );
    {
        let slot = slot.clone();
        let weak = window.as_weak();
        window
            .global::<SettingsUiBridge>()
            .on_set_auto_lock(move |secs| {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                apply_and_publish(
                    &window,
                    &slot,
                    SettingsIntent::SetAutoLockSecs {
                        secs: secs.max(0) as u64,
                    },
                );
            });
    }
    {
        let weak = window.as_weak();
        window
            .global::<SettingsUiBridge>()
            .on_open_local_api(move || {
                if let Some(window) = weak.upgrade() {
                    window
                        .global::<SettingsUiBridge>()
                        .set_local_api_link(SharedString::from(
                            "Local API keys open in sprint 56 settings",
                        ));
                }
            });
    }

    // SHL.SET.250.304 — user activity resets the auto-lock idle clock.
    {
        let slot = slot.clone();
        window
            .global::<SettingsUiBridge>()
            .on_note_activity(move || {
                note_idle_intent(&slot, &SettingsIntent::NoteActivity);
            });
    }

    // Idle ticker for auto-lock. Idle ticks never touch the vault lock and only
    // republish when the lock state actually changes.
    let slot_tick = slot.clone();
    let weak = window.as_weak();
    let timer = slint::Timer::default();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(IDLE_TICK_MS),
        move || {
            let Some(window) = weak.upgrade() else {
                return;
            };
            if note_idle_intent(
                &slot_tick,
                &SettingsIntent::TickIdle {
                    elapsed_ms: IDLE_TICK_MS,
                },
            ) {
                publish(&window, &slot_tick.borrow().state);
            }
        },
    );
    std::mem::forget(timer);
}

const IDLE_TICK_MS: u64 = 1000;

const WRONG_VAULT_KEY: &str = "That key isn't right. Check it and try again.";

/// Puts the lock screen back to its first step and forgets what was typed there.
fn reset_lock_screen(window: &CentralShell) {
    let bridge = window.global::<SettingsUiBridge>();
    bridge.set_lock_step(SharedString::from(""));
    bridge.set_pin_draft(SharedString::from(""));
    bridge.set_lock_error(SharedString::from(""));
    bridge.set_lock_words(SharedString::from(""));
    bridge.set_lock_key_revealed(false);
    bridge.set_lock_key_error(SharedString::from(""));
    bridge.set_lock_blur_image(Default::default());
    bridge.set_lock_new_error(SharedString::from(""));
}

/// SHL.SET.060.001/002 — unlocking, and the way back in with the vault key.
fn wire_lock_screen(window: &CentralShell, slot: &Rc<RefCell<SettingsSlot>>) {
    let bridge = window.global::<SettingsUiBridge>();
    {
        let slot = slot.clone();
        let weak = window.as_weak();
        bridge.on_unlock(move |secret| {
            let Some(window) = weak.upgrade() else {
                return;
            };
            apply_and_publish(
                &window,
                &slot,
                SettingsIntent::Unlock {
                    pin: secret.to_string(),
                },
            );
            let (locked, why, password) = {
                let slot = slot.borrow();
                (
                    slot.state.pin_locked,
                    slot.state.last_error.clone(),
                    slot.state.lock_kind == "password",
                )
            };
            if !locked {
                reset_lock_screen(&window);
                return;
            }
            let shown = match (why.starts_with("incorrect "), password) {
                (true, true) => "That password isn't right. Try again.".to_string(),
                (true, false) => "That PIN isn't right. Try again.".to_string(),
                (false, _) => why,
            };
            let bridge = window.global::<SettingsUiBridge>();
            // The next try starts from an empty field; the error stays until it is typed in.
            bridge.set_pin_draft(SharedString::from(""));
            bridge.set_lock_error(shown.into());
        });
    }
    {
        let weak = window.as_weak();
        bridge.on_forgot_lock(move || {
            let Some(window) = weak.upgrade() else {
                return;
            };
            reset_lock_screen(&window);
            window
                .global::<SettingsUiBridge>()
                .set_lock_step("key".into());
        });
    }
    {
        let weak = window.as_weak();
        bridge.on_leave_lock_reset(move || {
            if let Some(window) = weak.upgrade() {
                reset_lock_screen(&window);
            }
        });
    }
    {
        let weak = window.as_weak();
        bridge.on_lock_key_edited(move |words| {
            let Some(window) = weak.upgrade() else {
                return;
            };
            let bridge = window.global::<SettingsUiBridge>();
            bridge.set_lock_key_error(SharedString::from(""));
            bridge.set_lock_blur_image(vault_key_blur::blur_image_for_phrase(&words));
        });
    }
    {
        let slot = slot.clone();
        let weak = window.as_weak();
        bridge.on_submit_lock_key(move || {
            let Some(window) = weak.upgrade() else {
                return;
            };
            let bridge = window.global::<SettingsUiBridge>();
            let words = bridge.get_lock_words();
            let vault = slot.borrow().vault.clone();
            let checked = is_vault_key(&vault.lock().expect("vault"), &words);
            match checked {
                // The old lock stays until a new one is set or declined.
                Ok(true) => {
                    reset_lock_screen(&window);
                    bridge.set_lock_step("new".into());
                }
                Ok(false) => bridge.set_lock_key_error(WRONG_VAULT_KEY.into()),
                Err(err) => bridge.set_lock_key_error(err.to_string().into()),
            }
        });
    }
    {
        let weak = window.as_weak();
        bridge.on_set_new_lock(move |password, secret, again| {
            let Some(window) = weak.upgrade() else {
                return;
            };
            let bridge = window.global::<SettingsUiBridge>();
            if bridge.get_lock_step() != "new" {
                return;
            }
            // Holds no borrow of the settings: turning the lock on goes through them.
            match turn_on_lock(&window, password, &secret, &again) {
                Ok(()) => reset_lock_screen(&window),
                Err(why) => bridge.set_lock_new_error(why.into()),
            }
        });
    }
    {
        let slot = slot.clone();
        let weak = window.as_weak();
        bridge.on_skip_new_lock(move || {
            let Some(window) = weak.upgrade() else {
                return;
            };
            let bridge = window.global::<SettingsUiBridge>();
            if bridge.get_lock_step() != "new" {
                return;
            }
            apply_and_publish(&window, &slot, SettingsIntent::ClearPin);
            if bridge.get_pin_locked() {
                bridge.set_lock_new_error(bridge.get_last_error());
            } else {
                reset_lock_screen(&window);
            }
        });
    }
    {
        let slot = slot.clone();
        let weak = window.as_weak();
        bridge.on_entered_vault_key(move || {
            let Some(window) = weak.upgrade() else {
                return;
            };
            {
                let mut slot = slot.borrow_mut();
                slot.state.pin_locked = false;
                slot.state.idle_ms = 0;
                publish(&window, &slot.state);
            }
            reset_lock_screen(&window);
        });
    }
}

/// Applies an idle-clock intent (tick or activity) without locking the vault.
/// Returns true when the PIN lock state changed and the UI needs republishing.
fn note_idle_intent(slot: &Rc<RefCell<SettingsSlot>>, intent: &SettingsIntent) -> bool {
    let Ok(mut slot) = slot.try_borrow_mut() else {
        // A settings callback is mid-flight on this thread; skip this tick.
        return false;
    };
    let was_locked = slot.state.pin_locked;
    let _ = apply_settings_intent(None, &mut slot.state, intent);
    slot.state.pin_locked != was_locked
}

/// SHL.SET.250.304 — tell the auto-lock clock the user did something. Safe to call
/// from any UI callback; does nothing before settings are wired.
pub fn note_user_activity(window: &CentralShell) {
    window.global::<SettingsUiBridge>().invoke_note_activity();
}

fn wire_unit<F, G>(window: &CentralShell, slot: &Rc<RefCell<SettingsSlot>>, bind: F, intent: G)
where
    F: FnOnce(&SettingsUiBridge<'_>, Box<dyn Fn() + 'static>),
    G: Fn(&SettingsSlot) -> SettingsIntent + 'static,
{
    let slot = slot.clone();
    let weak = window.as_weak();
    bind(
        &window.global::<SettingsUiBridge>(),
        Box::new(move || {
            let Some(window) = weak.upgrade() else {
                return;
            };
            let intent = {
                let slot_ref = slot.borrow();
                intent(&slot_ref)
            };
            apply_and_publish(&window, &slot, intent);
        }),
    );
}

fn apply_and_publish(
    window: &CentralShell,
    slot: &Rc<RefCell<SettingsSlot>>,
    intent: SettingsIntent,
) {
    let mut slot = slot.borrow_mut();
    if !matches!(intent, SettingsIntent::TickIdle { .. }) {
        slot.state.idle_ms = 0;
    }
    let vault_arc = slot.vault.clone();
    let result = {
        let vault = vault_arc.lock().expect("vault");
        apply_settings_intent(Some(&vault), &mut slot.state, &intent)
    };
    if let Err(err) = result {
        slot.state.last_error = err.to_string();
        publish(window, &slot.state);
        return;
    }
    // A step that worked clears the last error, so dialogs can tell success from failure.
    slot.state.last_error.clear();
    if matches!(
        intent,
        SettingsIntent::ListDevices
            | SettingsIntent::RevokeDevice { .. }
            | SettingsIntent::RenameDevice { .. }
            | SettingsIntent::RevealPhrase
            | SettingsIntent::SetNetworkMode { .. }
            | SettingsIntent::ImportNodeConfig { .. }
            | SettingsIntent::SetLocalOnly { .. }
            | SettingsIntent::SetAutoLockSecs { .. }
    ) {
        let pin_locked = slot.state.pin_locked;
        let pin_set = slot.state.pin_set;
        let network_mode = slot.state.network_mode;
        let local_only_confirm_pending = slot.state.local_only_confirm_pending;
        let phrase_revealed = slot.state.phrase_revealed.clone();
        let phrase_copied = slot.state.phrase_copied;
        {
            let vault = vault_arc.lock().expect("vault");
            let _ = refresh_from_vault(&vault, &mut slot.state);
        }
        // Preserve session UI state that refresh would stomp.
        slot.state.pin_locked = pin_locked;
        slot.state.pin_set = pin_set;
        slot.state.network_mode = network_mode;
        slot.state.local_only_confirm_pending = local_only_confirm_pending;
        slot.state.phrase_revealed = phrase_revealed;
        slot.state.phrase_copied = phrase_copied;
    }
    publish(window, &slot.state);
}

fn publish(window: &CentralShell, state: &SettingsState) {
    let bridge = window.global::<SettingsUiBridge>();
    bridge.set_account_pub_truncated(SharedString::from(state.account_pub_truncated.clone()));
    let phrase_text = state.phrase_revealed.clone().unwrap_or_default();
    bridge.set_phrase_revealed(SharedString::from(phrase_text.as_str()));
    bridge.set_phrase_blur_image(vault_key_blur::blur_image_for_phrase(&phrase_text));
    bridge.set_phrase_copied(state.phrase_copied);
    bridge.set_install_warning(SharedString::from(state.install_warning.clone()));
    bridge.set_network_mode(SharedString::from(state.network_mode.as_str()));
    bridge.set_local_only_confirm_pending(state.local_only_confirm_pending);
    bridge.set_node_config_toml(SharedString::from(state.node_config_toml.clone()));
    bridge.set_pin_set(state.pin_set);
    bridge.set_pin_locked(state.pin_locked);
    bridge.set_lock_kind(SharedString::from(state.lock_kind.clone()));
    bridge.set_auto_lock_secs(state.auto_lock_secs as i32);
    bridge.set_last_error(SharedString::from(state.last_error.clone()));
    bridge.set_probe_vault(SharedString::from(format!(
        "pub:{}|phrase:{}",
        state.account_pub_truncated,
        state.phrase_revealed.is_some()
    )));
    bridge.set_probe_devices(SharedString::from(format!(
        "count:{}|{}",
        state.devices.len(),
        state
            .devices
            .iter()
            .map(|d| format!(
                "{}:{}{}",
                d.name,
                &d.device_pub[..d.device_pub.len().min(8)],
                if d.revoked { ":revoked" } else { "" }
            ))
            .collect::<Vec<_>>()
            .join(",")
    )));
    bridge.set_probe_network(SharedString::from(format!(
        "mode:{}|confirm:{}|node:{}",
        state.network_mode.as_str(),
        u8::from(state.local_only_confirm_pending),
        !state.node_config_toml.is_empty()
    )));
    bridge.set_probe_pin(SharedString::from(format!(
        "set:{}|locked:{}|auto:{}",
        u8::from(state.pin_set),
        u8::from(state.pin_locked),
        state.auto_lock_secs
    )));

    let rows: Vec<UiDeviceRow> = state
        .devices
        .iter()
        .map(|d| UiDeviceRow {
            device_pub: SharedString::from(d.device_pub.clone()),
            name: SharedString::from(d.name.clone()),
            revoked: d.revoked,
            is_this_device: d.is_this_device,
        })
        .collect();
    bridge.set_devices(ModelRc::new(VecModel::from(rows)));
}

/// SHL.SET.410.003 — signs out: the vault is marked, then Central starts again and opens on
/// "Enter your key". The saved key stays unless "Forget key on this device" was ticked.
fn wire_sign_out(window: &CentralShell, slot: &Rc<RefCell<SettingsSlot>>) {
    let slot = slot.clone();
    let weak = window.as_weak();
    window
        .global::<SettingsUiBridge>()
        .on_sign_out(move |forget_key| {
            let Some(window) = weak.upgrade() else {
                return;
            };
            let bridge = window.global::<SettingsUiBridge>();
            let result = {
                let slot = slot.borrow();
                let vault = slot.vault.lock().expect("vault");
                ui_bridge::sign_out_in_place(&vault, forget_key)
            };
            match result {
                Ok(None) => {}
                Ok(Some(_)) => {
                    // Signed out all the same; say that the saved key may still be here.
                    bridge.set_sign_out_error(
                        "Signed out, but Central could not remove the saved key from this device."
                            .into(),
                    );
                    return;
                }
                Err(err) => {
                    bridge.set_sign_out_error(err.to_string().into());
                    return;
                }
            }
            bridge.set_sign_out_open(false);
            bridge.set_sign_out_forget_key(false);
            // The vault asks for its key from the next start, so start again.
            if let Ok(exe) = std::env::current_exe() {
                let _ = std::process::Command::new(exe)
                    .args(std::env::args_os().skip(1))
                    .spawn();
            }
            let _ = slint::quit_event_loop();
        });
}

/// SHL.STM.410.006 — Switch vault: with a PIN or password set, it must be entered first; then
/// the vault is signed out (key kept) and Central starts again on vault entry.
fn wire_switch_vault(window: &CentralShell, slot: &Rc<RefCell<SettingsSlot>>) {
    let slot = slot.clone();
    let weak = window.as_weak();
    window
        .global::<SettingsUiBridge>()
        .on_switch_vault(move |secret| {
            let Some(window) = weak.upgrade() else {
                return;
            };
            let bridge = window.global::<SettingsUiBridge>();
            let checked = {
                let mut slot = slot.borrow_mut();
                if slot.state.pin_set {
                    // Unlock only compares the secret with the saved verifier.
                    apply_settings_intent(
                        None,
                        &mut slot.state,
                        &SettingsIntent::Unlock {
                            pin: secret.to_string(),
                        },
                    )
                    .map(|_| ())
                    .map_err(|e| e.to_string())
                } else {
                    Ok(())
                }
            };
            match checked {
                Ok(()) => {
                    bridge.set_switch_vault_error(SharedString::from(""));
                    bridge.set_switch_vault_open(false);
                    bridge.set_sign_out_error(SharedString::from(""));
                    bridge.invoke_sign_out(false);
                }
                Err(why) => {
                    let shown = if why.starts_with("incorrect ") {
                        if bridge.get_lock_kind() == "password" {
                            "That password isn't right. Try again.".to_string()
                        } else {
                            "That PIN isn't right. Try again.".to_string()
                        }
                    } else {
                        why
                    };
                    bridge.set_switch_vault_error(shown.into());
                }
            }
        });
}

/// Spell check, Date format and Notifications: loaded at start, saved on each change.
/// The date format applies at once to every date Central shows.
fn wire_preferences(window: &CentralShell, vault: &Arc<Mutex<VaultManager>>) {
    let bridge = window.global::<SettingsUiBridge>();
    match vault.lock().expect("vault").ui_preferences() {
        Ok(prefs) => {
            db_core::ui_preferences::set_date_format(prefs.date_format);
            bridge.set_spell_check(prefs.spell_check);
            bridge.set_date_format(i32::from(prefs.date_format));
            bridge.set_notify_mentions(prefs.notify_mentions);
            bridge.set_notify_replies(prefs.notify_replies);
            bridge.set_notify_invites(prefs.notify_invites);
            bridge.set_mute_space(prefs.mute_space);
        }
        Err(err) => tracing::warn!("settings choices not loaded: {err}"),
    }
    let vault = vault.clone();
    let weak = window.as_weak();
    bridge.on_preferences_changed(move || {
        let Some(window) = weak.upgrade() else {
            return;
        };
        let bridge = window.global::<SettingsUiBridge>();
        let prefs = db_core::ui_preferences::UiPreferences {
            spell_check: bridge.get_spell_check(),
            date_format: u8::try_from(bridge.get_date_format()).unwrap_or(0),
            notify_mentions: bridge.get_notify_mentions(),
            notify_replies: bridge.get_notify_replies(),
            notify_invites: bridge.get_notify_invites(),
            mute_space: bridge.get_mute_space(),
        };
        db_core::ui_preferences::set_date_format(prefs.date_format);
        if let Err(err) = vault.lock().expect("vault").set_ui_preferences(&prefs) {
            tracing::warn!("settings choices not saved: {err}");
        }
    });
}
