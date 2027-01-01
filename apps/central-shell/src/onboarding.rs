//! Sprint 50 — first-launch create / restore wiring.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use db_core::profile::check_name;
use db_core::VaultManager;
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use ui_bridge::key_recovery::{
    key_recovery, KeyRecovery, KEY_RECOVERY_TEXT, KEY_RECOVERY_TITLE, KEY_RECOVERY_WARNING,
};
use ui_bridge::vault_entry::{
    ChannelKind, CommunityType, LoginSecurity, Step, TeamSize, Template, VaultEntry,
};
use ui_bridge::{
    apply_settings_intent, create_vault_from_answers, vault_exists, NetworkMode, SettingsIntent,
    SettingsState,
};

use crate::vault_key_blur;
use crate::{
    CentralShell, KeyRecoveryUiBridge, OnboardingUiBridge, PreferencesUiBridge, SettingsUiBridge,
};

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
            if !read_choices(&window, &mut slot) {
                return;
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
            let bridge = window.global::<OnboardingUiBridge>();
            match slot.entry.step() {
                Step::TeamSize => {
                    slot.entry.answers.team_size = None;
                    bridge.set_team_size_row(-1);
                }
                Step::Template => {
                    slot.entry.answers.template = None;
                    bridge.set_template_row(-1);
                }
                // Only these two show "Not now".
                _ => return,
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
            let OnboardingSlot {
                state,
                entry,
                vault: live_slot,
                ..
            } = &mut *slot;
            match create_vault_from_answers(state, entry) {
                Ok(Some(vault)) => {
                    let pub_key = vault.public_key_hex().to_string();
                    // Read before `slot` is used again below.
                    let data_dir = state.data_dir.clone();
                    let live = Arc::new(Mutex::new(vault));
                    if let Ok(mut guard) = live_slot.lock() {
                        *guard = None;
                    }
                    crate::wire_live_vault(&window, live.clone());
                    // A new vault has no app lock, whatever was last kept for its folder.
                    window.global::<SettingsUiBridge>().invoke_clear_pin();
                    let bridge = window.global::<OnboardingUiBridge>();
                    let vault_name = bridge.get_vault_name().to_string();
                    let folder_path = bridge.get_folder_path().to_string();
                    let save_key = bridge.get_save_key();
                    let meta_dir = if !folder_path.is_empty() {
                        std::path::PathBuf::from(&folder_path)
                    } else {
                        data_dir
                    };
                    let meta = serde_json::json!({
                        "vault_name": vault_name,
                        "folder_path": meta_dir.display().to_string(),
                        "save_key": save_key,
                    });
                    // Sealed: the vault's name is vault data.
                    if let Ok(vault) = live.lock() {
                        let meta = meta.to_string();
                        if let Err(err) = vault.write_state_file("vault-meta.json", meta.as_bytes())
                        {
                            tracing::warn!("could not write the vault's details: {err}");
                        }
                    }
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
        let slot = slot.clone();
        let weak = window.as_weak();
        bridge.on_add_invite(move |typed| {
            let Some(window) = weak.upgrade() else {
                return;
            };
            add_invite(&window, &mut slot.borrow_mut(), &typed);
        });
    }
    {
        let slot = slot.clone();
        let weak = window.as_weak();
        bridge.on_remove_invite(move |index| {
            let Some(window) = weak.upgrade() else {
                return;
            };
            let mut slot = slot.borrow_mut();
            let invites = &mut slot.entry.answers.invites;
            if let Ok(index) = usize::try_from(index) {
                if index < invites.len() {
                    invites.remove(index);
                }
            }
            show_invites(&window, &slot);
        });
    }

    {
        let slot = slot.clone();
        let weak = window.as_weak();
        bridge.on_turn_on_login_security(move |password, secret, again| {
            let Some(window) = weak.upgrade() else {
                return;
            };
            let mut slot = slot.borrow_mut();
            if slot.entry.step() != Step::LoginSecurity {
                return;
            }
            let bridge = window.global::<OnboardingUiBridge>();
            if let Err(why) = turn_on_lock(&window, password, &secret, &again) {
                bridge.set_login_error(why.into());
                return;
            }
            slot.entry.answers.login_security = Some(if password {
                LoginSecurity::Password
            } else {
                LoginSecurity::Pin
            });
            slot.entry.advance();
            bridge.set_login_error(SharedString::from(""));
            bridge.set_onboarding_open(false);
        });
    }
    {
        let slot = slot.clone();
        let weak = window.as_weak();
        bridge.on_skip_login_security(move || {
            let Some(window) = weak.upgrade() else {
                return;
            };
            let mut slot = slot.borrow_mut();
            if slot.entry.step() != Step::LoginSecurity {
                return;
            }
            let bridge = window.global::<OnboardingUiBridge>();
            if skip_needs_a_password(bridge.get_keychain(), bridge.get_save_key()) {
                bridge.set_login_error(
                    "This computer has no secure key store, so your saved key needs a password or PIN."
                        .into(),
                );
                return;
            }
            slot.entry.answers.login_security = Some(LoginSecurity::Declined);
            slot.entry.advance();
            bridge.set_onboarding_open(false);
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
        window.global::<KeyRecoveryUiBridge>().on_load(move || {
            let Some(window) = weak.upgrade() else {
                return;
            };
            let slot = slot.borrow();
            // The open vault behind the lock; otherwise the folder a restore would use.
            let data_dir = if slot.state.vault_ready {
                &slot.state.data_dir
            } else {
                slot.preferred_dir.as_ref().unwrap_or(&slot.home_dir)
            };
            show_key_recovery(&window, key_recovery(data_dir).ok());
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
                    // The vault key was just typed, which is more than the app lock asks.
                    window
                        .global::<SettingsUiBridge>()
                        .invoke_entered_vault_key();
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

/// Fills the recovery screen. `None` is a key store that couldn't be asked.
fn show_key_recovery(window: &CentralShell, found: Option<KeyRecovery>) {
    let (guide, note) = match found {
        Some(KeyRecovery::Steps(guide)) => (Some(guide), ""),
        Some(other) => {
            let note = other.message();
            match other {
                KeyRecovery::CouldNotCheck(guide) => (Some(guide), note),
                _ => (None, note),
            }
        }
        None => (
            None,
            "Central couldn't check this system's key store. Your vault key may still be there.",
        ),
    };
    let bridge = window.global::<KeyRecoveryUiBridge>();
    bridge.set_title(KEY_RECOVERY_TITLE.into());
    let text = |line: &str| SharedString::from(if guide.is_some() { line } else { "" });
    bridge.set_intro(text(KEY_RECOVERY_TEXT));
    bridge.set_warning(text(KEY_RECOVERY_WARNING));
    bridge.set_note(note.into());
    let guide = guide.as_ref();
    bridge.set_place(guide.map(|g| g.place.as_str()).unwrap_or_default().into());
    let steps: Vec<SharedString> = guide
        .map(|g| g.steps.iter().map(SharedString::from).collect())
        .unwrap_or_default();
    bridge.set_steps(ModelRc::new(VecModel::from(steps)));
    let script = guide.and_then(|g| g.script.as_deref());
    bridge.set_script(script.unwrap_or_default().into());
}

/// Keeps what the current step's screen shows as its answer. False keeps the step open,
/// with the reason on the screen.
fn read_choices(window: &CentralShell, slot: &mut OnboardingSlot) -> bool {
    let bridge = window.global::<OnboardingUiBridge>();
    let step = slot.entry.step();
    let answers = &mut slot.entry.answers;
    match step {
        Step::CreateChannel => answers.channel = channel_of(bridge.get_space_row()),
        Step::TeamSize => answers.team_size = team_size_of(bridge.get_team_size_row()),
        Step::TeamRoles => {
            answers.team_role = usize::try_from(bridge.get_team_role_row()).ok();
        }
        Step::TeamPermissions => {
            answers.members_can_invite_to_team = bridge.get_team_invite();
            answers.members_can_create_channels = bridge.get_team_create();
            answers.members_can_share_outside = bridge.get_team_share();
        }
        Step::GroupName => {
            let name = bridge.get_group_name().trim().to_string();
            if let Err(err) = check_name(&name) {
                bridge.set_name_error(err.to_string().into());
                return false;
            }
            answers.group_name = name;
        }
        Step::CommunityType => {
            answers.community_type = community_type_of(bridge.get_community_type_row());
        }
        Step::InviteSettings => {
            answers.invite_link = bridge.get_invite_link();
            answers.approve_new_members = bridge.get_approve_members();
            answers.members_can_invite = bridge.get_members_invite();
        }
        Step::Template => answers.template = template_of(bridge.get_template_row()),
        _ => {}
    }
    true
}

/// Adds the typed address to the invites, or says why it can't be one.
fn add_invite(window: &CentralShell, slot: &mut OnboardingSlot, typed: &str) {
    let bridge = window.global::<OnboardingUiBridge>();
    let mut all = slot.entry.answers.invites.clone();
    all.push(typed.to_string());
    match db_core::check_invite_emails(&all) {
        Ok(invites) => {
            slot.entry.answers.invites = invites;
            bridge.set_invite_email(SharedString::from(""));
            bridge.set_invite_error(SharedString::from(""));
            show_invites(window, slot);
        }
        Err(_) => bridge.set_invite_error("Enter an email address.".into()),
    }
}

fn show_invites(window: &CentralShell, slot: &OnboardingSlot) {
    let invites: Vec<SharedString> = slot
        .entry
        .answers
        .invites
        .iter()
        .map(SharedString::from)
        .collect();
    window
        .global::<OnboardingUiBridge>()
        .set_invites(ModelRc::new(VecModel::from(invites)));
}

/// Digits in a new PIN, as in the Lock Central dialog of Settings.
const PIN_DIGITS: usize = 6;

/// Turns the app lock on for the vault just made, or says why it can't be.
pub(crate) fn turn_on_lock(
    window: &CentralShell,
    password: bool,
    secret: &str,
    again: &str,
) -> Result<(), String> {
    if password && secret.chars().count() < ui_bridge::MIN_LOCK_PASSWORD_CHARS {
        return Err(format!(
            "Use at least {} characters.",
            ui_bridge::MIN_LOCK_PASSWORD_CHARS
        ));
    }
    if !password && (secret.len() != PIN_DIGITS || !secret.chars().all(|c| c.is_ascii_digit())) {
        return Err(format!("Use {PIN_DIGITS} digits."));
    }
    if secret != again {
        return Err("These don't match. Try again.".into());
    }
    // Settings stores the lock, so it also knows that it is on.
    let settings = window.global::<SettingsUiBridge>();
    settings.set_last_error(SharedString::from(""));
    if password {
        settings.invoke_set_password(secret.into());
    } else {
        settings.invoke_set_pin(secret.into());
    }
    let why = settings.get_last_error();
    if !why.is_empty() {
        return Err(why.to_string());
    }
    if !settings.get_pin_set() {
        return Err("The lock couldn't be turned on.".into());
    }
    Ok(())
}

/// The screen of a vault entry step. `None` for the steps this module does not reach yet.
fn screen_of(step: Step) -> Option<&'static str> {
    match step {
        Step::Welcome => Some("welcome"),
        Step::CreateChannel => Some("create-space"),
        Step::TeamSize => Some("team-size"),
        Step::TeamRoles => Some("team-roles"),
        Step::TeamPermissions => Some("team-permissions"),
        Step::GroupName => Some("group-name"),
        Step::MemberInvites => Some("invite-members"),
        Step::CommunityType => Some("community-type"),
        Step::InviteSettings => Some("invite-settings"),
        Step::Template => Some("template"),
        Step::BasicSetup => Some("basic-setup"),
        Step::SetupDone => Some("setup-done"),
        Step::NameVault => Some("name-vault"),
        Step::ChooseLocation => Some("choose-location"),
        Step::VaultKey => Some("your-key"),
        Step::SaveKey => Some("save-key"),
        Step::VaultReady => Some("vault-ready"),
        Step::LoginSecurity => Some("login-security"),
        _ => None,
    }
}

/// The row picked on "Create a new space".
fn channel_of(row: i32) -> Option<ChannelKind> {
    match row {
        0 => Some(ChannelKind::JustMe),
        1 => Some(ChannelKind::Team),
        2 => Some(ChannelKind::FriendsAndFamily),
        3 => Some(ChannelKind::Community),
        _ => None,
    }
}

/// The row picked on "Team size".
fn team_size_of(row: i32) -> Option<TeamSize> {
    match row {
        0 => Some(TeamSize::UpTo5),
        1 => Some(TeamSize::UpTo20),
        2 => Some(TeamSize::UpTo100),
        3 => Some(TeamSize::Over100),
        _ => None,
    }
}

/// The row picked on "Community type".
fn community_type_of(row: i32) -> Option<CommunityType> {
    match row {
        0 => Some(CommunityType::Public),
        1 => Some(CommunityType::Private),
        2 => Some(CommunityType::InviteOnly),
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
    bridge.set_login_error(SharedString::from(""));
    bridge.set_invite_error(SharedString::from(""));
    bridge.set_name_error(SharedString::from(""));
    bridge.set_location_error(SharedString::from(""));
    bridge.set_last_error(SharedString::from(""));
    let step = slot.entry.step();
    if matches!(step, Step::VaultKey | Step::SaveKey) {
        make_key(window, slot);
    }
    if step == Step::SaveKey {
        bridge.set_keychain(has_keychain());
    }
    if let Some(screen) = screen_of(step) {
        bridge.set_step(SharedString::from(screen));
    }
}

/// A key saved on a computer with no secure key store has to be under a password or PIN,
/// so the owner cannot skip that step then.
fn skip_needs_a_password(has_keychain: bool, saves_key: bool) -> bool {
    saves_key && !has_keychain
}

/// Whether a saved vault key goes to the system keychain. The same test `vault-keys`
/// makes before it falls back to a file; this only reads.
fn has_keychain() -> bool {
    vault_keys::real_profile_in_use()
        && std::env::var_os("CENTRAL_VAULT_KEY_FILE_ONLY").is_none()
        && std::env::var_os("CI").is_none()
        && vault_keys::os_vault_key_store()
            .is_ok_and(|store| store.get("central.credential.probe").is_ok())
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

#[cfg(test)]
mod no_key_store_tests {
    use super::skip_needs_a_password;

    #[test]
    fn cntrl_b_027_no_key_store_means_a_password_is_required() {
        assert!(skip_needs_a_password(false, true));
        assert!(!skip_needs_a_password(true, true));
        assert!(!skip_needs_a_password(false, false));
    }
}
