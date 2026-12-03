//! Sprint 50 — first-launch create / restore wiring.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use db_core::VaultManager;
use slint::{ComponentHandle, SharedString};
use ui_bridge::{apply_settings_intent, vault_exists, SettingsIntent, SettingsState};

use crate::{CentralShell, OnboardingUiBridge};

struct OnboardingSlot {
    state: SettingsState,
    vault: Arc<Mutex<Option<VaultManager>>>,
}

/// True when the data directory has no vault yet.
pub fn needs_onboarding(data_dir: &std::path::Path) -> bool {
    !vault_exists(data_dir)
}

pub fn wire_onboarding(
    window: &CentralShell,
    data_dir: PathBuf,
    vault_slot: Arc<Mutex<Option<VaultManager>>>,
) {
    let mut state = SettingsState::new(data_dir);
    if let Ok(guard) = vault_slot.lock() {
        if let Some(vault) = guard.as_ref() {
            state.vault_ready = true;
            state.account_pub_truncated = truncate(vault.public_key_hex());
            if let Ok(words) = vault.recovery_phrase_words() {
                if vault
                    .crypto()
                    .and_then(|c| c.generated_phrase_notice.clone())
                    .is_some()
                {
                    state.generated_phrase_notice = Some(words);
                    state.phrase_ack_required = true;
                }
            }
        }
    }

    let onboarding_open = !state.vault_ready || state.generated_phrase_notice.is_some();
    let bridge = window.global::<OnboardingUiBridge>();
    bridge.set_onboarding_open(onboarding_open);
    if state.generated_phrase_notice.is_some() {
        bridge.set_step(SharedString::from("notice"));
        bridge.set_notice_phrase(SharedString::from(
            state.generated_phrase_notice.clone().unwrap_or_default(),
        ));
    } else if !state.vault_ready {
        bridge.set_step(SharedString::from("welcome"));
    } else {
        bridge.set_step(SharedString::from("welcome"));
        bridge.set_onboarding_open(false);
    }

    let slot = Rc::new(RefCell::new(OnboardingSlot {
        state,
        vault: vault_slot,
    }));

    {
        let slot = slot.clone();
        let weak = window.as_weak();
        bridge.on_create_vault(move || {
            let Some(window) = weak.upgrade() else {
                return;
            };
            let mut slot = slot.borrow_mut();
            match apply_settings_intent(
                None,
                &mut slot.state,
                &SettingsIntent::CreateVault { phrase_ack: false },
            ) {
                Ok(_) => {
                    let phrase = slot.state.pending_phrase.clone().unwrap_or_default();
                    let bridge = window.global::<OnboardingUiBridge>();
                    bridge.set_pending_phrase(SharedString::from(phrase));
                    bridge.set_phrase_ack(false);
                    bridge.set_step(SharedString::from("phrase"));
                    bridge.set_last_error(SharedString::from(""));
                }
                Err(err) => {
                    window
                        .global::<OnboardingUiBridge>()
                        .set_last_error(SharedString::from(err.to_string()));
                }
            }
        });
    }

    {
        let slot = slot.clone();
        let weak = window.as_weak();
        bridge.on_confirm_phrase(move || {
            let Some(window) = weak.upgrade() else {
                return;
            };
            let mut slot = slot.borrow_mut();
            match apply_settings_intent(
                None,
                &mut slot.state,
                &SettingsIntent::CreateVault { phrase_ack: true },
            ) {
                Ok(Some(vault)) => {
                    let pub_key = vault.public_key_hex().to_string();
                    let live = Arc::new(Mutex::new(vault));
                    if let Ok(mut guard) = slot.vault.lock() {
                        // Keep a mirrored handle for callers that still use Option.
                        *guard = None;
                    }
                    // SHL.ONB.010.201 — wire the whole window to the new vault, not
                    // just Settings, so nothing needs a restart after first launch.
                    crate::wire_live_vault(&window, live);
                    let bridge = window.global::<OnboardingUiBridge>();
                    bridge.set_account_pub(SharedString::from(truncate(&pub_key)));
                    bridge.set_onboarding_open(false);
                    bridge.set_last_error(SharedString::from(""));
                }
                Ok(None) => {
                    window
                        .global::<OnboardingUiBridge>()
                        .set_last_error(SharedString::from("acknowledge the phrase first"));
                }
                Err(err) => {
                    window
                        .global::<OnboardingUiBridge>()
                        .set_last_error(SharedString::from(err.to_string()));
                }
            }
        });
    }

    {
        let weak = window.as_weak();
        bridge.on_show_restore(move || {
            if let Some(window) = weak.upgrade() {
                let bridge = window.global::<OnboardingUiBridge>();
                bridge.set_step(SharedString::from("restore"));
                bridge.set_last_error(SharedString::from(""));
            }
        });
    }

    {
        let slot = slot.clone();
        let weak = window.as_weak();
        bridge.on_restore_vault(move || {
            let Some(window) = weak.upgrade() else {
                return;
            };
            let words = window
                .global::<OnboardingUiBridge>()
                .get_restore_words()
                .to_string();
            let mut slot = slot.borrow_mut();
            match apply_settings_intent(
                None,
                &mut slot.state,
                &SettingsIntent::RestoreVault { words },
            ) {
                Ok(Some(vault)) => {
                    let pub_key = vault.public_key_hex().to_string();
                    let live = Arc::new(Mutex::new(vault));
                    if let Ok(mut guard) = slot.vault.lock() {
                        *guard = None;
                    }
                    // SHL.ONB.010.202 — same full wiring after restoring from words.
                    crate::wire_live_vault(&window, live);
                    let bridge = window.global::<OnboardingUiBridge>();
                    bridge.set_account_pub(SharedString::from(truncate(&pub_key)));
                    bridge.set_onboarding_open(false);
                    bridge.set_last_error(SharedString::from(""));
                }
                Ok(None) => {}
                Err(err) => {
                    window
                        .global::<OnboardingUiBridge>()
                        .set_last_error(SharedString::from(err.to_string()));
                }
            }
        });
    }

    {
        let slot = slot.clone();
        let weak = window.as_weak();
        bridge.on_acknowledge_notice(move || {
            let Some(window) = weak.upgrade() else {
                return;
            };
            let mut slot = slot.borrow_mut();
            let _ = apply_settings_intent(
                None,
                &mut slot.state,
                &SettingsIntent::AcknowledgeGeneratedPhrase,
            );
            let bridge = window.global::<OnboardingUiBridge>();
            bridge.set_onboarding_open(false);
            bridge.set_notice_phrase(SharedString::from(""));
        });
    }

    let _keep_alive = slot;
    std::mem::forget(_keep_alive);
}

fn truncate(hex_key: &str) -> String {
    if hex_key.len() <= 16 {
        return hex_key.to_string();
    }
    format!("{}…{}", &hex_key[..8], &hex_key[hex_key.len() - 8..])
}
