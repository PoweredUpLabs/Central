//! Sprint 50 — first-launch create / restore wiring.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use db_core::profile::check_name;
use db_core::VaultManager;
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use ui_bridge::vault_entry::{ChannelKind, Step, Template, VaultEntry};
use ui_bridge::{
    apply_settings_intent, create_vault_from_answers, vault_exists, NetworkMode, SettingsIntent,
    SettingsState,
};

use crate::vault_key_blur;
use crate::{CentralShell, OnboardingUiBridge, PreferencesUiBridge};

struct OnboardingSlot {
    state: SettingsState,
    vault: Arc<Mutex<Option<VaultManager>>>,
    entry: VaultEntry,
    /// The folder the app opened with. A restore goes here, whatever folder was picked.
    home_dir: PathBuf,
    /// The folder saved in Preferences.
    preferred_dir: Option<PathBuf>,
    /// A server file picked in Preferences, kept until Save.
    server_file: Arc<Mutex<Option<String>>>,
}

/// Server files are a few lines of settings; anything bigger is the wrong file.
const SERVER_FILE_LIMIT: u64 = 64 * 1024;

/// Opens the system's folder picker and puts the choice in the location field.
/// Without a picker nothing happens, and the path can still be typed.
fn pick_folder(window: slint::Weak<CentralShell>) {
    let Ok(runtime) = tokio::runtime::Handle::try_current() else {
        return;
    };
    runtime.spawn(async move {
        let picked = rfd::AsyncFileDialog::new()
            .set_title("Vault location")
            .pick_folder()
            .await;
        if let Some(folder) = picked {
            let path = folder.path().display().to_string();
            let _ = window.upgrade_in_event_loop(move |window| {
                let bridge = window.global::<OnboardingUiBridge>();
                bridge.set_folder_path(path.into());
                bridge.set_location_error(SharedString::from(""));
            });
        }
    });
}

/// Reads the server file picked in Preferences.
fn read_server_file(path: &std::path::Path) -> Result<String, String> {
    let size = std::fs::metadata(path).map_err(|e| e.to_string())?.len();
    if size > SERVER_FILE_LIMIT {
        return Err("That is not a server file.".into());
    }
    std::fs::read_to_string(path).map_err(|_| "That is not a server file.".into())
}

/// Asks for the server file. Without a picker nothing happens.
fn pick_server_file(window: slint::Weak<CentralShell>, slot: Arc<Mutex<Option<String>>>) {
    let Ok(runtime) = tokio::runtime::Handle::try_current() else {
        return;
    };
    runtime.spawn(async move {
        let picked = rfd::AsyncFileDialog::new()
            .set_title("Server file")
            .pick_file()
            .await;
        let Some(file) = picked else {
            return;
        };
        let read = read_server_file(file.path());
        let _ = window.upgrade_in_event_loop(move |window| {
            let bridge = window.global::<PreferencesUiBridge>();
            match read {
                Ok(text) => {
                    if let Ok(mut slot) = slot.lock() {
                        *slot = Some(text);
                        bridge.set_server_file_imported(true);
                        bridge.set_error(SharedString::from(""));
                    }
                }
                Err(err) => bridge.set_error(err.into()),
            }
        });
    });
}

/// Asks for the vault folder in Preferences.
fn pick_preferred_folder(window: slint::Weak<CentralShell>) {
    let Ok(runtime) = tokio::runtime::Handle::try_current() else {
        return;
    };
    runtime.spawn(async move {
        let picked = rfd::AsyncFileDialog::new()
            .set_title("Vault location")
            .pick_folder()
            .await;
        if let Some(folder) = picked {
            let path = folder.path().display().to_string();
            let _ = window.upgrade_in_event_loop(move |window| {
                let bridge = window.global::<PreferencesUiBridge>();
                bridge.set_location(path.into());
                bridge.set_error(SharedString::from(""));
            });
        }
    });
}

/// Saves what Preferences shows, for the vault about to be made.
fn save_preferences(window: &CentralShell, slot: &mut OnboardingSlot) -> Result<(), String> {
    let bridge = window.global::<PreferencesUiBridge>();
    let apply = |state: &mut SettingsState, intent: SettingsIntent| {
        apply_settings_intent(None, state, &intent).map_err(|e| e.to_string())
    };

    let server_file = slot.server_file.lock().ok().and_then(|f| f.clone());
    match bridge.get_network_row() {
        1 => {
            // Saving the window is the confirmation: the row says there is no backup.
            let mode = NetworkMode::LocalOnly;
            apply(&mut slot.state, SettingsIntent::SetNetworkMode { mode })?;
            apply(
                &mut slot.state,
                SettingsIntent::SetLocalOnly { confirmed: true },
            )?;
        }
        2 => match server_file {
            Some(toml) => {
                apply(&mut slot.state, SettingsIntent::ImportNodeConfig { toml })?;
            }
            None => return Err("Import your server file.".into()),
        },
        _ => {
            let mode = NetworkMode::DefaultRelay;
            apply(&mut slot.state, SettingsIntent::SetNetworkMode { mode })?;
        }
    }

    let location = bridge.get_location().to_string();
    slot.preferred_dir = (!location.is_empty()).then(|| PathBuf::from(&location));
    let onboarding = window.global::<OnboardingUiBridge>();
    if location.is_empty() {
        if slot.entry.answers.location.take().is_some() {
            slot.state.data_dir = slot.home_dir.clone();
            onboarding.set_folder_path(SharedString::from(""));
        }
    } else {
        let path = PathBuf::from(&location);
        apply(
            &mut slot.state,
            SettingsIntent::ChooseVaultFolder { path: path.clone() },
        )?;
        slot.entry.answers.location = Some(path);
        onboarding.set_folder_path(location.into());
    }
    Ok(())
}

/// The words the key screen shows when a key is not accepted.
fn restore_error(words: &str, error: &str) -> String {
    let wrong_key = error.contains(&db_core::VaultError::WrongVaultKey.to_string());
    if wrong_key || vault_keys::Phrase::parse(words).is_err() {
        return "That key isn't right. Check it and try again.".into();
    }
    error.into()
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
    // `data_dir` is the default folder; a vault made elsewhere is found through it.
    let mut state = SettingsState::at_saved_location(&data_dir)
        .unwrap_or_else(|_| SettingsState::new(&data_dir));
    let home_dir = state.data_dir.clone();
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
        set_notice_key(&bridge, &notice);
        bridge.set_key_copied(false);
    } else if !state.vault_ready {
        // The #937 screens stay behind this until their controls are connected (#962).
        bridge.set_step(SharedString::from("welcome"));
    } else {
        bridge.set_step(SharedString::from("welcome"));
        bridge.set_onboarding_open(false);
    }

    let slot = Rc::new(RefCell::new(OnboardingSlot {
        state,
        vault: vault_slot,
        entry: VaultEntry::new(),
        home_dir,
        preferred_dir: None,
        server_file: Arc::default(),
    }));

    {
        let slot = slot.clone();
        let weak = window.as_weak();
        let preferences = window.global::<PreferencesUiBridge>();
        preferences.on_show(move || {
            let Some(window) = weak.upgrade() else {
                return;
            };
            let slot = slot.borrow();
            let bridge = window.global::<PreferencesUiBridge>();
            bridge.set_network_row(match slot.state.network_mode {
                NetworkMode::DefaultRelay => 0,
                NetworkMode::LocalOnly => 1,
                NetworkMode::SelfHosted => 2,
            });
            bridge.set_server_file_imported(slot.server_file.lock().is_ok_and(|f| f.is_some()));
            let location = slot.entry.answers.location.as_ref();
            bridge.set_location(
                location
                    .map(|path| path.display().to_string())
                    .unwrap_or_default()
                    .into(),
            );
            bridge.set_error(SharedString::from(""));
            bridge.set_open(true);
        });
    }
    {
        let weak = window.as_weak();
        let file = slot.borrow().server_file.clone();
        window
            .global::<PreferencesUiBridge>()
            .on_import_server_file(move || pick_server_file(weak.clone(), file.clone()));
    }
    {
        let weak = window.as_weak();
        window
            .global::<PreferencesUiBridge>()
            .on_change_location(move || pick_preferred_folder(weak.clone()));
    }
    {
        let slot = slot.clone();
        let weak = window.as_weak();
        window.global::<PreferencesUiBridge>().on_save(move || {
            let Some(window) = weak.upgrade() else {
                return;
            };
            let bridge = window.global::<PreferencesUiBridge>();
            match save_preferences(&window, &mut slot.borrow_mut()) {
                Ok(()) => bridge.set_open(false),
                Err(err) => bridge.set_error(err.into()),
            }
        });
    }

    {
        let weak = window.as_weak();
        bridge.on_browse_folder(move || pick_folder(weak.clone()));
    }

    {
        let slot = slot.clone();
        let weak = window.as_weak();
        bridge.on_start_new(move || {
            let Some(window) = weak.upgrade() else {
                return;
            };
            let mut slot = slot.borrow_mut();
            // Back to the first step, so a second visit keeps the answers already given.
            while slot.entry.back() {}
            slot.entry.start_new();
            show_step(&window, &mut slot);
        });
    }

    {
        let slot = slot.clone();
        let weak = window.as_weak();
        bridge.on_step_back(move || {
            let Some(window) = weak.upgrade() else {
                return;
            };
            let mut slot = slot.borrow_mut();
            slot.entry.back();
            show_step(&window, &mut slot);
        });
    }

    {
        let slot = slot.clone();
        let weak = window.as_weak();
        bridge.on_step_next(move || {
            let Some(window) = weak.upgrade() else {
                return;
            };
            let mut slot = slot.borrow_mut();
            if slot.entry.step() == Step::CreateChannel {
                // Only "Just me" is connected. The other setups follow it.
                let bridge = window.global::<OnboardingUiBridge>();
                if bridge.get_space_row() != 0 {
                    bridge.set_step_note("Only Just me is ready so far.".into());
                    return;
                }
                slot.entry.answers.channel = Some(ChannelKind::JustMe);
            }
            if slot.entry.step() == Step::Template {
                let row = window.global::<OnboardingUiBridge>().get_template_row();
                slot.entry.answers.template = template_of(row);
            }
            if slot.entry.step() == Step::BasicSetup {
                let bridge = window.global::<OnboardingUiBridge>();
                let name = bridge.get_your_name().trim().to_string();
                if !name.is_empty() {
                    if let Err(err) = check_name(&name) {
                        bridge.set_name_error(err.to_string().into());
                        return;
                    }
                }
                slot.entry.answers.your_name = name;
                slot.entry.answers.daily_notes = bridge.get_daily_notes();
            }
            if slot.entry.step() == Step::NameVault {
                let bridge = window.global::<OnboardingUiBridge>();
                let name = bridge.get_vault_name().trim().to_string();
                if name.is_empty() {
                    bridge.set_name_error("Enter a vault name.".into());
                    return;
                }
                if let Err(err) = check_name(&name) {
                    bridge.set_name_error(err.to_string().into());
                    return;
                }
                slot.entry.answers.vault_name = name;
            }
            if slot.entry.step() == Step::ChooseLocation {
                let bridge = window.global::<OnboardingUiBridge>();
                let text = bridge.get_folder_path().trim().to_string();
                if text.is_empty() {
                    bridge.set_location_error("Choose a folder for your vault.".into());
                    return;
                }
                let path = PathBuf::from(text);
                let intent = SettingsIntent::ChooseVaultFolder { path: path.clone() };
                if let Err(err) = apply_settings_intent(None, &mut slot.state, &intent) {
                    bridge.set_location_error(err.to_string().into());
                    return;
                }
                slot.entry.answers.location = Some(path);
            }
            if slot.entry.step() == Step::SaveKey {
                // The vault is made from "Setting up", which stays up while it works.
                let bridge = window.global::<OnboardingUiBridge>();
                if bridge.get_phrase_ack() {
                    slot.entry.answers.save_key = bridge.get_save_key();
                    bridge.set_step("setup".into());
                }
                return;
            }
            if slot.entry.advance() {
                show_step(&window, &mut slot);
            }
        });
    }

    {
        let slot = slot.clone();
        let weak = window.as_weak();
        bridge.on_step_skip(move || {
            let Some(window) = weak.upgrade() else {
                return;
            };
            let mut slot = slot.borrow_mut();
            if slot.entry.step() == Step::Template {
                slot.entry.answers.template = None;
                window.global::<OnboardingUiBridge>().set_template_row(-1);
            }
            if slot.entry.advance() {
                show_step(&window, &mut slot);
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
            let bridge = window.global::<OnboardingUiBridge>();
            if !bridge.get_phrase_ack() {
                bridge.set_last_error("acknowledge the phrase first".into());
                return;
            }
            let OnboardingSlot { state, entry, .. } = &mut *slot;
            match create_vault_from_answers(state, entry) {
                Ok(Some(vault)) => {
                    let pub_key = vault.public_key_hex().to_string();
                    let live = Arc::new(Mutex::new(vault));
                    if let Ok(mut guard) = slot.vault.lock() {
                        *guard = None;
                    }
                    crate::wire_live_vault(&window, live);
                    let bridge = window.global::<OnboardingUiBridge>();
                    bridge.set_account_pub(SharedString::from(truncate(&pub_key)));
                    // "Vault is ready" stays up until "Open vault" closes the vault entry.
                    bridge.set_step("vault-ready".into());
                    bridge.set_last_error(SharedString::from(""));
                    clear_shown_key(&bridge);
                }
                // The vault was already made: a second press.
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
        bridge.on_show_restore(move || {
            if let Some(window) = weak.upgrade() {
                let bridge = window.global::<OnboardingUiBridge>();
                bridge.set_restore_words(SharedString::from(""));
                bridge.set_restore_blur_image(vault_key_blur::blur_image_for_phrase(""));
                bridge.set_restore_key_revealed(false);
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
            let words_tried = words.clone();
            let mut slot = slot.borrow_mut();
            // A folder picked in Preferences counts; one typed for a new vault does not.
            slot.state.data_dir = slot
                .preferred_dir
                .clone()
                .unwrap_or_else(|| slot.home_dir.clone());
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
                    crate::wire_live_vault(&window, live);
                    let bridge = window.global::<OnboardingUiBridge>();
                    bridge.set_account_pub(SharedString::from(truncate(&pub_key)));
                    // "Open vault" closes the vault entry.
                    bridge.set_restore_vault_name(slot.state.shown_vault_name().into());
                    bridge.set_step("open-vault".into());
                    bridge.set_last_error(SharedString::from(""));
                    bridge.set_restore_words(SharedString::from(""));
                    bridge.set_restore_blur_image(vault_key_blur::blur_image_for_phrase(""));
                }
                Ok(None) => {}
                Err(err) => {
                    let text = restore_error(&words_tried, &err.to_string());
                    let bridge = window.global::<OnboardingUiBridge>();
                    bridge.set_step("restore".into());
                    bridge.set_last_error(SharedString::from(text));
                }
            }
        });
    }

    {
        let slot = slot.clone();
        let weak = window.as_weak();
        bridge.on_verify_key(move || {
            if let Some(window) = weak.upgrade() {
                let bridge = window.global::<OnboardingUiBridge>();
                bridge.set_restore_vault_name(slot.borrow().state.shown_vault_name().into());
                bridge.set_last_error(SharedString::from(""));
                bridge.set_step("verify".into());
            }
        });
    }

    {
        let weak = window.as_weak();
        bridge.on_restore_key_edited(move |text| {
            let Some(window) = weak.upgrade() else {
                return;
            };
            let bridge = window.global::<OnboardingUiBridge>();
            let words = text.to_string();
            bridge.set_restore_words(SharedString::from(words.as_str()));
            bridge.set_last_error(SharedString::from(""));
            bridge.set_restore_blur_image(vault_key_blur::blur_image_for_phrase(&words));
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

/// The screen of a vault entry step. `None` for the steps this module does not reach yet.
fn screen_of(step: Step) -> Option<&'static str> {
    match step {
        Step::Welcome => Some("welcome"),
        Step::CreateChannel => Some("create-space"),
        Step::Template => Some("template"),
        Step::BasicSetup => Some("basic-setup"),
        Step::SetupDone => Some("setup-done"),
        Step::NameVault => Some("name-vault"),
        Step::ChooseLocation => Some("choose-location"),
        Step::VaultKey => Some("your-key"),
        Step::SaveKey => Some("save-key"),
        _ => None,
    }
}

/// The row picked on "Choose a template".
fn template_of(row: i32) -> Option<Template> {
    match row {
        0 => Some(Template::Blank),
        1 => Some(Template::Projects),
        2 => Some(Template::Wiki),
        3 => Some(Template::Journal),
        _ => None,
    }
}

/// Shows the step the entry is on. The key steps make the key first.
fn show_step(window: &CentralShell, slot: &mut OnboardingSlot) {
    let bridge = window.global::<OnboardingUiBridge>();
    bridge.set_step_note(SharedString::from(""));
    bridge.set_name_error(SharedString::from(""));
    bridge.set_location_error(SharedString::from(""));
    bridge.set_last_error(SharedString::from(""));
    let step = slot.entry.step();
    if matches!(step, Step::VaultKey | Step::SaveKey) {
        make_key(window, slot);
    }
    if let Some(screen) = screen_of(step) {
        bridge.set_step(SharedString::from(screen));
    }
}

/// Makes a vault key, not yet a vault, and puts it on the bridge. The same key stays
/// when this is called again.
fn make_key(window: &CentralShell, slot: &mut OnboardingSlot) {
    let bridge = window.global::<OnboardingUiBridge>();
    let intent = SettingsIntent::CreateVault { phrase_ack: false };
    match apply_settings_intent(None, &mut slot.state, &intent) {
        Ok(_) => {
            let phrase = slot.state.pending_phrase.clone().unwrap_or_default();
            set_phrase_key(&bridge, &phrase);
            bridge.set_phrase_ack(false);
            bridge.set_key_copied(false);
            bridge.set_last_error(SharedString::from(""));
        }
        Err(err) => bridge.set_last_error(SharedString::from(err.to_string())),
    }
}

/// Splits a vault key into words (word count copy on onboarding screens).
pub fn phrase_words(phrase: &str) -> ModelRc<SharedString> {
    let words: Vec<SharedString> = phrase.split_whitespace().map(SharedString::from).collect();
    ModelRc::new(VecModel::from(words))
}

/// Words in a vault key: 12 (Powerline, 2026-12-03), the same length `vault_keys::Phrase` checks.
pub const VAULT_KEY_WORDS: usize = 12;

fn set_phrase_key(bridge: &OnboardingUiBridge<'_>, phrase: &str) {
    bridge.set_phrase_words(phrase_words(phrase));
    bridge.set_pending_phrase(SharedString::from(phrase));
    bridge.set_phrase_blur_image(vault_key_blur::blur_image_for_phrase(phrase));
    bridge.set_phrase_key_revealed(false);
}

fn set_notice_key(bridge: &OnboardingUiBridge<'_>, phrase: &str) {
    bridge.set_phrase_words(phrase_words(phrase));
    bridge.set_notice_phrase(SharedString::from(phrase));
    bridge.set_notice_blur_image(vault_key_blur::blur_image_for_phrase(phrase));
    bridge.set_notice_key_revealed(false);
}

/// The key is shown once: drop it from the UI as soon as the vault is open.
fn clear_shown_key(bridge: &OnboardingUiBridge<'_>) {
    bridge.set_pending_phrase(SharedString::from(""));
    bridge.set_phrase_words(ModelRc::new(VecModel::<SharedString>::default()));
    bridge.set_phrase_ack(false);
    bridge.set_key_copied(false);
    bridge.set_phrase_key_revealed(false);
    bridge.set_notice_key_revealed(false);
    bridge.set_phrase_blur_image(vault_key_blur::blur_image_for_phrase(""));
    bridge.set_notice_blur_image(vault_key_blur::blur_image_for_phrase(""));
}

fn truncate(hex_key: &str) -> String {
    if hex_key.len() <= 16 {
        return hex_key.to_string();
    }
    format!("{}…{}", &hex_key[..8], &hex_key[hex_key.len() - 8..])
}
