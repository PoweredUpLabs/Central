//! Sprint 55 — import/export host that loads `import-export.slint` directly.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use db_core::VaultManager;
use slint::{ComponentHandle, SharedString};
use ui_bridge::{apply_io_intent, IoIntent, IoState};

slint::slint! {
    import { CentralTokens } from "../ui/design-tokens.slint";
    import { ImportExportSurface, ImportExportBridge } from "../ui/import-export.slint";

    export { ImportExportBridge }

    export component ImportExportHost inherits Window {
        title: "Central — Import and export";
        preferred-width: 480px;
        preferred-height: 640px;
        min-width: 360px;
        min-height: 480px;
        background: CentralTokens.color-bg-canvas;
        default-font-family: "sans-serif";
        default-font-size: CentralTokens.font-body-md;

        surface := ImportExportSurface {
            width: 100%;
            height: 100%;
        }
    }
}

struct IoSlot {
    state: IoState,
    vault: Arc<Mutex<VaultManager>>,
}

/// Wire a standalone import/export host for tests (temp vault).
pub fn wire_import_export_host(window: &ImportExportHost) -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| err.to_string())?;
    let vault = VaultManager::init_or_load(dir.path()).map_err(|err| err.to_string())?;
    // Keep the temp dir alive for the process lifetime of the host session.
    std::mem::forget(dir);
    let vault = Arc::new(Mutex::new(vault));
    wire_import_export(window, vault, IoState::new());
    Ok(())
}

/// Wire with an existing vault (shell or test harness).
pub fn wire_import_export(
    window: &ImportExportHost,
    vault: Arc<Mutex<VaultManager>>,
    state: IoState,
) {
    let slot = Rc::new(RefCell::new(IoSlot { state, vault }));
    publish(window, &slot.borrow().state);

    {
        let slot = slot.clone();
        let weak = window.as_weak();
        window
            .global::<ImportExportBridge>()
            .on_pick_source(move || {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                let path = crate::pick_file_via_portal()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| {
                        window
                            .global::<ImportExportBridge>()
                            .get_source_path()
                            .to_string()
                    });
                if path.trim().is_empty() {
                    return;
                }
                apply(&window, &slot, IoIntent::SetSource { path: path.clone() });
                window
                    .global::<ImportExportBridge>()
                    .set_source_path(SharedString::from(path));
            });
    }

    {
        let slot = slot.clone();
        let weak = window.as_weak();
        window
            .global::<ImportExportBridge>()
            .on_set_conflict(move |policy| {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                apply(
                    &window,
                    &slot,
                    IoIntent::SetConflict {
                        policy: policy.to_string(),
                    },
                );
            });
    }

    {
        let slot = slot.clone();
        let weak = window.as_weak();
        window
            .global::<ImportExportBridge>()
            .on_run_import(move || {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                let bridge = window.global::<ImportExportBridge>();
                let space_id = bridge.get_space_id().to_string();
                let source = bridge.get_source_path().to_string();
                apply(
                    &window,
                    &slot,
                    IoIntent::SetSource {
                        path: source.clone(),
                    },
                );
                apply(
                    &window,
                    &slot,
                    IoIntent::SetConflict {
                        policy: bridge.get_conflict_policy().to_string(),
                    },
                );
                apply(
                    &window,
                    &slot,
                    IoIntent::SetCsvType {
                        type_key: bridge.get_csv_type().to_string(),
                    },
                );
                apply(&window, &slot, IoIntent::RunImport { space_id });
            });
    }

    {
        let slot = slot.clone();
        let weak = window.as_weak();
        window
            .global::<ImportExportBridge>()
            .on_set_export_scope(move |scope| {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                apply(
                    &window,
                    &slot,
                    IoIntent::SetExportScope {
                        scope: scope.to_string(),
                    },
                );
            });
    }

    {
        let slot = slot.clone();
        let weak = window.as_weak();
        window
            .global::<ImportExportBridge>()
            .on_set_export_format(move |format| {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                apply(
                    &window,
                    &slot,
                    IoIntent::SetExportFormat {
                        format: format.to_string(),
                    },
                );
            });
    }

    {
        let slot = slot.clone();
        let weak = window.as_weak();
        window.global::<ImportExportBridge>().on_pick_dest(move || {
            let Some(window) = weak.upgrade() else {
                return;
            };
            let path = crate::save_file_via_portal("central-export")
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| {
                    window
                        .global::<ImportExportBridge>()
                        .get_export_dest()
                        .to_string()
                });
            if path.trim().is_empty() {
                return;
            }
            apply(
                &window,
                &slot,
                IoIntent::SetExportDest { path: path.clone() },
            );
            window
                .global::<ImportExportBridge>()
                .set_export_dest(SharedString::from(path));
        });
    }

    {
        let slot = slot.clone();
        let weak = window.as_weak();
        window
            .global::<ImportExportBridge>()
            .on_run_export(move || {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                let bridge = window.global::<ImportExportBridge>();
                apply(
                    &window,
                    &slot,
                    IoIntent::SetExportScope {
                        scope: bridge.get_export_scope().to_string(),
                    },
                );
                apply(
                    &window,
                    &slot,
                    IoIntent::SetExportFormat {
                        format: bridge.get_export_format().to_string(),
                    },
                );
                apply(
                    &window,
                    &slot,
                    IoIntent::SetExportIds {
                        ids: bridge.get_export_ids().to_string(),
                    },
                );
                apply(
                    &window,
                    &slot,
                    IoIntent::SetExportView {
                        owner_id: bridge.get_export_owner_id().to_string(),
                        view_id: bridge.get_export_view_id().to_string(),
                    },
                );
                apply(
                    &window,
                    &slot,
                    IoIntent::SetExportSpace {
                        space_id: bridge.get_export_space_id().to_string(),
                    },
                );
                apply(
                    &window,
                    &slot,
                    IoIntent::SetExportDest {
                        path: bridge.get_export_dest().to_string(),
                    },
                );
                apply(&window, &slot, IoIntent::RunExport);
            });
    }
}

fn apply(window: &ImportExportHost, slot: &Rc<RefCell<IoSlot>>, intent: IoIntent) {
    let mut borrowed = slot.borrow_mut();
    let vault = Arc::clone(&borrowed.vault);
    {
        let guard = vault.lock().expect("vault");
        let _ = apply_io_intent(&guard, &mut borrowed.state, &intent);
    }
    publish(window, &borrowed.state);
}

fn publish(window: &ImportExportHost, state: &IoState) {
    let bridge = window.global::<ImportExportBridge>();
    bridge.set_source_path(SharedString::from(state.source_path.as_str()));
    bridge.set_conflict_policy(SharedString::from(state.conflict.as_str()));
    bridge.set_progress(SharedString::from(state.progress.as_str()));
    bridge.set_summary_label(SharedString::from(state.summary_label.as_str()));
    bridge.set_last_error(SharedString::from(state.last_error.as_str()));
    bridge.set_export_scope(SharedString::from(state.export_scope.as_str()));
    bridge.set_export_format(SharedString::from(state.export_format.as_str()));
    bridge.set_export_ids(SharedString::from(state.export_ids.join(",")));
    bridge.set_export_owner_id(SharedString::from(state.export_owner_id.as_str()));
    bridge.set_export_view_id(SharedString::from(state.export_view_id.as_str()));
    bridge.set_export_space_id(SharedString::from(state.export_space_id.as_str()));
    bridge.set_export_dest(SharedString::from(state.export_dest.as_str()));
}
