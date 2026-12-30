//! Text fields must keep every character, including after a vault snapshot refresh.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use central_shell::{
    bind_snapshot_to_slint, spawn_backend_bridge_actor, wire_ui_callbacks_to_bridge, CentralShell,
};
use db_core::VaultManager;
use i_slint_backend_testing::ElementHandle;
use slint::platform::{Key, PointerEventButton, WindowEvent};
use slint::{ComponentHandle, Model, SharedString};
use ui_bridge::{create_ui_bridge_channels, UiIntent};

fn press(window: &CentralShell, text: &str) {
    let text = SharedString::from(text);
    window
        .window()
        .dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    window
        .window()
        .dispatch_event(WindowEvent::KeyReleased { text });
}

fn select_all(window: &CentralShell) {
    let control: SharedString = Key::Control.into();
    window.window().dispatch_event(WindowEvent::KeyPressed {
        text: control.clone(),
    });
    let a = SharedString::from("a");
    window
        .window()
        .dispatch_event(WindowEvent::KeyPressed { text: a.clone() });
    window
        .window()
        .dispatch_event(WindowEvent::KeyReleased { text: a });
    window
        .window()
        .dispatch_event(WindowEvent::KeyReleased { text: control });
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

fn find_one(window: &CentralShell, id: &str) -> Result<ElementHandle, String> {
    let found: Vec<_> = ElementHandle::find_by_element_id(window, id).collect();
    if found.len() != 1 {
        return Err(format!("expected one {id}, found {}", found.len()));
    }
    found
        .into_iter()
        .next()
        .ok_or_else(|| format!("missing {id}"))
}

/// Poll until the text holds `want`. A save and its snapshot refresh can take
/// well over ten seconds in a debug build on a busy machine.
async fn wait_for_text(want: &str, read: impl Fn() -> String) -> Result<(), String> {
    let started = std::time::Instant::now();
    loop {
        let seen = read();
        if seen.contains(want) {
            return Ok(());
        }
        if started.elapsed() > Duration::from_secs(60) {
            return Err(seen);
        }
        wait_ms(Duration::from_millis(100)).await;
    }
}

async fn type_two_and_expect(
    window: &CentralShell,
    input: &ElementHandle,
    first: &str,
    second: &str,
    read: impl Fn() -> String,
) -> Result<(), String> {
    input.single_click(PointerEventButton::Left).await;
    select_all(window);
    press(window, first);
    wait_for_text(first, &read)
        .await
        .map_err(|seen| format!("first character {first:?} was not stored, saw {seen:?}"))?;
    // Let the snapshot refresh land before typing again.
    wait_ms(Duration::from_millis(400)).await;
    press(window, second);
    let expected = format!("{first}{second}");
    wait_for_text(&expected, &read).await.map_err(|seen| {
        format!("expected {expected:?} to stick after the snapshot refresh, saw {seen:?}")
    })
}

pub fn text_fields_append_past_the_first_character() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    let dir = tempfile::tempdir().expect("temp vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("tokio");
    let (snapshot, ui_handle) = runtime.block_on(async {
        let (mut ui_handle, backend_handle) = create_ui_bridge_channels(32);
        let _initial = spawn_backend_bridge_actor(
            std::sync::Arc::new(std::sync::Mutex::new(vault)),
            backend_handle,
        );
        ui_handle
            .intent_tx
            .send(UiIntent::CreateObject {
                type_key: "task".to_string(),
                title: "T".to_string(),
                initial_status: Some("Backlog".to_string()),
            })
            .await
            .expect("create object");
        let created = ui_handle.snapshot_rx.recv().await.expect("create snapshot");
        (created, ui_handle)
    });

    let failure = Rc::new(RefCell::new(String::new()));
    let failure_slot = failure.clone();
    let _runtime_guard = runtime.enter();

    slint::spawn_local(async move {
        let outcome: Result<(), String> = async {
            let window = CentralShell::new().map_err(|err| err.to_string())?;
            bind_snapshot_to_slint(&window, &snapshot);
            wire_ui_callbacks_to_bridge(&window, ui_handle);
            window.show().map_err(|err| err.to_string())?;
            window
                .window()
                .set_size(slint::LogicalSize::new(1680.0, 1600.0));
            let bridge = window.global::<central_shell::CentralUiBridge>();

            let query = find_one(&window, "CvsQueryViews::query-title-input")?;
            type_two_and_expect(&window, &query, "H", "i", || {
                bridge
                    .get_query_objects()
                    .row_data(0)
                    .map(|row| row.title.to_string())
                    .unwrap_or_default()
            })
            .await?;

            let object_id = bridge
                .get_query_objects()
                .row_data(0)
                .ok_or_else(|| "query row missing after title edit".to_string())?
                .id
                .to_string();
            bridge.invoke_open_object(object_id.into());
            let mut opened = false;
            for _ in 0..600 {
                if bridge.get_active_view_mode().as_str() == "object_editor" {
                    opened = true;
                    break;
                }
                wait_ms(Duration::from_millis(100)).await;
            }
            if !opened {
                return Err(format!(
                    "object editor did not open, mode is {}",
                    bridge.get_active_view_mode()
                ));
            }

            let title = find_one(&window, "ObjectPageEditor::object-title-input")?;
            type_two_and_expect(&window, &title, "O", "k", || {
                bridge.get_active_object().title.to_string()
            })
            .await?;

            let block = find_one(&window, "ObjectPageEditor::block-text-input")?;
            block.single_click(PointerEventButton::Left).await;
            let read_block = || {
                bridge
                    .get_active_object_blocks()
                    .row_data(0)
                    .map(|block| block.text.to_string())
                    .unwrap_or_default()
            };
            press(&window, "Y");
            wait_for_text("Y", read_block)
                .await
                .map_err(|seen| format!("block text stayed {seen:?}"))?;
            wait_ms(Duration::from_millis(400)).await;
            press(&window, "o");
            wait_for_text("Yo", read_block)
                .await
                .map_err(|seen| format!("block text stayed {seen:?}"))?;

            bridge.set_new_space_modal_open(true);
            let space_name = find_one(&window, "CentralShell::new-space-name-input")?;
            space_name.single_click(PointerEventButton::Left).await;
            press(&window, "N");
            press(&window, "o");
            if bridge.get_new_space_name().as_str() != "No" {
                return Err(format!(
                    "new space name stayed {:?}",
                    bridge.get_new_space_name()
                ));
            }
            Ok(())
        }
        .await;

        if let Err(message) = outcome {
            *failure_slot.borrow_mut() = message;
        }
        let _ = slint::quit_event_loop();
    })
    .expect("spawn shell test");

    slint::run_event_loop().expect("event loop");
    assert!(failure.borrow().is_empty(), "{}", failure.borrow());
}
