//! Shared Slint harness for shell integration tests.
//! Each integration test file keeps a single `#[test]` so the Slint testing backend
//! is initialized once in that process.
//!
//! Helpers stay in one module even though each integration binary uses only a subset.
#![allow(dead_code)]

use std::cell::Cell;
use std::future::Future;
use std::rc::Rc;

use i_slint_backend_testing::ElementHandle;
use slint::ComponentHandle;

pub const SPACE: &str = "space-personal-vault";

struct QuitOnDrop;

impl Drop for QuitOnDrop {
    fn drop(&mut self) {
        let _ = slint::quit_event_loop();
    }
}

pub fn with_shell<F, Fut>(check: F)
where
    F: FnOnce(central_shell::CentralWin11Shell) -> Fut + 'static,
    Fut: Future<Output = ()> + 'static,
{
    i_slint_backend_testing::init_integration_test_with_system_time();
    let finished = Rc::new(Cell::new(false));
    let flag = finished.clone();
    slint::spawn_local(async move {
        let _quit = QuitOnDrop;
        let window = central_shell::CentralWin11Shell::new().expect("shell window");
        window.show().expect("show shell");
        central_shell::wire_tol_tools(&window);
        check(window).await;
        flag.set(true);
    })
    .expect("spawn shell test");
    slint::run_event_loop().expect("event loop");
    assert!(finished.get(), "shell test panicked before it finished");
}

pub fn label(window: &central_shell::CentralWin11Shell, id: &str) -> Vec<ElementHandle> {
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

pub fn run_shell<Fut>(f: impl FnOnce(central_shell::CentralWin11Shell) -> Fut + 'static)
where
    Fut: Future<Output = ()> + 'static,
{
    i_slint_backend_testing::init_integration_test_with_system_time();
    slint::spawn_local(async move {
        let _quit = QuitOnDrop;
        let window = central_shell::CentralWin11Shell::new().expect("shell window");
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

pub fn bind(window: &central_shell::CentralWin11Shell, snapshot: &ui_bridge::UiViewportSnapshot) {
    central_shell::bind_snapshot_to_slint(window, snapshot);
}

pub fn labeled(
    window: &central_shell::CentralWin11Shell,
    label: &str,
) -> Vec<i_slint_backend_testing::ElementHandle> {
    i_slint_backend_testing::ElementHandle::find_by_accessible_label(window, label).collect()
}

pub fn by_id(
    window: &central_shell::CentralWin11Shell,
    id: &str,
) -> Vec<i_slint_backend_testing::ElementHandle> {
    i_slint_backend_testing::ElementHandle::find_by_element_id(window, id).collect()
}

pub fn accessible_text(value: Option<slint::SharedString>) -> String {
    value.map(|text| text.to_string()).unwrap_or_default()
}
