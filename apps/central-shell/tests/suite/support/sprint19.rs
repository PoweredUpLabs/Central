//! Shell harness for sprint 19. One Dewey ID per integration-test binary.
#![allow(dead_code)]

use std::cell::RefCell;
use std::future::Future;
use std::rc::Rc;
use std::time::Duration;

use central_shell::{
    bind_snapshot_to_slint, spawn_backend_bridge_actor, wire_ui_callbacks_to_bridge, CentralShell,
};
use db_core::VaultManager;
use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;
use ui_bridge::{create_ui_bridge_channels, UiBridgeHandle, UiViewportSnapshot};

pub const SPACE: &str = "space-personal-vault";

pub struct ShellBoot {
    pub dir: tempfile::TempDir,
    pub runtime: tokio::runtime::Runtime,
    pub snapshot: UiViewportSnapshot,
    pub ui_handle: UiBridgeHandle,
}

pub fn boot_vault(prepare: impl FnOnce(&mut VaultManager)) -> ShellBoot {
    let dir = tempfile::tempdir().expect("temp vault");
    let mut vault = VaultManager::init_or_load(dir.path()).expect("vault");
    prepare(&mut vault);
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("tokio");
    let (snapshot, ui_handle) = runtime.block_on(async {
        let (ui_handle, backend_handle) = create_ui_bridge_channels(32);
        let snapshot = spawn_backend_bridge_actor(
            std::sync::Arc::new(std::sync::Mutex::new(vault)),
            backend_handle,
        );
        (snapshot, ui_handle)
    });
    ShellBoot {
        dir,
        runtime,
        snapshot,
        ui_handle,
    }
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

pub async fn wait_until(mut check: impl FnMut() -> bool) -> bool {
    // Up to 60 seconds: after a click the app refreshes everything, and in a debug build
    // that took 14s (a bundle install: 0.1s, adopt 2.9s, refresh 13.9s, 2026-12-30). The
    // slow refresh is a separate problem; this wait only covers it.
    for _ in 0..1200 {
        if check() {
            return true;
        }
        wait_ms(Duration::from_millis(50)).await;
    }
    false
}

pub fn label_count(window: &CentralShell, label: &str) -> usize {
    dewey_select(window, label).len()
}

pub fn find_label(window: &CentralShell, label: &str) -> Result<ElementHandle, String> {
    let found = dewey_select(window, label);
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
    if size.width < 8.0 || size.height < 8.0 {
        return Err(format!(
            "{label} is not clickable ({:.1}×{:.1})",
            size.width, size.height
        ));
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

pub fn drive_shell<F, Fut>(boot: ShellBoot, body: F)
where
    F: FnOnce(CentralShell) -> Fut + 'static,
    Fut: Future<Output = Result<(), String>> + 'static,
{
    let failure = Rc::new(RefCell::new(String::new()));
    let failure_slot = failure.clone();
    let ShellBoot {
        dir: _dir,
        runtime,
        snapshot,
        ui_handle,
    } = boot;
    let _runtime_guard = runtime.enter();

    slint::spawn_local(async move {
        let outcome: Result<(), String> = async {
            let window = CentralShell::new().map_err(|err| err.to_string())?;
            bind_snapshot_to_slint(&window, &snapshot);
            wire_ui_callbacks_to_bridge(&window, ui_handle);
            window.show().map_err(|err| err.to_string())?;
            window
                .window()
                .set_size(slint::LogicalSize::new(1680.0, 1800.0));
            wait_ms(Duration::from_millis(80)).await;
            body(window).await
        }
        .await;
        if let Err(err) = outcome {
            *failure_slot.borrow_mut() = err;
        }
        slint::quit_event_loop().expect("quit event loop");
    })
    .expect("spawn shell test");

    slint::run_event_loop().expect("run event loop");
    let message = failure.borrow().clone();
    if !message.is_empty() {
        panic!("{message}");
    }
}

include!("dewey_select.rs");
