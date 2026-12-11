//! Shared harness for Sprint 57 template + object chrome tests.

#![allow(dead_code)]

use std::cell::RefCell;
use std::future::Future;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use central_shell::{wire_templates_vault, CentralShell, Sprint15Chrome, TemplatesUiBridge};
use db_core::{Cover, VaultManager};
use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::{ComponentHandle, SharedString};
use ui_bridge::{chrome_digest, TemplateIntent};

pub const SPACE: &str = "space-personal-vault";

pub fn drive_templates_ui<F, Fut>(vault: Arc<Mutex<VaultManager>>, body: F)
where
    F: FnOnce(CentralShell) -> Fut + 'static,
    Fut: Future<Output = Result<(), String>> + 'static,
{
    let failure = Rc::new(RefCell::new(String::new()));
    let failure_slot = failure.clone();
    slint::spawn_local(async move {
        let outcome: Result<(), String> = async {
            let window = CentralShell::new().map_err(|err| err.to_string())?;
            wire_templates_vault(&window, vault.clone());
            wire_header_chrome(&window, vault);
            window.global::<Sprint15Chrome>().set_open(true);
            window.show().map_err(|err| err.to_string())?;
            window
                .window()
                .set_size(slint::LogicalSize::new(1400.0, 1200.0));
            wait_ms(Duration::from_millis(60)).await;
            // Body owns the window; dropping it must release vault Arc clones in callbacks.
            let result = body(window).await;
            result
        }
        .await;
        if let Err(err) = outcome {
            *failure_slot.borrow_mut() = err;
        }
        slint::quit_event_loop().expect("quit event loop");
    })
    .expect("spawn templates ui test");

    slint::run_event_loop().expect("run event loop");
    let message = failure.borrow().clone();
    if !message.is_empty() {
        panic!("{message}");
    }
}

fn wire_header_chrome(window: &CentralShell, vault: Arc<Mutex<VaultManager>>) {
    let weak = window.as_weak();
    window
        .global::<Sprint15Chrome>()
        .on_apply_header_chrome(move || {
            let Some(win) = weak.upgrade() else { return };
            let chrome = win.global::<Sprint15Chrome>();
            let templates = win.global::<TemplatesUiBridge>();
            let object_id = templates.get_chrome_object_id().to_string();
            if object_id.is_empty() {
                return;
            }
            let icon = chrome.get_icon_draft().to_string();
            let description = chrome.get_description_draft().to_string();
            let cover_source = chrome.get_cover_draft().to_string();
            let focal = chrome.get_focal_draft().to_string();
            let (focal_x, focal_y) = Cover::parse_focal(&focal);
            let cover = if cover_source.is_empty() {
                None
            } else {
                Some(Cover {
                    source: cover_source,
                    focal_x,
                    focal_y,
                })
            };
            let full_width = chrome.get_full_width_draft();
            let vault = vault.lock().expect("vault");
            match vault.apply_chrome_fields(
                &object_id,
                if icon.is_empty() {
                    None
                } else {
                    Some(icon.clone())
                },
                cover,
                if description.is_empty() {
                    None
                } else {
                    Some(description.clone())
                },
                full_width,
            ) {
                Ok(fields) => {
                    templates.set_chrome_icon(SharedString::from(fields.icon.as_str()));
                    templates
                        .set_chrome_description(SharedString::from(fields.description.as_str()));
                    templates.set_chrome_cover(SharedString::from(fields.cover_source.as_str()));
                    templates.set_chrome_focal(SharedString::from(format!(
                        "{:.2},{:.2}",
                        fields.focal_x, fields.focal_y
                    )));
                    templates.set_chrome_full_width(fields.full_width);
                    templates.set_chrome_digest(SharedString::from(chrome_digest(&fields)));
                    templates.set_last_result(SharedString::from(chrome_digest(&fields)));
                    let _ = TemplateIntent::ApplyChrome {
                        object_id,
                        icon: None,
                        cover: None,
                        description: None,
                        full_width,
                    };
                }
                Err(err) => {
                    templates.set_last_error(SharedString::from(err.to_string()));
                }
            }
        });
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
    find_label(window, label)?
        .single_click(PointerEventButton::Left)
        .await;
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

pub fn templates(window: &CentralShell) -> TemplatesUiBridge<'_> {
    window.global::<TemplatesUiBridge>()
}

pub fn set_shared(window: &CentralShell, type_key: &str) {
    let bridge = templates(window);
    bridge.set_space_id(SharedString::from(SPACE));
    bridge.set_type_key(SharedString::from(type_key));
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
