//! Sprint 23 shell harness. Dewey controls are addressed by their full accessible label.

#![allow(dead_code)]

use std::cell::RefCell;
use std::rc::Rc;

use central_shell::CentralWin11Shell;
use db_core::VaultManager;
use i_slint_backend_testing::ElementHandle;
use slint::platform::{Key, PointerEventButton, WindowEvent};
use slint::{ComponentHandle, SharedString};

use super::{click_label, press};

pub fn prepare(
    window: &CentralWin11Shell,
    vault: &Rc<RefCell<VaultManager>>,
    space: &str,
    panel: &str,
) {
    window
        .window()
        .set_size(slint::LogicalSize::new(1280.0, 900.0));
    central_shell::wire_sprint23(window, vault.clone(), space.to_string());
    let bridge = window.global::<central_shell::Sprint23Bridge>();
    bridge.set_panel(panel.into());
    bridge.set_open(true);
    central_shell::publish_sprint23(window, &vault.borrow(), space);
}

pub fn select_all(window: &CentralWin11Shell) {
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

pub async fn replace_text(window: &CentralWin11Shell, label: &str, text: &str) {
    click_label(window, label).await;
    select_all(window);
    for ch in text.chars() {
        press(window, &ch.to_string());
    }
}

pub async fn click_value(window: &CentralWin11Shell, label: &str, value: &str) {
    let found: Vec<_> = ElementHandle::find_by_accessible_label(window, label)
        .filter(|element| element.accessible_value().as_deref() == Some(value))
        .collect();
    assert_eq!(found.len(), 1, "accessible-label {label} value {value}");
    found[0].single_click(PointerEventButton::Left).await;
}
