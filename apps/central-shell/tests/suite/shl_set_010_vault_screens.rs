//! Vault screens from the Dec 3 Figma pass.
//! Dewey: `SHL.SET.010.001.DSK` welcome, `SHL.SET.020.001.DSK` vault key,
//! `SHL.SET.040.001.DSK` setting up,
//! `SHL.SET.040.002.DSK` vault is ready, `SHL.SET.050.001.DSK` open with key,
//! `SHL.SET.060.001.DSK` unlock with PIN.

use std::sync::{Arc, Mutex};

use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;

use central_shell::{CentralShell, KeyRecoveryUiBridge, OnboardingUiBridge, SettingsUiBridge};
use ui_bridge::{apply_settings_intent, lock_for_startup, SettingsIntent, SettingsState};

fn found(window: &CentralShell, code: &str) -> Vec<ElementHandle> {
    ElementHandle::find_by_accessible_label(window, code).collect()
}

fn one(window: &CentralShell, code: &str) -> ElementHandle {
    let all = found(window, code);
    assert_eq!(all.len(), 1, "expected one element labelled {code}");
    all.into_iter().next().unwrap()
}

/// Click a field and type one letter.
async fn type_in(window: &CentralShell, code: &str) {
    one(window, code)
        .single_click(PointerEventButton::Left)
        .await;
    let text = slint::SharedString::from("a");
    for event in [
        slint::platform::WindowEvent::KeyPressed { text: text.clone() },
        slint::platform::WindowEvent::KeyReleased { text },
    ] {
        window.window().dispatch_event(event);
    }
}

fn run<Fut>(f: impl FnOnce(CentralShell) -> Fut + 'static)
where
    Fut: std::future::Future<Output = ()> + 'static,
{
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    slint::spawn_local(async move {
        let window = CentralShell::new().expect("shell window");
        window
            .window()
            .set_size(slint::LogicalSize::new(1280.0, 900.0));
        window.show().unwrap();
        f(window).await;
        let _ = slint::quit_event_loop();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}

/// Create a vault through the screens: welcome → new space → template → basic setup → done → name → location → key → key saved → ready → vault open.
/// A computer with no secure key store gets the pop-up on the Save your vault key step
/// (`SHL.ENT.410.104.DSK`); a test machine has none, so say "Use a password or PIN" to it.
async fn accept_no_key_store(window: &CentralShell) {
    if window.global::<OnboardingUiBridge>().get_keychain() {
        return;
    }
    one(window, "SHL.ENT.410.104.DSK");
    one(window, "Use a password or PIN")
        .single_click(PointerEventButton::Left)
        .await;
    assert!(window.global::<OnboardingUiBridge>().get_no_store_ack());
}

pub fn shl_set_010_001_create_vault_through_the_screens() {
    let dir = tempfile::tempdir().unwrap();
    let data_dir = dir.path().join("vault");
    let folder = dir.path().join("picked");
    let used = dir.path().join("used");
    std::fs::create_dir_all(&used).unwrap();
    std::fs::write(used.join("notes.txt"), "mine").unwrap();
    run(move |window| async move {
        central_shell::wire_onboarding(&window, data_dir.clone(), Arc::new(Mutex::new(None)));
        let bridge = window.global::<OnboardingUiBridge>();
        assert!(bridge.get_onboarding_open());
        assert_eq!(bridge.get_step(), "welcome");
        one(&window, "SHL.SET.010.001.DSK");

        // The gear opens Preferences.
        one(&window, "SHL.ENT.011.209.DSK").invoke_accessible_default_action();
        one(&window, "SHL.ENT.410.101.DSK");
        window
            .global::<central_shell::PreferencesUiBridge>()
            .set_open(false);

        one(&window, "SHL.ONB.010.201.DSK")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(bridge.get_step(), "create-space");
        one(&window, "SHL.SET.010.002.DSK");

        one(&window, "SHL.ENT.011.105.DSK")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(bridge.get_step(), "welcome");
        one(&window, "SHL.ONB.010.201.DSK")
            .single_click(PointerEventButton::Left)
            .await;

        // Continue waits for a choice.
        assert_eq!(one(&window, "Continue").accessible_enabled(), Some(false));
        one(&window, "Continue")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(bridge.get_step(), "create-space");
        for label in ["Just me", "Continue"] {
            one(&window, label)
                .single_click(PointerEventButton::Left)
                .await;
        }
        assert_eq!(bridge.get_step(), "template");
        one(&window, "SHL.SET.010.006.DSK");
        one(&window, "SHL.ENT.011.105.DSK")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(bridge.get_step(), "create-space");
        assert_eq!(bridge.get_space_row(), 0, "the choice is kept");
        for label in ["Continue", "Not now"] {
            one(&window, label)
                .single_click(PointerEventButton::Left)
                .await;
        }
        assert_eq!(bridge.get_step(), "basic-setup");
        one(&window, "SHL.SET.010.011.DSK");

        // A name the profile can't hold stays on the step and says why.
        bridge.set_your_name("x".repeat(500).into());
        one(&window, "Continue")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(bridge.get_step(), "basic-setup");
        assert_ne!(bridge.get_name_error(), "");

        bridge.set_your_name("Ada".into());
        one(&window, "Continue")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(bridge.get_step(), "setup-done");
        one(&window, "SHL.SET.010.012.DSK");
        one(&window, "SHL.ENT.011.105.DSK")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(bridge.get_step(), "basic-setup");
        assert_eq!(bridge.get_your_name(), "Ada", "the answer is kept");
        for _ in 0..2 {
            one(&window, "Continue")
                .single_click(PointerEventButton::Left)
                .await;
        }
        assert_eq!(bridge.get_step(), "name-vault");
        one(&window, "SHL.SET.030.001.DSK");

        // A vault needs a name.
        one(&window, "Continue")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(bridge.get_step(), "name-vault");
        assert_ne!(bridge.get_name_error(), "");
        // Typing takes the error away.
        type_in(&window, "Vault name").await;
        assert_eq!(bridge.get_name_error(), "");
        bridge.set_vault_name("".into());
        one(&window, "Continue")
            .single_click(PointerEventButton::Left)
            .await;
        assert_ne!(bridge.get_name_error(), "");
        one(&window, "SHL.ENT.011.105.DSK")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(bridge.get_step(), "setup-done");
        one(&window, "Continue")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(bridge.get_name_error(), "");
        bridge.set_vault_name("Home".into());
        one(&window, "Continue")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(bridge.get_step(), "choose-location");
        one(&window, "SHL.SET.030.002.DSK");
        one(&window, "Browse");

        // No folder, or one with files in it, stays on the step and says why.
        for bad in [String::new(), used.display().to_string()] {
            bridge.set_folder_path(bad.into());
            one(&window, "Continue")
                .single_click(PointerEventButton::Left)
                .await;
            assert_eq!(bridge.get_step(), "choose-location");
            assert_ne!(bridge.get_location_error(), "");
        }
        type_in(&window, "Vault location").await;
        assert_eq!(bridge.get_location_error(), "");
        bridge.set_folder_path(folder.display().to_string().into());
        one(&window, "Continue")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(bridge.get_location_error(), "");
        assert_eq!(bridge.get_step(), "your-key");
        let shown = bridge.get_pending_phrase().to_string();
        assert!(!bridge.get_key_copied());
        one(&window, "Copy vault key")
            .single_click(PointerEventButton::Left)
            .await;
        assert!(bridge.get_key_copied());
        one(&window, "SHL.ENT.011.105.DSK")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(bridge.get_step(), "choose-location");
        one(&window, "Continue")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(bridge.get_pending_phrase(), shown.as_str(), "the same key");
        one(&window, "Continue")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(bridge.get_step(), "save-key");
        accept_no_key_store(&window).await;
        // Without a secure key store a saved key needs a password or PIN, and "Not now" is
        // refused (`skip_needs_a_password`); this test skips it, so it keeps no saved key.
        if !bridge.get_keychain() {
            bridge.set_save_key(false);
        }
        one(&window, "SHL.SET.020.002.DSK");
        let phrase = bridge.get_pending_phrase().to_string();
        let words = phrase.split_whitespace().count();
        assert_eq!(
            words,
            central_shell::VAULT_KEY_WORDS,
            "the vault key is 12 words"
        );
        assert_eq!(slint::Model::row_count(&bridge.get_phrase_words()), words);

        // The key screen before this one keeps it hidden until asked.
        one(&window, "SHL.ENT.011.105.DSK")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(bridge.get_step(), "your-key");
        assert_eq!(
            one(&window, "SHL.ONB.010.201.DSK-phrase")
                .accessible_value()
                .unwrap_or_default(),
            "hidden"
        );
        one(&window, "SHL.ONB.010.201.DSK-phrase-eye")
            .single_click(PointerEventButton::Left)
            .await;
        assert!(bridge.get_phrase_key_revealed());
        assert_eq!(
            one(&window, "SHL.ONB.010.201.DSK-phrase")
                .accessible_value()
                .unwrap_or_default(),
            "visible"
        );
        one(&window, "Continue")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(bridge.get_step(), "save-key");

        let cont = one(&window, "Continue");
        assert_eq!(cont.accessible_enabled(), Some(false));
        cont.single_click(PointerEventButton::Left).await;
        assert_eq!(bridge.get_step(), "save-key");

        one(&window, "SHL.ENT.011.141.DSK")
            .single_click(PointerEventButton::Left)
            .await;
        assert!(bridge.get_phrase_ack());
        one(&window, "Continue")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(bridge.get_step(), "setup");
        one(&window, "SHL.SET.040.001.DSK");

        for _ in 0..100 {
            if bridge.get_step() == "vault-ready" {
                break;
            }
            wait(30).await;
        }
        assert_eq!(
            bridge.get_step(),
            "vault-ready",
            "{}",
            bridge.get_last_error()
        );
        assert!(bridge.get_onboarding_open());
        one(&window, "SHL.SET.040.002.DSK");
        // The vault is made: there is nothing to go back to.
        assert!(found(&window, "SHL.ENT.011.105.DSK").is_empty());
        one(&window, "Open vault")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(bridge.get_step(), "login-security");
        one(&window, "SHL.SET.060.003.DSK");
        click(&window, "SHL.SET.060.003.DSK-not-now").await;
        assert!(!bridge.get_onboarding_open());
        assert!(!window.global::<SettingsUiBridge>().get_pin_set());
        assert!(
            folder.join("vault.sqlite").exists(),
            "the vault is made in the picked folder"
        );
        assert!(!data_dir.join("vault.sqlite").exists());
        assert_eq!(
            db_core::vault_location::saved_vault_dir(&data_dir).unwrap(),
            folder,
            "the next start opens it"
        );
        assert_eq!(bridge.get_pending_phrase(), "");
        assert_eq!(slint::Model::row_count(&bridge.get_phrase_words()), 0);
        assert!(!bridge.get_phrase_key_revealed());
        assert!(found(&window, "SHL.SET.020.002.DSK").is_empty());
    });
}

fn press(window: &CentralShell, key: impl Into<slint::SharedString>) {
    use slint::platform::WindowEvent;
    let text = key.into();
    let window = window.window();
    window.dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    window.dispatch_event(WindowEvent::KeyReleased { text });
}

/// Welcome works with the keyboard alone: Tab, then Enter or Space.
pub fn shl_set_010_002_welcome_by_keyboard() {
    let dir = tempfile::tempdir().unwrap();
    let data_dir = dir.path().to_path_buf();
    run(move |window| async move {
        use slint::platform::Key;
        central_shell::wire_onboarding(&window, data_dir, Arc::new(Mutex::new(None)));
        let bridge = window.global::<OnboardingUiBridge>();
        wait(50).await;

        // Nothing is chosen until Tab reaches a button.
        press(&window, Key::Return);
        assert_eq!(bridge.get_step(), "welcome");

        press(&window, Key::Tab);
        press(&window, Key::Tab);
        press(&window, " ");
        assert_eq!(bridge.get_step(), "restore");

        bridge.set_step("welcome".into());
        wait(50).await;
        press(&window, Key::Tab);
        press(&window, Key::Return);
        assert_eq!(bridge.get_step(), "create-space");
    });
}

async fn wait(ms: u64) {
    let (tx, rx) = std::sync::mpsc::channel::<()>();
    slint::Timer::single_shot(std::time::Duration::from_millis(ms), move || {
        let _ = tx.send(());
    });
    loop {
        if rx.try_recv().is_ok() {
            return;
        }
        yield_now().await;
    }
}

async fn yield_now() {
    let mut yielded = false;
    std::future::poll_fn(move |cx| {
        if yielded {
            std::task::Poll::Ready(())
        } else {
            yielded = true;
            cx.waker().wake_by_ref();
            std::task::Poll::Pending
        }
    })
    .await
}

/// Open with a key: single field, pasted key fills the value, Back returns.
pub fn shl_set_050_001_open_with_key_screen() {
    let dir = tempfile::tempdir().unwrap();
    let data_dir = dir.path().to_path_buf();
    run(move |window| async move {
        central_shell::wire_onboarding(&window, data_dir, Arc::new(Mutex::new(None)));
        let bridge = window.global::<OnboardingUiBridge>();
        one(&window, "SHL.ONB.010.202.DSK")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(bridge.get_step(), "restore");
        one(&window, "SHL.SET.050.001.DSK");
        assert_eq!(found(&window, "SHL.ONB.010.202.DSK-input").len(), 1);
        assert_eq!(
            one(&window, "SHL.ONB.010.202.DSK-input")
                .accessible_value()
                .as_deref(),
            Some("hidden")
        );
        assert!(!bridge.get_restore_key_revealed());
        assert_eq!(
            one(&window, "SHL.ONB.010.202.DSK-restore").accessible_enabled(),
            Some(false)
        );

        bridge.invoke_restore_key_edited("river lantern copper meadow".into());
        assert_eq!(bridge.get_restore_words(), "river lantern copper meadow");
        bridge.invoke_restore_key_edited(
            "river harbor copper meadow oak pine cedar birch maple willow aspen elm".into(),
        );
        assert_eq!(
            bridge.get_restore_words().split_whitespace().count(),
            central_shell::VAULT_KEY_WORDS
        );
        assert_eq!(
            one(&window, "SHL.ONB.010.202.DSK-restore").accessible_enabled(),
            Some(true)
        );

        one(&window, "SHL.ONB.010.202.DSK-restore")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(bridge.get_step(), "verify");
        one(&window, "SHL.SET.050.002.DSK");
        for _ in 0..100 {
            if bridge.get_step() == "restore" {
                break;
            }
            wait(30).await;
        }
        assert!(bridge.get_onboarding_open());
        assert_eq!(bridge.get_step(), "restore");
        assert_eq!(
            bridge.get_last_error(),
            "That key isn't right. Check it and try again."
        );

        // Changing the key clears the error.
        bridge.invoke_restore_key_edited("river".into());
        assert_eq!(bridge.get_last_error(), "");

        // "I've lost my vault key" leads to this system's recovery screen. No vault was saved
        // on this device, so it says so and gives no steps.
        click(&window, "SHL.SET.050.001.DSK-lost").await;
        one(&window, "SHL.SET.410.005.DSK");
        click(&window, "SHL.SET.410.005.DSK-steps").await;
        assert!(found(&window, "SHL.SET.410.005.DSK").is_empty());
        one(&window, "SHL.SET.050.004.DSK");
        assert!(found(&window, "SHL.ONB.010.202.DSK-input").is_empty());
        let note = one(&window, "SHL.SET.050.004.DSK-note").accessible_description();
        assert!(note.unwrap().contains("No saved key was found"));
        assert!(found(&window, "SHL.SET.050.004.DSK-step").is_empty());
        assert!(found(&window, "SHL.SET.050.004.DSK-copy").is_empty());

        // With steps and a script, as on Windows.
        let recovery = window.global::<KeyRecoveryUiBridge>();
        recovery.set_note("".into());
        recovery.set_steps(slint::ModelRc::new(slint::VecModel::from(vec![
            "Open Windows PowerShell.".into(),
            "Copy the script below.".into(),
        ])));
        recovery.set_script("# sample script".into());
        wait(30).await;
        assert_eq!(found(&window, "SHL.SET.050.004.DSK-step").len(), 2);
        one(&window, "SHL.SET.050.004.DSK-script");
        click(&window, "SHL.SET.050.004.DSK-copy").await;
        click(&window, "SHL.SET.050.004.DSK-continue").await;
        assert!(found(&window, "SHL.SET.050.004.DSK").is_empty());
        assert_eq!(bridge.get_step(), "restore");

        one(&window, "SHL.ENT.011.105.DSK")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(bridge.get_step(), "welcome");
        assert_eq!(bridge.get_last_error(), "");
    });
}

/// A vault with a PIN opens locked; a wrong PIN says so; "Forgot" asks for the vault key.
pub fn shl_set_060_001_unlock_screen_follows_the_lock() {
    let dir = tempfile::tempdir().unwrap();
    let data_dir = dir.path().join("vault");
    run(move |window| async move {
        let settings = window.global::<SettingsUiBridge>();
        assert!(found(&window, "SHL.SET.060.001.DSK").is_empty());

        // The vault and its PIN are made as an earlier run of the app would have.
        let mut state = SettingsState::new(&data_dir);
        let create = SettingsIntent::CreateVault { phrase_ack: true };
        let vault = apply_settings_intent(None, &mut state, &create)
            .unwrap()
            .expect("new vault");
        let set_pin = SettingsIntent::SetPin {
            pin: "424242".into(),
        };
        apply_settings_intent(Some(&vault), &mut state, &set_pin).unwrap();
        let key = vault.recovery_phrase_words().unwrap();
        central_shell::wire_settings_ui(&window, Arc::new(Mutex::new(vault)));

        // Opening the app: locked at once.
        assert!(settings.get_pin_locked());
        one(&window, "SHL.SET.060.001.DSK");
        // The title bar stays, to move and close the window, but names nothing in the vault.
        let title = one(&window, "SHL.TTL.010.001.DSK");
        assert_eq!(title.accessible_description().unwrap_or_default(), "");
        one(&window, "SHL.TTL.140.203.DSK");
        one(&window, "SHL.SET.250.303.DSK-lock-input");
        click(&window, "SHL.SET.250.303.DSK-lock-unlock").await;
        assert_eq!(settings.get_lock_error(), "", "nothing typed");

        settings.set_pin_draft("000000".into());
        click(&window, "SHL.SET.250.303.DSK-lock-unlock").await;
        assert!(settings.get_pin_locked());
        assert_eq!(
            settings.get_lock_error(),
            "That PIN isn't right. Try again."
        );
        assert_eq!(settings.get_pin_draft(), "", "the wrong PIN is cleared");

        // Forgot: the vault key, with no Preferences and a way back.
        click(&window, "SHL.SET.060.001.DSK-forgot").await;
        one(&window, "SHL.SET.050.001.DSK");
        assert!(found(&window, "SHL.ENT.011.209.DSK").is_empty());
        click(&window, "SHL.ENT.011.105.DSK").await;
        one(&window, "SHL.SET.060.001.DSK");
        assert_eq!(settings.get_lock_error(), "");

        click(&window, "SHL.SET.060.001.DSK-forgot").await;
        let wrong = vault_keys::Phrase::generate().words().to_string();
        settings.set_lock_words(wrong.into());
        settings.invoke_submit_lock_key();
        assert_eq!(settings.get_lock_step(), "key");
        assert_eq!(
            settings.get_lock_key_error(),
            "That key isn't right. Check it and try again."
        );
        settings.set_lock_words(key.into());
        settings.invoke_submit_lock_key();
        assert_eq!(settings.get_lock_step(), "new");
        assert_eq!(settings.get_lock_words(), "", "the key is not kept");
        assert!(settings.get_pin_locked(), "still locked until a new lock");

        // Then "Add login security", as after making a vault. Leaving it keeps the old PIN.
        one(&window, "SHL.SET.060.003.DSK");
        settings.invoke_leave_lock_reset();
        settings.set_pin_draft("424242".into());
        click(&window, "SHL.SET.250.303.DSK-lock-unlock").await;
        assert!(!settings.get_pin_locked());
        assert!(found(&window, "SHL.SET.060.001.DSK").is_empty());
        assert_eq!(settings.get_pin_draft(), "");

        // A new PIN set this way replaces the old one and opens the app.
        settings.set_pin_locked(true);
        settings.set_lock_step("new".into());
        settings.invoke_set_new_lock(false, "111111".into(), "222222".into());
        assert_eq!(
            settings.get_lock_new_error(),
            "These don't match. Try again."
        );
        assert!(settings.get_pin_locked());
        settings.invoke_set_new_lock(false, "111111".into(), "111111".into());
        assert!(settings.get_pin_set() && !settings.get_pin_locked());
        let unlock = |pin: &str| {
            let mut next = SettingsState::new(&data_dir);
            lock_for_startup(&mut next);
            let pin = pin.into();
            apply_settings_intent(None, &mut next, &SettingsIntent::Unlock { pin })
        };
        assert!(unlock("424242").is_err(), "the old PIN is gone");
        assert!(unlock("111111").is_ok());

        // "Not now" turns the lock off.
        settings.set_pin_locked(true);
        settings.set_lock_step("new".into());
        click(&window, "SHL.SET.060.003.DSK-not-now").await;
        assert!(!settings.get_pin_set() && !settings.get_pin_locked());
    });
}

async fn click(window: &CentralShell, code: &str) {
    one(window, code)
        .single_click(PointerEventButton::Left)
        .await;
}

/// The gear opens Preferences: network and vault location, kept only by Save.
pub fn shl_set_010_003_preferences_behind_the_gear() {
    let dir = tempfile::tempdir().unwrap();
    let data_dir = dir.path().join("vault");
    let folder = dir.path().join("picked");
    run(move |window| async move {
        use slint::platform::Key;
        central_shell::wire_onboarding(&window, data_dir, Arc::new(Mutex::new(None)));
        let bridge = window.global::<OnboardingUiBridge>();
        let prefs = window.global::<central_shell::PreferencesUiBridge>();
        wait(50).await;
        let gear = || one(&window, "SHL.ENT.011.209.DSK");

        gear().single_click(PointerEventButton::Left).await;
        assert!(prefs.get_open());
        one(&window, "SHL.ENT.410.101.DSK");
        assert!(found(&window, "SHL.ENT.410.101.DSK-import").is_empty());

        // Self-hosted needs its server file before it can be saved.
        click(&window, "SHL.ENT.011.057.DSK").await;
        click(&window, "SHL.ENT.410.103.DSK-self-hosted").await;
        one(&window, "SHL.ENT.410.101.DSK-import");
        click(&window, "SHL.ENT.410.101.DSK-save").await;
        assert!(prefs.get_open());
        assert_ne!(prefs.get_error(), "");

        // Escape closes without saving.
        press(&window, Key::Escape);
        assert!(!prefs.get_open());
        gear().single_click(PointerEventButton::Left).await;
        assert_eq!(prefs.get_network_row(), 0);

        click(&window, "SHL.ENT.011.057.DSK").await;
        click(&window, "SHL.ENT.410.103.DSK-local").await;
        prefs.set_location(folder.display().to_string().into());
        click(&window, "SHL.ENT.410.101.DSK-save").await;
        assert!(!prefs.get_open(), "{}", prefs.get_error());
        assert_eq!(
            bridge.get_folder_path().as_str(),
            folder.display().to_string(),
            "Choose location starts from it"
        );

        gear().single_click(PointerEventButton::Left).await;
        assert_eq!(prefs.get_network_row(), 1);
        assert_eq!(prefs.get_location().as_str(), folder.display().to_string());
        click(&window, "SHL.ENT.410.101.DSK-reset").await;
        click(&window, "SHL.ENT.410.101.DSK-save").await;
        assert_eq!(bridge.get_folder_path(), "");
        assert!(found(&window, "SHL.ENT.410.101.DSK").is_empty());
    });
}

/// A good key: Verifying, then "Open vault" closes the vault entry.
pub fn shl_set_050_002_a_good_key_opens_the_vault() {
    let dir = tempfile::tempdir().unwrap();
    let data_dir = dir.path().join("vault");
    run(move |window| async move {
        central_shell::wire_onboarding(&window, data_dir.clone(), Arc::new(Mutex::new(None)));
        let bridge = window.global::<OnboardingUiBridge>();
        // A vault already here, with a PIN: its key is more than the PIN asks.
        let mut state = SettingsState::new(&data_dir);
        let create = SettingsIntent::CreateVault { phrase_ack: true };
        let vault = apply_settings_intent(None, &mut state, &create)
            .unwrap()
            .expect("new vault");
        let set_pin = SettingsIntent::SetPin {
            pin: "424242".into(),
        };
        apply_settings_intent(Some(&vault), &mut state, &set_pin).unwrap();
        let key = vault.recovery_phrase_words().unwrap();
        drop(vault);
        bridge.set_onboarding_open(true);
        click(&window, "SHL.ONB.010.202.DSK").await;
        bridge.invoke_restore_key_edited(key.into());
        click(&window, "SHL.ONB.010.202.DSK-restore").await;
        assert_eq!(bridge.get_step(), "verify");
        for _ in 0..200 {
            if bridge.get_step() != "verify" {
                break;
            }
            wait(30).await;
        }
        assert_eq!(
            bridge.get_step(),
            "open-vault",
            "{}",
            bridge.get_last_error()
        );
        one(&window, "SHL.SET.050.003.DSK");
        assert!(data_dir.join("vault.sqlite").exists());
        let settings = window.global::<SettingsUiBridge>();
        assert!(settings.get_pin_set() && !settings.get_pin_locked());
        assert_eq!(bridge.get_restore_words(), "");
        assert!(found(&window, "SHL.ENT.011.105.DSK").is_empty());
        click(&window, "SHL.ENT.011.005.DSK").await;
        assert!(!bridge.get_onboarding_open());
    });
}

/// Clicks each label in turn, then checks the step it ends on.
async fn walk(window: &CentralShell, labels: &[&str], step: &str) {
    for label in labels {
        click(window, label).await;
    }
    assert_eq!(
        window.global::<OnboardingUiBridge>().get_step(),
        step,
        "after {labels:?}"
    );
}

const BACK: &str = "SHL.ENT.011.105.DSK";

/// Team, "Friends and family" and "Community" follow their own steps to "Name your vault",
/// Back retraces them with the answers kept, and "Not now" goes on like Continue.
pub fn shl_set_010_004_each_lane_to_name_your_vault() {
    let dir = tempfile::tempdir().unwrap();
    let data_dir = dir.path().join("vault");
    run(move |window| async move {
        central_shell::wire_onboarding(&window, data_dir, Arc::new(Mutex::new(None)));
        let bridge = window.global::<OnboardingUiBridge>();
        click(&window, "SHL.ONB.010.201.DSK").await;

        // Team: size can be skipped, the role cannot.
        walk(&window, &["Team", "Continue"], "team-size").await;
        walk(&window, &["Not now"], "team-roles").await;
        assert_eq!(one(&window, "Continue").accessible_enabled(), Some(false));
        walk(&window, &[BACK], "team-size").await;
        walk(&window, &["6–20", "Continue"], "team-roles").await;
        walk(&window, &["Editor", "Continue"], "team-permissions").await;
        walk(&window, &["Share outside the team", "Continue"], "template").await;
        walk(&window, &["Not now"], "setup-done").await;
        one(&window, "Your team is set up");
        walk(&window, &["Continue"], "name-vault").await;
        walk(&window, &[BACK], "setup-done").await;
        walk(&window, &[BACK], "template").await;
        walk(&window, &["Wiki", "Continue"], "setup-done").await;
        walk(&window, &[BACK, BACK], "team-permissions").await;
        assert!(bridge.get_team_share(), "the switch is kept");
        walk(&window, &[BACK], "team-roles").await;
        assert_eq!(bridge.get_team_role_row(), 1);
        walk(&window, &[BACK], "team-size").await;
        assert_eq!(bridge.get_team_size_row(), 1);
        walk(&window, &[BACK], "create-space").await;
        assert_eq!(bridge.get_space_row(), 1, "the choice is kept");

        // Friends and family: a name is needed, invites are not.
        walk(&window, &["Friends and family", "Continue"], "group-name").await;
        assert_eq!(one(&window, "Continue").accessible_enabled(), Some(false));
        bridge.set_group_name("Cousins".into());
        walk(&window, &["Continue"], "invite-members").await;
        bridge.invoke_add_invite("not an address".into());
        assert_ne!(bridge.get_invite_error(), "");
        bridge.set_invite_email("sam@example.com".into());
        walk(&window, &["Continue"], "template").await;
        walk(&window, &["Not now"], "setup-done").await;
        one(&window, "Your group is set up");
        walk(&window, &[BACK, BACK], "invite-members").await;
        assert_eq!(slint::Model::row_count(&bridge.get_invites()), 1);
        bridge.invoke_remove_invite(0);
        assert_eq!(slint::Model::row_count(&bridge.get_invites()), 0);
        walk(&window, &[BACK], "group-name").await;
        assert_eq!(bridge.get_group_name(), "Cousins");
        walk(&window, &[BACK], "create-space").await;
        assert_eq!(bridge.get_space_row(), 2);

        // Community.
        walk(&window, &["Community", "Continue"], "community-type").await;
        walk(&window, &["Private", "Continue"], "invite-settings").await;
        walk(&window, &["Continue"], "template").await;
        walk(&window, &["Blank", "Continue"], "setup-done").await;
        one(&window, "Your community is set up");
        walk(&window, &[BACK, BACK, BACK], "community-type").await;
        assert_eq!(bridge.get_community_type_row(), 1);
        walk(&window, &[BACK], "create-space").await;
        assert_eq!(bridge.get_space_row(), 3);

        // Just me: "Not now" leads to Basic setup.
        walk(&window, &["Just me", "Continue"], "template").await;
        walk(&window, &["Not now"], "basic-setup").await;
    });
}

/// "Add login security" after "Open vault": Escape goes back, a mismatch says so, "Turn on"
/// sets the lock and leaves the vault entry.
pub fn shl_set_060_003_add_login_security() {
    let dir = tempfile::tempdir().unwrap();
    let data_dir = dir.path().join("vault");
    run(move |window| async move {
        use slint::platform::Key;
        central_shell::wire_onboarding(&window, data_dir.clone(), Arc::new(Mutex::new(None)));
        let bridge = window.global::<OnboardingUiBridge>();
        click(&window, "SHL.ONB.010.201.DSK").await;
        walk(&window, &["Just me", "Continue"], "template").await;
        walk(&window, &["Not now", "Continue"], "setup-done").await;
        walk(&window, &["Continue"], "name-vault").await;
        bridge.set_vault_name("Mine".into());
        walk(&window, &["Continue"], "choose-location").await;
        bridge.set_folder_path(data_dir.display().to_string().into());
        walk(&window, &["Continue", "Continue"], "save-key").await;
        accept_no_key_store(&window).await;
        walk(&window, &["SHL.ENT.011.141.DSK", "Continue"], "setup").await;
        for _ in 0..100 {
            if bridge.get_step() == "vault-ready" {
                break;
            }
            wait(30).await;
        }
        walk(&window, &["Open vault"], "login-security").await;
        wait(30).await;
        press(&window, Key::Escape);
        assert_eq!(bridge.get_step(), "vault-ready");
        walk(&window, &["Open vault"], "login-security").await;
        assert_eq!(
            one(&window, "SHL.SET.060.003.DSK-turn-on").accessible_enabled(),
            Some(false)
        );

        bridge.invoke_turn_on_login_security(false, "12".into(), "12".into());
        assert_eq!(bridge.get_login_error(), "Use 6 digits.");
        bridge.invoke_turn_on_login_security(false, "123456".into(), "654321".into());
        assert_eq!(bridge.get_login_error(), "These don't match. Try again.");
        assert!(bridge.get_onboarding_open());
        bridge.invoke_turn_on_login_security(true, "short".into(), "short".into());
        assert_eq!(bridge.get_login_error(), "Use at least 8 characters.");

        bridge.invoke_turn_on_login_security(false, "123456".into(), "123456".into());
        assert_eq!(bridge.get_login_error(), "");
        assert!(!bridge.get_onboarding_open());
        let settings = window.global::<SettingsUiBridge>();
        assert!(settings.get_pin_set());
        assert!(!settings.get_pin_locked());
    });
}
