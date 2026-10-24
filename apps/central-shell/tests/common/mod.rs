#![allow(dead_code)]

use central_shell::CentralWin11Shell;
use i_slint_backend_testing::ElementHandle;
use slint::platform::{PointerEventButton, WindowEvent};
use slint::{ComponentHandle, SharedString};

pub fn open_marketplace() -> CentralWin11Shell {
    let window = CentralWin11Shell::new().expect("shell window");
    let bridge = window.global::<central_shell::CentralUiBridge>();
    bridge.set_extension_library_open(true);
    window.show().expect("show shell");
    window
        .window()
        .set_size(slint::LogicalSize::new(1680.0, 960.0));
    window
}

pub fn press(window: &CentralWin11Shell, text: &str) {
    let text = SharedString::from(text);
    window
        .window()
        .dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    window
        .window()
        .dispatch_event(WindowEvent::KeyReleased { text });
}

pub fn label_count(window: &CentralWin11Shell, label: &str) -> usize {
    ElementHandle::find_by_accessible_label(window, label).count()
}

pub fn label_value(window: &CentralWin11Shell, label: &str) -> String {
    let found: Vec<_> = ElementHandle::find_by_accessible_label(window, label).collect();
    assert_eq!(found.len(), 1, "accessible-label {label}");
    found[0]
        .accessible_value()
        .map(|value| value.to_string())
        .unwrap_or_default()
}

pub fn label_size(window: &CentralWin11Shell, label: &str) -> slint::LogicalSize {
    let found: Vec<_> = ElementHandle::find_by_accessible_label(window, label).collect();
    assert_eq!(found.len(), 1, "accessible-label {label}");
    found[0].size()
}

pub async fn click_label(window: &CentralWin11Shell, label: &str) {
    let found: Vec<_> = ElementHandle::find_by_accessible_label(window, label).collect();
    assert_eq!(found.len(), 1, "accessible-label {label}");
    found[0].single_click(PointerEventButton::Left).await;
}
