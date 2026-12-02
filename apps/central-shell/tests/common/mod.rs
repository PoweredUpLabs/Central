//! Shared harness for shell integration tests.
//! Sprint 4 space-rail tests, Sprint 13 tool tests, and the Extension Library tests each use a subset.
#![allow(dead_code)]

use std::cell::Cell;
use std::future::Future;
use std::rc::Rc;

use central_shell::CentralWin11Shell;
use i_slint_backend_testing::ElementHandle;
use slint::platform::{PointerEventButton, WindowEvent};
use slint::{ComponentHandle, SharedString};

pub const SPACE: &str = "space-personal-vault";

struct QuitGuard;

impl Drop for QuitGuard {
    fn drop(&mut self) {
        let _ = slint::quit_event_loop();
    }
}

pub fn with_shell<F, Fut>(check: F)
where
    F: FnOnce(CentralWin11Shell) -> Fut + 'static,
    Fut: Future<Output = ()> + 'static,
{
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let finished = Rc::new(Cell::new(false));
    let flag = finished.clone();
    slint::spawn_local(async move {
        let _quit = QuitGuard;
        let window = CentralWin11Shell::new().expect("shell window");
        window.show().expect("show shell");
        central_shell::wire_tol_tools(&window);
        check(window).await;
        flag.set(true);
    })
    .expect("spawn shell test");
    slint::run_event_loop().expect("event loop");
    assert!(finished.get(), "shell test panicked before it finished");
}

pub fn label(window: &CentralWin11Shell, id: &str) -> Vec<ElementHandle> {
    ElementHandle::find_by_accessible_label(window, id).collect()
}

pub fn inside(outer: &ElementHandle, inner: &ElementHandle) -> bool {
    let outer_pos = outer.absolute_position();
    let inner_pos = inner.absolute_position();
    let outer_size = outer.size();
    let inner_size = inner.size();
    inner_pos.x >= outer_pos.x - 1.0
        && inner_pos.y >= outer_pos.y - 1.0
        && inner_pos.x + inner_size.width <= outer_pos.x + outer_size.width + 1.0
        && inner_pos.y + inner_size.height <= outer_pos.y + outer_size.height + 1.0
}

pub fn run_shell<Fut>(f: impl FnOnce(CentralWin11Shell) -> Fut + 'static)
where
    Fut: Future<Output = ()> + 'static,
{
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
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

pub fn show_sprint17(window: &CentralWin11Shell) {
    window
        .window()
        .set_size(slint::LogicalSize::new(1800.0, 1800.0));
    let bridge = window.global::<central_shell::CentralUiBridge>();
    bridge.set_active_view_mode("query_view".into());
    bridge.set_active_view_tab("sprint17".into());
}

pub mod sprint23;

pub async fn click_label(window: &CentralWin11Shell, label: &str) {
    let found: Vec<_> = ElementHandle::find_by_accessible_label(window, label).collect();
    assert_eq!(found.len(), 1, "accessible-label {label}");
    found[0].single_click(PointerEventButton::Left).await;
}
