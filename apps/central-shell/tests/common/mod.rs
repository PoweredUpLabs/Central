//! Shared harness for shell integration tests.
//! Sprint 4 space-rail tests and the Extension Library tests each use a subset.
#![allow(dead_code)]

use central_shell::CentralWin11Shell;
use i_slint_backend_testing::ElementHandle;
use slint::platform::{PointerEventButton, WindowEvent};
use slint::{ComponentHandle, SharedString};
use std::future::Future;

pub const SPACE: &str = "space-personal-vault";

struct QuitGuard;

impl Drop for QuitGuard {
    fn drop(&mut self) {
        let _ = slint::quit_event_loop();
    }
}

pub fn run_shell<Fut>(f: impl FnOnce(CentralWin11Shell) -> Fut + 'static)
where
    Fut: Future<Output = ()> + 'static,
{
    i_slint_backend_testing::init_integration_test_with_system_time();
    slint::spawn_local(async move {
        let _quit = QuitGuard;
        let window = CentralWin11Shell::new().expect("shell window");
        window
            .window()
            .set_size(slint::LogicalSize::new(1680.0, 2200.0));
        window.show().unwrap();
        f(window).await;
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}

pub fn personal_vault() -> (tempfile::TempDir, db_core::VaultManager) {
    let dir = tempfile::tempdir().expect("temp vault dir");
    let vault = db_core::VaultManager::init_or_load(dir.path()).expect("vault");
    (dir, vault)
}

pub fn reload(vault: &db_core::VaultManager) -> ui_bridge::UiViewportSnapshot {
    ui_bridge::UiViewportSnapshot::from_vault(vault, SPACE)
}

pub fn apply(
    vault: &mut db_core::VaultManager,
    intent: &ui_bridge::UiIntent,
) -> ui_bridge::UiViewportSnapshot {
    let mut snapshot = reload(vault);
    snapshot.apply_intent_with_vault(vault, intent);
    snapshot
}

pub fn bind(window: &CentralWin11Shell, snapshot: &ui_bridge::UiViewportSnapshot) {
    central_shell::bind_snapshot_to_slint(window, snapshot);
}

pub fn labeled(window: &CentralWin11Shell, label: &str) -> Vec<ElementHandle> {
    ElementHandle::find_by_accessible_label(window, label).collect()
}

pub fn by_id(window: &CentralWin11Shell, id: &str) -> Vec<ElementHandle> {
    ElementHandle::find_by_element_id(window, id).collect()
}

pub fn accessible_text(value: Option<SharedString>) -> String {
    value.map(|text| text.to_string()).unwrap_or_default()
}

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
