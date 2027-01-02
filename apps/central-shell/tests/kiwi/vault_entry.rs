//! Twins of the Kiwi "Vault Entry" cases. Each check follows the manual case's steps
//! through the real screens.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use ::i_slint_backend_testing::init_integration_test_with_system_time;
use central_shell::launch_unlock::{unlock_at_launch, LaunchUnlock};
use db_core::vault::VaultError;

use central_shell::{CentralShell, CentralUiBridge, OnboardingUiBridge, SettingsUiBridge};
use db_core::VaultManager;
use slint::{ComponentHandle, Model};

use crate::harness::{click, click_left, found, one, run, run_again, wait, walk, Case};

const PIN: &str = "123456";
const TASK: &str = "Kiwi test task";

fn vault_dir(home: &Path) -> PathBuf {
    home.join("vault")
}

fn first_run(window: &CentralShell, home: &Path) {
    central_shell::wire_onboarding(window, vault_dir(home), Arc::new(Mutex::new(None)));
    let ui = window.global::<OnboardingUiBridge>();
    assert!(ui.get_onboarding_open(), "first-run setup should open");
    assert_eq!(ui.get_step(), "welcome");
}

async fn to_name_vault(window: &CentralShell) {
    click(window, "SHL.ONB.010.201.DSK").await;
    walk(
        window,
        &["Just me", "Continue", "Not now", "Continue", "Continue"],
    )
    .await;
    assert_eq!(
        window.global::<OnboardingUiBridge>().get_step(),
        "name-vault"
    );
}

async fn to_location(window: &CentralShell) {
    to_name_vault(window).await;
    window
        .global::<OnboardingUiBridge>()
        .set_vault_name("Test vault".into());
    click(window, "Continue").await;
    assert_eq!(
        window.global::<OnboardingUiBridge>().get_step(),
        "choose-location"
    );
}

async fn to_save_key(window: &CentralShell, home: &Path) {
    to_location(window).await;
    pick_folder(window, home);
    walk(window, &["Continue", "Continue"]).await;
    assert_eq!(window.global::<OnboardingUiBridge>().get_step(), "save-key");
}

/// "I've saved my vault key": press the box itself, at the left of its row.
async fn tick_saved_key(window: &CentralShell) {
    // A test machine has no OS key store, so a warning covers the screen first.
    if !window.global::<OnboardingUiBridge>().get_keychain() {
        click(window, "SHL.ENT.410.104.DSK-accept").await;
    }
    click_left(window, "SHL.ENT.011.141.DSK");
    wait(60).await;
    assert!(
        window.global::<OnboardingUiBridge>().get_phrase_ack(),
        "box did not tick"
    );
}

/// The location field starts empty; type a folder inside the throwaway home.
fn pick_folder(window: &CentralShell, home: &Path) {
    window
        .global::<OnboardingUiBridge>()
        .set_folder_path(vault_dir(home).display().to_string().into());
}

async fn wait_for_step(window: &CentralShell, step: &str) {
    let ui = window.global::<OnboardingUiBridge>();
    for _ in 0..300 {
        if ui.get_step() == step {
            return;
        }
        wait(30).await;
    }
    panic!(
        "stayed on {} instead of {step}: {}",
        ui.get_step(),
        ui.get_last_error()
    );
}

async fn to_ready(window: &CentralShell, home: &Path) {
    to_save_key(window, home).await;
    tick_saved_key(window).await;
    click(window, "Continue").await;
    wait_for_step(window, "vault-ready").await;
}

/// Makes a vault through the screens, turns on a test PIN, and adds one task.
fn make_vault_with_pin(home: PathBuf) {
    run(move |window| async move {
        first_run(&window, &home);
        to_save_key(&window, &home).await;
        // The app clears the words once the vault is made, so keep the throwaway key now.
        let words: Vec<String> = window
            .global::<OnboardingUiBridge>()
            .get_phrase_words()
            .iter()
            .map(|word| word.to_string())
            .collect();
        assert_eq!(words.len(), 12);
        std::fs::write(home.join("test-key"), words.join(" ")).expect("keep the test key");
        tick_saved_key(&window).await;
        click(&window, "Continue").await;
        wait_for_step(&window, "vault-ready").await;
        click(&window, "Open vault").await;
        let ui = window.global::<OnboardingUiBridge>();
        assert_eq!(ui.get_step(), "login-security");
        ui.invoke_turn_on_login_security(false, PIN.into(), PIN.into());
        assert_eq!(ui.get_login_error(), "");
        assert!(!ui.get_onboarding_open(), "setup should be finished");
        window.global::<CentralUiBridge>().invoke_create_object(
            "task".into(),
            TASK.into(),
            "".into(),
        );
        for _ in 0..100 {
            if window.global::<CentralUiBridge>().get_active_object().title == TASK {
                return;
            }
            wait(30).await;
        }
        panic!("the test task was not created");
    });
}

fn has_task(vault: &VaultManager) -> bool {
    let space = vault.list_spaces().expect("spaces")[0].space_id.clone();
    vault
        .list_space_objects(&space, None, Some(&db_core::QueryCapability::owner()))
        .expect("objects")
        .iter()
        .any(|doc| doc.title() == TASK)
}

fn locked(window: &CentralShell) -> bool {
    window.global::<SettingsUiBridge>().get_pin_locked()
}

fn welcome(home: PathBuf) {
    run(move |window| async move {
        first_run(&window, &home);
        one(&window, "SHL.SET.010.001.DSK");
        one(&window, "SHL.ONB.010.201.DSK");
        one(&window, "SHL.ONB.010.202.DSK");
        assert_eq!(
            window.global::<CentralUiBridge>().get_spaces().row_count(),
            0
        );
    });
}

fn name_it(home: PathBuf) {
    run(move |window| async move {
        first_run(&window, &home);
        to_name_vault(&window).await;
        click(&window, "Continue").await;
        let ui = window.global::<OnboardingUiBridge>();
        assert_eq!(
            ui.get_step(),
            "name-vault",
            "an empty name must not move on"
        );
        assert_eq!(ui.get_name_error(), "Enter a vault name.");
        ui.set_vault_name("Test vault".into());
        click(&window, "Continue").await;
        assert_eq!(ui.get_step(), "choose-location");
        assert!(!vault_dir(&home).join("vault.sqlite").exists());
    });
}

fn location(home: PathBuf) {
    run(move |window| async move {
        first_run(&window, &home);
        to_location(&window).await;
        let ui = window.global::<OnboardingUiBridge>();
        assert_eq!(ui.get_folder_path(), "", "the field should start empty");
        click(&window, "Continue").await;
        assert_eq!(ui.get_location_error(), "Choose a folder for your vault.");
        pick_folder(&window, &home);
        walk(&window, &["Continue", "Continue"]).await;
        tick_saved_key(&window).await;
        click(&window, "Continue").await;
        wait_for_step(&window, "vault-ready").await;
        assert!(
            vault_dir(&home).join("vault.sqlite").exists(),
            "vault not in the folder picked"
        );
    });
}

fn key_shown(home: PathBuf) {
    run(move |window| async move {
        first_run(&window, &home);
        to_location(&window).await;
        pick_folder(&window, &home);
        click(&window, "Continue").await;
        let ui = window.global::<OnboardingUiBridge>();
        assert_eq!(ui.get_step(), "your-key");
        assert_eq!(ui.get_phrase_words().row_count(), 12);
        click(&window, "Copy vault key").await;
        assert!(ui.get_key_copied(), "Copy did not report success");
        click(&window, "Continue").await;
        assert_eq!(ui.get_step(), "save-key");
        assert_eq!(one(&window, "Continue").accessible_enabled(), Some(false));
        tick_saved_key(&window).await;
        assert_eq!(one(&window, "Continue").accessible_enabled(), Some(true));
    });
}

fn finishes(home: PathBuf) {
    run(move |window| async move {
        first_run(&window, &home);
        to_ready(&window, &home).await;
        assert!(
            !found(&window, "Test vault").is_empty(),
            "ready screen should name the vault"
        );
        click(&window, "Open vault").await;
        let ui = window.global::<OnboardingUiBridge>();
        ui.invoke_turn_on_login_security(false, PIN.into(), PIN.into());
        assert!(!window.global::<OnboardingUiBridge>().get_onboarding_open());
        assert!(window.global::<CentralUiBridge>().get_spaces().row_count() > 0);
    });
}

/// Starts on a PIN-locked vault the way `main` does: the vault will not open without the
/// PIN, so the launch lock screen comes first. Returns how that screen ended.
fn launch_locked<Fut>(
    home: &Path,
    drive: impl FnOnce(CentralShell) -> Fut + 'static,
) -> LaunchUnlock
where
    Fut: std::future::Future<Output = ()> + 'static,
{
    let dir = vault_dir(home);
    assert!(
        !central_shell::needs_onboarding(&dir),
        "setup should not run again"
    );
    assert!(
        matches!(VaultManager::init_or_load(&dir), Err(VaultError::KeyLocked)),
        "the vault opened without asking for the PIN"
    );
    init_integration_test_with_system_time();
    let window = CentralShell::new().expect("shell window");
    window
        .window()
        .set_size(slint::LogicalSize::new(1280.0, 900.0));
    let handle = window.clone_strong();
    slint::spawn_local(async move {
        wait(60).await;
        drive(handle).await;
    })
    .expect("spawn lock check");
    unlock_at_launch(&window, &dir)
}

async fn try_pin(window: &CentralShell, pin: &str) {
    window
        .global::<SettingsUiBridge>()
        .set_pin_draft(pin.into());
    click(window, "SHL.SET.250.303.DSK-lock-unlock").await;
}

fn asks_for_pin(home: PathBuf) {
    let outcome = launch_locked(&home, |window| async move {
        assert!(locked(&window));
        one(&window, "SHL.SET.060.001.DSK");
        let title = one(&window, "SHL.TTL.010.001.DSK");
        assert_eq!(
            title.accessible_description().unwrap_or_default(),
            "",
            "title names content"
        );
        assert_eq!(
            window.global::<CentralUiBridge>().get_spaces().row_count(),
            0
        );
        try_pin(&window, PIN).await;
    });
    let LaunchUnlock::Opened(vault) = outcome else {
        panic!("the right PIN did not open the vault");
    };
    assert!(has_task(&vault));
}

fn wrong_pin(home: PathBuf) {
    let outcome = launch_locked(&home, |window| async move {
        try_pin(&window, "000000").await;
        wait(300).await;
        assert!(locked(&window));
        assert_eq!(
            window.global::<SettingsUiBridge>().get_lock_error(),
            "Incorrect PIN"
        );
        let _ = slint::quit_event_loop();
    });
    assert!(
        matches!(outcome, LaunchUnlock::Closed),
        "a wrong PIN opened the vault"
    );
}

fn forgot_pin(home: PathBuf) {
    let outcome = launch_locked(&home, |window| async move {
        click(&window, "SHL.SET.060.001.DSK-forgot").await;
    });
    assert!(
        matches!(outcome, LaunchUnlock::UseVaultKey),
        "no way to the vault key"
    );

    // `main` then shows the enter-your-key screen.
    let words = std::fs::read_to_string(home.join("test-key")).expect("test key");
    let dir = vault_dir(&home);
    run_again(move |window| async move {
        let slot = Arc::new(Mutex::new(None));
        central_shell::wire_onboarding(&window, dir, slot.clone());
        let ui = window.global::<OnboardingUiBridge>();
        ui.set_onboarding_open(true);
        ui.set_step("restore".into());
        wait(100).await;
        ui.invoke_restore_key_edited(words.into());
        click(&window, "SHL.ONB.010.202.DSK-restore").await;
        wait_for_step(&window, "open-vault").await;
        click(&window, "Open vault").await;
        assert!(!ui.get_onboarding_open());
        // The restored vault goes straight to the window, not back to the entry slot.
        assert!(slot.lock().unwrap().is_none());
        assert!(
            window.global::<CentralUiBridge>().get_spaces().row_count() > 0,
            "no data shown"
        );
    });
}

/// After a restart, the restored vault still holds the task.
fn data_intact(home: PathBuf) {
    let dir = vault_dir(&home);
    let vault = match VaultManager::init_or_load(&dir) {
        Err(VaultError::KeyLocked) => {
            VaultManager::unlock_with_password(&dir, PIN).expect("open with the PIN")
        }
        other => other.expect("open the restored vault"),
    };
    assert!(has_task(&vault), "data should be intact");
}

fn correct_key(home: PathBuf) {
    run(move |window| async move {
        first_run(&window, &home);
        click(&window, "SHL.ONB.010.202.DSK").await;
        let ui = window.global::<OnboardingUiBridge>();
        let words = vault_keys::Phrase::generate().words().to_string();
        ui.invoke_restore_key_edited(words.into());
        click(&window, "SHL.ONB.010.202.DSK-restore").await;
        wait_for_step(&window, "open-vault").await;
        click(&window, "Open vault").await;
        assert!(!ui.get_onboarding_open());
    });
}

fn wrong_words(home: PathBuf) {
    run(move |window| async move {
        first_run(&window, &home);
        click(&window, "SHL.ONB.010.202.DSK").await;
        let ui = window.global::<OnboardingUiBridge>();
        ui.invoke_restore_key_edited(
            "river lantern copper meadow stone apple cloud violin harbor pencil orange window"
                .into(),
        );
        click(&window, "SHL.ONB.010.202.DSK-restore").await;
        for _ in 0..200 {
            if ui.get_step() != "verify" {
                break;
            }
            wait(30).await;
        }
        assert_eq!(ui.get_step(), "restore");
        assert_ne!(ui.get_last_error(), "", "no error shown");
        assert!(!vault_dir(&home).join("vault.sqlite").exists());
    });
}

fn lost_key(home: PathBuf) {
    run(move |window| async move {
        first_run(&window, &home);
        click(&window, "SHL.ONB.010.202.DSK").await;
        click(&window, "SHL.SET.050.001.DSK-lost").await;
        one(&window, "SHL.SET.410.005.DSK");
        click(&window, "SHL.SET.410.005.DSK-steps").await;
        one(&window, "SHL.SET.050.004.DSK");
        let note = one(&window, "SHL.SET.050.004.DSK-note").accessible_description();
        assert!(note.unwrap_or_default().contains("No saved key was found"));
    });
}

/// A vault with tasks already in it and no lock, made the way the seed tool makes one.
fn seed(home: PathBuf) {
    let mut vault = VaultManager::init_or_load(vault_dir(&home)).expect("seed vault");
    let space = vault.list_spaces().expect("spaces")[0].space_id.clone();
    vault
        .create_object(&space, db_core::ObjectType::Task, TASK, Some("Todo"))
        .expect("seed task");
}

fn seeded_opens_with_data(home: PathBuf) {
    let dir = vault_dir(&home);
    assert!(
        !central_shell::needs_onboarding(&dir),
        "setup should not run again"
    );
    let vault = Arc::new(Mutex::new(
        VaultManager::init_or_load(&dir).expect("open vault"),
    ));
    run(move |window| async move {
        central_shell::wire_live_vault(&window, vault.clone());
        wait(100).await;
        assert!(!window.global::<OnboardingUiBridge>().get_onboarding_open());
        assert!(!locked(&window));
        assert!(has_task(&vault.lock().unwrap()));
        assert!(
            window.global::<CentralUiBridge>().get_spaces().row_count() > 0,
            "the window shows no spaces"
        );
    });
}

pub const CASES: &[Case] = &[
    Case {
        key: "ve-01",
        phases: &[welcome],
    },
    Case {
        key: "ve-02",
        phases: &[name_it],
    },
    Case {
        key: "ve-03",
        phases: &[location],
    },
    Case {
        key: "ve-04",
        phases: &[key_shown],
    },
    Case {
        key: "ve-05",
        phases: &[finishes],
    },
    Case {
        key: "ve-07",
        phases: &[make_vault_with_pin, asks_for_pin],
    },
    Case {
        key: "ve-08",
        phases: &[make_vault_with_pin, wrong_pin],
    },
    Case {
        key: "ve-09",
        phases: &[make_vault_with_pin, forgot_pin, data_intact],
    },
    Case {
        key: "ve-10",
        phases: &[correct_key],
    },
    Case {
        key: "ve-11",
        phases: &[wrong_words],
    },
    Case {
        key: "ve-12",
        phases: &[lost_key],
    },
    Case {
        key: "ve-13",
        phases: &[seed, seeded_opens_with_data],
    },
];
