//! Shared harness for Sprint 4 space-rail tests.
//! Each integration test file keeps a single `#[test]` so the Slint testing backend
//! is initialized once in that process.
//!
//! Helpers stay in one module even though each integration binary uses only a subset.
#![allow(dead_code)]

use slint::ComponentHandle;
use std::future::Future;

pub const SPACE: &str = "space-personal-vault";

struct QuitGuard;

impl Drop for QuitGuard {
    fn drop(&mut self) {
        let _ = slint::quit_event_loop();
    }
}

pub fn run_shell<Fut>(f: impl FnOnce(central_shell::CentralWin11Shell) -> Fut + 'static)
where
    Fut: Future<Output = ()> + 'static,
{
    i_slint_backend_testing::init_integration_test_with_system_time();
    slint::spawn_local(async move {
        let _quit = QuitGuard;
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
