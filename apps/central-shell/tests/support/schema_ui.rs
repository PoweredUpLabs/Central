//! Shared harness for Sprint 44 schema UI tests.

#![allow(dead_code)]

use std::cell::RefCell;
use std::future::Future;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use central_shell::{wire_schema_ui, CentralShell};
use db_core::VaultManager;
use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;

pub const SPACE: &str = "space-personal-vault";

pub fn drive_schema_ui<F, Fut>(vault: Arc<Mutex<VaultManager>>, body: F)
where
    F: FnOnce(CentralShell) -> Fut + 'static,
    Fut: Future<Output = Result<(), String>> + 'static,
{
    let failure = Rc::new(RefCell::new(String::new()));
    let failure_slot = failure.clone();
    slint::spawn_local(async move {
        let outcome: Result<(), String> = async {
            let window = CentralShell::new().map_err(|err| err.to_string())?;
            wire_schema_ui(&window, vault);
            // The Dewey probes are off in normal runs (CVS.SCM.230.*); the schema
            // harness drives them directly, so turn them on here.
            window
                .global::<central_shell::SchemaUiBridge>()
                .set_harness_probes(true);
            // Keep content model closed by default so Dewey probe controls on
            // SchemaWorkspace stay clickable (overlays steal hit-testing).
            window
                .global::<central_shell::SchemaUiBridge>()
                .set_content_model_open(false);
            window.show().map_err(|err| err.to_string())?;
            window
                .window()
                .set_size(slint::LogicalSize::new(1500.0, 1300.0));
            wait_ms(Duration::from_millis(80)).await;
            body(window).await
        }
        .await;
        if let Err(err) = outcome {
            *failure_slot.borrow_mut() = err;
        }
        slint::quit_event_loop().expect("quit event loop");
    })
    .expect("spawn schema ui test");

    slint::run_event_loop().expect("run event loop");
    let message = failure.borrow().clone();
    if !message.is_empty() {
        panic!("{message}");
    }
}

pub fn find_label(window: &CentralShell, label: &str) -> Result<ElementHandle, String> {
    let found: Vec<_> = dewey_find(window, label).into_iter().collect();
    if found.len() != 1 {
        return Err(format!("expected one {label}, found {}", found.len()));
    }
    found
        .into_iter()
        .next()
        .ok_or_else(|| format!("missing {label}"))
}

pub async fn click_label(window: &CentralShell, label: &str) -> Result<(), String> {
    let handle = find_label(window, label)?;
    let size = handle.size();
    if size.width < 1.0 || size.height < 1.0 {
        // Tiny probe controls are still clickable for Dewey harnesses.
    }
    handle.single_click(PointerEventButton::Left).await;
    Ok(())
}

pub fn accessible_value(window: &CentralShell, label: &str) -> Result<String, String> {
    Ok(find_label(window, label)?
        .accessible_value()
        .unwrap_or_default()
        .to_string())
}

pub async fn wait_ms(duration: Duration) {
    enum TimerState {
        Starting,
        Waiting(std::task::Waker),
        Done,
    }

    let state = Rc::new(RefCell::new(TimerState::Starting));
    std::future::poll_fn(move |context| {
        let mut current = state.borrow_mut();
        match *current {
            TimerState::Done => std::task::Poll::Ready(()),
            TimerState::Waiting(_) => std::task::Poll::Pending,
            TimerState::Starting => {
                *current = TimerState::Waiting(context.waker().clone());
                drop(current);
                let state = state.clone();
                slint::Timer::single_shot(duration, move || {
                    let mut current = state.borrow_mut();
                    if let TimerState::Waiting(waker) = &*current {
                        waker.wake_by_ref();
                    }
                    *current = TimerState::Done;
                });
                std::task::Poll::Pending
            }
        }
    })
    .await;
}

/// CNTRL-T-024: `CODE`, `CODE@value`, `CODE@prefix*`, `CODE@!value` and `CODE#role`.
#[allow(dead_code)]
fn dewey_find(
    window: &impl slint::ComponentHandle,
    key: &str,
) -> Vec<i_slint_backend_testing::ElementHandle> {
    let (rest, role) = match key.split_once('#') {
        Some((rest, role)) => (rest, Some(role.to_ascii_lowercase())),
        None => (key, None),
    };
    let (code, value) = match rest.split_once('@') {
        Some((code, value)) => (code, Some(value)),
        None => (rest, None),
    };
    i_slint_backend_testing::ElementHandle::find_by_accessible_label(window, code)
        .filter(|e| match &role {
            Some(role) => e
                .accessible_role()
                .map(|r| format!("{r:?}").to_ascii_lowercase() == *role)
                .unwrap_or(false),
            None => true,
        })
        .filter(|e| match value {
            Some(want) => {
                let (negate, want) = match want.strip_prefix('!') {
                    Some(rest) => (true, rest),
                    None => (false, want),
                };
                let have = e.accessible_value().unwrap_or_default();
                let hit = match want.strip_suffix('*') {
                    Some(prefix) => have.starts_with(prefix),
                    None => have.as_str() == want,
                };
                hit != negate
            }
            None => true,
        })
        .collect()
}
