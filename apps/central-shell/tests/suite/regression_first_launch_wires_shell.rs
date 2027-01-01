//! Dewey: `SHL.ONB.010.201.DSK` — after first-run vault creation the whole main
//! window works straight away. Before the fix only Settings was wired, so every
//! other button and list stayed dead until Central was restarted.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use central_shell::{needs_onboarding, wire_onboarding, CentralShell};
use slint::{ComponentHandle, Model};

async fn wait_ms(duration: Duration) {
    let done = Rc::new(std::cell::Cell::new(false));
    let waker_slot: Rc<RefCell<Option<std::task::Waker>>> = Rc::new(RefCell::new(None));
    {
        let done = done.clone();
        let waker_slot = waker_slot.clone();
        slint::Timer::single_shot(duration, move || {
            done.set(true);
            if let Some(waker) = waker_slot.borrow_mut().take() {
                waker.wake();
            }
        });
    }
    std::future::poll_fn(move |cx| {
        if done.get() {
            std::task::Poll::Ready(())
        } else {
            *waker_slot.borrow_mut() = Some(cx.waker().clone());
            std::task::Poll::Pending
        }
    })
    .await;
}

/// Dewey: `SHL.ONB.010.201` (regression) — first launch works without a restart.
pub fn regression_first_launch_wires_shell_without_restart() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("temp data dir");
    assert!(needs_onboarding(dir.path()));

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("tokio");
    let _runtime_guard = runtime.enter();

    let data_dir = dir.path().join("vault");
    let folder = dir.path().join("picked");
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();
    slint::spawn_local(async move {
        let outcome: Result<(), String> = async {
            let window = CentralShell::new().map_err(|err| err.to_string())?;
            // Exactly what main.rs does on an empty data dir.
            wire_onboarding(&window, data_dir, Arc::new(Mutex::new(None)));
            window.show().map_err(|err| err.to_string())?;
            let onboarding = window.global::<central_shell::OnboardingUiBridge>();
            let bridge = window.global::<central_shell::CentralUiBridge>();
            if !onboarding.get_onboarding_open() {
                return Err("onboarding should be open on an empty data dir".into());
            }
            if bridge.get_spaces().row_count() != 0 {
                return Err("main window has spaces before any vault exists".into());
            }

            // The vault entry steps for "Just me", as the buttons call them.
            onboarding.invoke_start_new();
            onboarding.set_space_row(0);
            onboarding.invoke_step_next();
            onboarding.invoke_step_skip();
            onboarding.invoke_step_next();
            onboarding.invoke_step_next();
            onboarding.set_vault_name("Home".into());
            onboarding.invoke_step_next();
            onboarding.set_folder_path(folder.display().to_string().into());
            onboarding.invoke_step_next();
            onboarding.invoke_step_next();
            onboarding.set_phrase_ack(true);
            onboarding.invoke_step_next();
            if onboarding.get_step() != "setup" {
                return Err(format!("entry stopped at {}", onboarding.get_step()));
            }
            onboarding.invoke_confirm_phrase();
            let err = onboarding.get_last_error().to_string();
            if !err.is_empty() {
                return Err(format!("create vault failed: {err}"));
            }
            if onboarding.get_step() != "vault-ready" {
                return Err("\"Vault is ready\" should follow confirming the phrase".into());
            }
            // The main window has live vault data without a restart.
            if bridge.get_spaces().row_count() == 0 {
                return Err("spaces list is empty after first-run create".into());
            }
            if bridge.get_object_types().row_count() == 0 {
                return Err("types list is empty after first-run create".into());
            }

            // And its buttons reach the vault: create a task through the shell.
            bridge.invoke_create_object("task".into(), "First task".into(), "".into());
            for _ in 0..60 {
                if bridge.get_active_object().title.as_str() == "First task" {
                    return Ok(());
                }
                wait_ms(Duration::from_millis(50)).await;
            }
            Err(format!(
                "create object never reached the vault (active object {:?})",
                bridge.get_active_object().title
            ))
        }
        .await;
        if let Err(err) = outcome {
            *slot.borrow_mut() = err;
        }
        let _ = slint::quit_event_loop();
    })
    .expect("spawn first launch check");
    slint::run_event_loop().expect("event loop");
    let message = failure.borrow().clone();
    assert!(message.is_empty(), "{message}");
}
