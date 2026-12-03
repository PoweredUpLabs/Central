//! Shared harness for sprint 26 writing shell tests.

use std::cell::RefCell;
use std::future::Future;
use std::rc::Rc;
use std::sync::{Mutex, Once};
use std::time::Duration;

use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;

fn lock_slint() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    static INIT: Once = Once::new();
    let guard = LOCK.lock().unwrap_or_else(|poison| poison.into_inner());
    INIT.call_once(|| {
        i_slint_backend_testing::init_integration_test_with_system_time();
    });
    guard
}

pub fn drive<F, Fut>(test: F)
where
    F: FnOnce(central_shell::CentralWin11Shell) -> Fut + 'static,
    Fut: Future<Output = Result<(), String>> + 'static,
{
    // The testing backend provides one event loop per process. Each Dewey
    // test re-executes itself so a later case is not left without a provider.
    let case = std::thread::current()
        .name()
        .unwrap_or("sprint26")
        .to_string();
    match std::env::var("SPRINT26_INNER") {
        Ok(inner) if inner == case => {}
        Ok(inner) => panic!("sprint 26 child {inner} ran as {case}"),
        Err(_) => {
            let output = std::process::Command::new(std::env::current_exe().expect("test exe"))
                .args(["--exact", &case, "--test-threads=1"])
                .env("SPRINT26_INNER", &case)
                .output()
                .expect("re-exec sprint 26 test");
            if !output.status.success() {
                panic!(
                    "{case} failed\n{}{}",
                    String::from_utf8_lossy(&output.stdout),
                    String::from_utf8_lossy(&output.stderr)
                );
            }
            return;
        }
    }

    let _guard = lock_slint();
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();
    slint::spawn_local(async move {
        let outcome = async {
            let window = central_shell::CentralWin11Shell::new().map_err(|err| err.to_string())?;
            window
                .global::<central_shell::Sprint26Bridge>()
                .set_open(true);
            window
                .window()
                .set_size(slint::LogicalSize::new(1680.0, 1400.0));
            window.show().map_err(|err| err.to_string())?;
            wait_ms(Duration::from_millis(40)).await;
            test(window).await
        }
        .await;
        if let Err(err) = outcome {
            *slot.borrow_mut() = err;
        }
        let _ = slint::quit_event_loop();
    })
    .expect("spawn sprint 26 test");
    slint::run_event_loop().expect("run event loop");
    let message = failure.borrow().clone();
    assert!(message.is_empty(), "{message}");
}

pub fn find_label(
    window: &central_shell::CentralWin11Shell,
    label: &str,
) -> Result<ElementHandle, String> {
    let found: Vec<_> = dewey_select(window, label).into_iter().collect();
    if found.len() != 1 {
        return Err(format!("expected one {label}, found {}", found.len()));
    }
    found
        .into_iter()
        .next()
        .ok_or_else(|| format!("missing {label}"))
}

pub async fn click_label(
    window: &central_shell::CentralWin11Shell,
    label: &str,
) -> Result<(), String> {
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

pub fn accessible_value(
    window: &central_shell::CentralWin11Shell,
    label: &str,
) -> Result<String, String> {
    // A row and its action button share the row's code; a bare code reads the row.
    let handle = match find_label(window, label) {
        Err(_) if !label.contains(['@', '#']) => find_label(window, &format!("{label}#text"))?,
        found => found?,
    };
    Ok(handle.accessible_value().unwrap_or_default().to_string())
}

pub fn escape_text(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace('\n', "\\n")
        .replace('\t', "\\t")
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

include!("dewey_select.rs");
