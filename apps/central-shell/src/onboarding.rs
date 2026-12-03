//! Sprint 50 — first-launch create / restore wiring.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use db_core::VaultManager;
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};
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
        let notice = state.generated_phrase_notice.clone().unwrap_or_default();
        bridge.set_phrase_words(phrase_words(&notice));
        bridge.set_key_copied(false);
        bridge.set_notice_phrase(SharedString::from(notice));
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
                    bridge.set_phrase_words(phrase_words(&phrase));
                    bridge.set_pending_phrase(SharedString::from(phrase));
                    bridge.set_phrase_ack(false);
                    bridge.set_key_copied(false);
                    bridge.set_key_shown(false);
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
                    clear_shown_key(&bridge);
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
                bridge.set_restore_cells(restore_cells(&[]));
                bridge.set_restore_words(SharedString::from(""));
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
                    bridge.set_restore_words(SharedString::from(""));
                    bridge.set_restore_cells(restore_cells(&[]));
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
        let weak = window.as_weak();
        bridge.on_restore_cell_edited(move |index, text| {
            let Some(window) = weak.upgrade() else {
                return;
            };
            let bridge = window.global::<OnboardingUiBridge>();
            let cells = bridge.get_restore_cells();
            let mut words: Vec<String> = (0..cells.row_count())
                .map(|row| cells.row_data(row).unwrap_or_default().to_string())
                .collect();
            let typed: Vec<&str> = text.split_whitespace().collect();
            let start = usize::try_from(index).unwrap_or(0);
            if typed.len() > 1 {
                // A pasted key: fill the boxes from here and redraw them.
                for (offset, word) in typed.iter().enumerate() {
                    if let Some(slot) = words.get_mut(start + offset) {
                        *slot = (*word).to_string();
                    }
                }
                bridge.set_restore_cells(restore_cells(&words));
            } else if let Some(slot) = words.get_mut(start) {
                *slot = text.trim().to_string();
                cells.set_row_data(start, SharedString::from(slot.as_str()));
            }
            let joined = words
                .iter()
                .filter(|w| !w.is_empty())
                .cloned()
                .collect::<Vec<_>>()
                .join(" ");
            bridge.set_restore_words(SharedString::from(joined));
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
            clear_shown_key(&bridge);
        });
    }

    let _keep_alive = slot;
    std::mem::forget(_keep_alive);
}

/// Splits a vault key into its words for the numbered grid (SHL.SET.020.001.DSK).
pub fn phrase_words(phrase: &str) -> ModelRc<SharedString> {
    let words: Vec<SharedString> = phrase.split_whitespace().map(SharedString::from).collect();
    ModelRc::new(VecModel::from(words))
}

/// Words in a vault key: 12 (Powerline, 2026-12-03), the same length `vault_keys::Phrase` checks.
pub const VAULT_KEY_WORDS: usize = 12;

/// Boxes for the open-with-key grid (SHL.SET.050.001.DSK), filled from `words`.
pub fn restore_cells(words: &[String]) -> ModelRc<SharedString> {
    let cells: Vec<SharedString> = (0..VAULT_KEY_WORDS.max(words.len()))
        .map(|i| SharedString::from(words.get(i).map(String::as_str).unwrap_or("")))
        .collect();
    ModelRc::new(VecModel::from(cells))
}

/// The key is shown once: drop it from the UI as soon as the vault is open.
fn clear_shown_key(bridge: &OnboardingUiBridge<'_>) {
    bridge.set_pending_phrase(SharedString::from(""));
    bridge.set_phrase_words(ModelRc::new(VecModel::<SharedString>::default()));
    bridge.set_phrase_ack(false);
    bridge.set_key_copied(false);
    bridge.set_key_shown(false);
}

fn truncate(hex_key: &str) -> String {
    if hex_key.len() <= 16 {
        return hex_key.to_string();
    }
    format!("{}…{}", &hex_key[..8], &hex_key[hex_key.len() - 8..])
}
