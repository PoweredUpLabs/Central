//! Shared harness for Sprint 16 shell tests.
//! Each Dewey ID lives in its own integration-test binary.

#![allow(dead_code)]

use std::cell::RefCell;
use std::future::Future;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use central_shell::{wire_sprint16, CentralWin11Shell};
use db_core::VaultManager;
use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;

pub fn drive_sprint16<F, Fut>(vault: Arc<Mutex<VaultManager>>, body: F)
where
    F: FnOnce(CentralWin11Shell) -> Fut + 'static,
    Fut: Future<Output = Result<(), String>> + 'static,
{
    let failure = Rc::new(RefCell::new(String::new()));
    let failure_slot = failure.clone();
    slint::spawn_local(async move {
        let outcome: Result<(), String> = async {
            let window = CentralWin11Shell::new().map_err(|err| err.to_string())?;
            window
                .global::<central_shell::Sprint16Bridge>()
                .set_open(true);
            wire_sprint16(&window, vault);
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
    .expect("spawn sprint 16 test");

    slint::run_event_loop().expect("run event loop");
    let message = failure.borrow().clone();
    if !message.is_empty() {
        panic!("{message}");
    }
}

pub fn find_label(window: &CentralWin11Shell, label: &str) -> Result<ElementHandle, String> {
    let found: Vec<_> = ElementHandle::find_by_accessible_label(window, label).collect();
    if found.len() != 1 {
        return Err(format!("expected one {label}, found {}", found.len()));
    }
    found
        .into_iter()
        .next()
        .ok_or_else(|| format!("missing {label}"))
}

pub async fn click_label(window: &CentralWin11Shell, label: &str) -> Result<(), String> {
    let handle = find_label(window, label)?;
    let size = handle.size();
    if size.width < 8.0 || size.height < 8.0 {
        return Err(format!(
            "{label} is not clickable ({:.1}×{:.1})",
            size.width, size.height
        ));
    }
    handle.single_click(PointerEventButton::Left).await;
    Ok(())
}

pub fn accessible_value(window: &CentralWin11Shell, label: &str) -> Result<String, String> {
    Ok(find_label(window, label)?
        .accessible_value()
        .unwrap_or_default()
        .to_string())
}

pub fn field<'a>(summary: &'a str, prefix: &str) -> &'a str {
    summary
        .split('|')
        .find(|part| part.starts_with(prefix))
        .unwrap_or("")
}

async fn wait_ms(duration: Duration) {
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
