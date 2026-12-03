//! Vault screens from the Dec 3 Figma pass.
//! Dewey: `SHL.SET.010.001.DSK` welcome, `SHL.SET.020.001.DSK` vault key,
//! `SHL.SET.040.001.DSK` setting up, `SHL.SET.050.001.DSK` open with key,
//! `SHL.SET.060.001.DSK` unlock with PIN.

use std::sync::{Arc, Mutex};

use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;

use central_shell::{CentralShell, OnboardingUiBridge, SettingsUiBridge};

fn found(window: &CentralShell, code: &str) -> Vec<ElementHandle> {
    ElementHandle::find_by_accessible_label(window, code).collect()
}

fn one(window: &CentralShell, code: &str) -> ElementHandle {
    let all = found(window, code);
    assert_eq!(all.len(), 1, "expected one element labelled {code}");
    all.into_iter().next().unwrap()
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

/// Create a vault through the screens: welcome → key → key saved → vault open.
pub fn shl_set_010_001_create_vault_through_the_screens() {
    let dir = tempfile::tempdir().unwrap();
    let data_dir = dir.path().to_path_buf();
    run(move |window| async move {
        central_shell::wire_onboarding(&window, data_dir.clone(), Arc::new(Mutex::new(None)));
        let bridge = window.global::<OnboardingUiBridge>();
        assert!(bridge.get_onboarding_open());
        assert_eq!(bridge.get_step(), "welcome");
        one(&window, "SHL.SET.010.001.DSK");

        one(&window, "SHL.ONB.010.201.DSK")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(bridge.get_step(), "phrase");
        one(&window, "SHL.SET.020.001.DSK");
        let phrase = bridge.get_pending_phrase().to_string();
        let words = phrase.split_whitespace().count();
        assert_eq!(
            words,
            central_shell::VAULT_KEY_WORDS,
            "the vault key is 12 words"
        );
        assert_eq!(slint::Model::row_count(&bridge.get_phrase_words()), words);

        // The words stay hidden until Show key.
        assert_eq!(
            one(&window, "SHL.ONB.010.201.DSK-phrase")
                .accessible_value()
                .unwrap_or_default(),
            "hidden"
        );
        one(&window, "SHL.SET.020.001.DSK-show")
            .single_click(PointerEventButton::Left)
            .await;
        assert!(bridge.get_key_shown());
        assert_eq!(
            one(&window, "SHL.ONB.010.201.DSK-phrase")
                .accessible_value()
                .unwrap_or_default(),
            phrase
        );

        // Continue stays off until the user says the key is stored.
        let cont = one(&window, "SHL.ONB.010.201.DSK-enter");
        assert_eq!(cont.accessible_enabled(), Some(false));
        cont.single_click(PointerEventButton::Left).await;
        assert_eq!(bridge.get_step(), "phrase");

        one(&window, "SHL.ONB.010.201.DSK-ack")
            .single_click(PointerEventButton::Left)
            .await;
        assert!(bridge.get_phrase_ack());
        one(&window, "SHL.ONB.010.201.DSK-enter")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(bridge.get_step(), "setup");
        one(&window, "SHL.SET.040.001.DSK");

        // The setup screen makes the vault on its own, then the dashboard opens.
        for _ in 0..100 {
            if !bridge.get_onboarding_open() {
                break;
            }
            wait(30).await;
        }
        assert!(!bridge.get_onboarding_open(), "{}", bridge.get_last_error());
        assert!(data_dir.join("vault.sqlite").exists());
        // The key is shown once and then dropped from the UI.
        assert_eq!(bridge.get_pending_phrase(), "");
        assert_eq!(slint::Model::row_count(&bridge.get_phrase_words()), 0);
        assert!(!bridge.get_key_shown());
        assert!(found(&window, "SHL.SET.020.001.DSK").is_empty());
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

/// Open with a key: one box per word, a pasted key fills the boxes, Back returns.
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
        assert_eq!(
            found(&window, "SHL.ONB.010.202.DSK-input").len(),
            central_shell::VAULT_KEY_WORDS
        );
        assert_eq!(
            one(&window, "SHL.ONB.010.202.DSK-restore").accessible_enabled(),
            Some(false)
        );

        // Pasting the whole key into the first box spreads it across the boxes.
        bridge.invoke_restore_cell_edited(0, "river lantern copper meadow".into());
        assert_eq!(bridge.get_restore_words(), "river lantern copper meadow");
        let cells = bridge.get_restore_cells();
        assert_eq!(slint::Model::row_data(&cells, 3).unwrap(), "meadow");
        assert_eq!(
            slint::Model::row_count(&cells),
            central_shell::VAULT_KEY_WORDS
        );
        // Typing one word changes just that box.
        bridge.invoke_restore_cell_edited(1, "harbor".into());
        assert_eq!(bridge.get_restore_words(), "river harbor copper meadow");
        assert_eq!(
            one(&window, "SHL.ONB.010.202.DSK-restore").accessible_enabled(),
            Some(true)
        );

        // A wrong key keeps the screen open with an error.
        one(&window, "SHL.ONB.010.202.DSK-restore")
            .single_click(PointerEventButton::Left)
            .await;
        assert!(bridge.get_onboarding_open());
        assert_ne!(bridge.get_last_error(), "");

        one(&window, "SHL.SET.050.001.DSK-back")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(bridge.get_step(), "welcome");
        assert_eq!(bridge.get_last_error(), "");
    });
}

/// The unlock screen shows only while the optional app lock holds the app.
pub fn shl_set_060_001_unlock_screen_follows_the_lock() {
    run(|window| async move {
        let settings = window.global::<SettingsUiBridge>();
        assert!(found(&window, "SHL.SET.060.001.DSK").is_empty());
        settings.set_pin_locked(true);
        one(&window, "SHL.SET.060.001.DSK");
        one(&window, "SHL.SET.250.303.DSK-lock-input");
        assert_eq!(
            one(&window, "SHL.SET.250.303.DSK-lock-unlock").accessible_enabled(),
            Some(false)
        );
        settings.set_pin_draft("4242".into());
        assert_eq!(
            one(&window, "SHL.SET.250.303.DSK-lock-unlock").accessible_enabled(),
            Some(true)
        );
        settings.set_pin_locked(false);
        assert!(found(&window, "SHL.SET.060.001.DSK").is_empty());
    });
}
