//! Shared harness for Sprint 28 shell tests.
//! Each Dewey ID lives in its own integration-test binary.

#![allow(dead_code)]

use std::cell::RefCell;
use std::future::Future;
use std::rc::Rc;
use std::time::Duration;

use central_shell::CentralWin11Shell;
use db_core::QueryCapability;
use i_slint_backend_testing::ElementHandle;
use slint::ComponentHandle;

pub const SPACE: &str = "space-personal-vault";

pub fn owner() -> QueryCapability {
    QueryCapability::owner()
}

pub fn drive<F, Fut>(body: F)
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
                .global::<central_shell::Sprint28Bridge>()
                .set_open(true);
            window.show().map_err(|err| err.to_string())?;
            window
                .window()
                .set_size(slint::LogicalSize::new(1680.0, 1400.0));
            wait_ms(Duration::from_millis(40)).await;
            body(window).await
        }
        .await;
        if let Err(err) = outcome {
            *failure_slot.borrow_mut() = err;
        }
        slint::quit_event_loop().expect("quit event loop");
    })
    .expect("spawn sprint 28 test");

    slint::run_event_loop().expect("run event loop");
    let message = failure.borrow().clone();
    if !message.is_empty() {
        panic!("{message}");
    }
}

pub fn expect_label(window: &CentralWin11Shell, label: &str, summary: &str) -> Result<(), String> {
    let found: Vec<_> = ElementHandle::find_by_accessible_label(window, label).collect();
    if found.len() != 1 {
        return Err(format!("expected one {label}, found {}", found.len()));
    }
    let handle = &found[0];
    let size = handle.size();
    if size.width <= 20.0 || size.height <= 20.0 {
        return Err(format!(
            "{label} is not visible ({:.1}×{:.1})",
            size.width, size.height
        ));
    }
    let value = handle.accessible_value().unwrap_or_default().to_string();
    if value != summary {
        return Err(format!("{label} showed {value:?}, expected {summary:?}"));
    }
    Ok(())
}

pub fn show(
    window: &CentralWin11Shell,
    surface: central_shell::Sprint28Surface,
    label: &str,
    summary: &str,
) -> Result<(), String> {
    central_shell::publish_sprint28(window, &surface);
    expect_label(window, label, summary)
}

#[allow(dead_code)]
pub fn tick() {
    std::thread::sleep(Duration::from_millis(40));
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
