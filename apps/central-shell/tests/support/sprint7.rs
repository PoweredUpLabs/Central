//! Shared harness for Sprint 7 CVS.SCM and CVS.SHR shell tests.
//! Each Dewey ID lives in its own integration-test binary so the Slint
//! testing backend is initialized once per process.

#![allow(dead_code, unused_imports)]

use std::cell::RefCell;
use std::future::Future;
use std::rc::Rc;
use std::time::Duration;

use central_shell::{
    bind_snapshot_to_slint, spawn_backend_bridge_actor, wire_ui_callbacks_to_bridge,
    CentralWin11Shell,
};
use db_core::{ObjectType, VaultManager};
use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::{ComponentHandle, Model};
use ui_bridge::{create_ui_bridge_channels, UiBridgeHandle, UiIntent, UiViewportSnapshot};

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

/// Personal vault shares one task outbound to Studio and receives one note from Field.
pub fn seed_ucan_shares(vault: &mut VaultManager) {
    let studio = vault.create_space("Studio", false).expect("studio space");
    let field = vault.create_space("Field", true).expect("field space");
    let outbound = vault
        .create_object(
            "space-personal-vault",
            ObjectType::Task,
            "Outbound Brief",
            None,
        )
        .expect("outbound object");
    vault
        .create_share_grant(&outbound.id, &studio.space_id)
        .expect("outbound grant");
    let inbound = vault
        .create_object(&field.space_id, ObjectType::Note, "Inbound Note", None)
        .expect("inbound object");
    vault
        .create_share_grant(&inbound.id, "space-personal-vault")
        .expect("inbound grant");
}

pub fn push_intents(boot: &mut ShellBoot, intents: Vec<UiIntent>) {
    let runtime = &boot.runtime;
    let ui_handle = &mut boot.ui_handle;
    let snapshot = runtime.block_on(async {
        let mut latest = None;
        for intent in intents {
            ui_handle
                .intent_tx
                .send(intent)
                .await
                .expect("send sprint 7 intent");
            latest = Some(
                ui_handle
                    .snapshot_rx
                    .recv()
                    .await
                    .expect("sprint 7 snapshot"),
            );
        }
        latest
    });
    if let Some(snapshot) = snapshot {
        boot.snapshot = snapshot;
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
    for _ in 0..80 {
        if check() {
            return true;
        }
        wait_ms(Duration::from_millis(50)).await;
    }
    false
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

pub fn drive_shell<F, Fut>(
    boot: ShellBoot,
    prepare: impl FnOnce(&CentralWin11Shell) + 'static,
    body: F,
) where
    F: FnOnce(CentralWin11Shell) -> Fut + 'static,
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
            let window = CentralWin11Shell::new().map_err(|err| err.to_string())?;
            bind_snapshot_to_slint(&window, &snapshot);
            wire_ui_callbacks_to_bridge(&window, ui_handle);
            prepare(&window);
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

pub fn open_schema(window: &CentralWin11Shell) {
    window
        .global::<central_shell::CentralUiBridge>()
        .set_schema_panel_open(true);
}

pub fn show_share_dashboard(window: &CentralWin11Shell) {
    window
        .global::<central_shell::CentralUiBridge>()
        .set_active_view_tab("shared_data".into());
}
