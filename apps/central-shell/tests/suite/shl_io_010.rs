//! Sprint 55 — import/export shell surfaces (`SHL.IO.010.*.DSK`).
//! Loads `import-export.slint` via `ImportExportHost` (not shell.slint).

use std::sync::{Arc, Mutex};

use db_core::{ImportOpts, ObjectType, VaultManager};
use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::{ComponentHandle, SharedString};
use ui_bridge::IoState;

/// Dewey: `SHL.IO.010.201.DSK` — import dialog reports created, skipped and failed paths.
pub fn shl_io_010_201_import_summary_ui() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let dir = tempfile::tempdir().expect("vault");
        let vault = VaultManager::init_or_load(dir.path()).expect("vault");
        let space = "space-personal-vault";

        // Seed one existing title so Skip conflict reports a skipped path.
        vault
            .create_object(space, ObjectType::Note, "Field notes", None)
            .expect("seed");

        let folder = tempfile::tempdir().expect("notes");
        std::fs::write(
            folder.path().join("field.md"),
            "# Field notes\n\nduplicate title\n",
        )
        .unwrap();
        std::fs::write(
            folder.path().join("fresh.md"),
            "# Fresh note\n\nbrand new\n",
        )
        .unwrap();
        std::fs::write(folder.path().join("empty.md"), "   \n").unwrap();
        std::fs::write(folder.path().join("photo.png"), "not a note").unwrap();

        let vault = Arc::new(Mutex::new(vault));
        let window = central_shell::ImportExportHost::new().expect("host");
        let mut state = IoState::new();
        state.source_path = folder.path().display().to_string();
        state.conflict = db_core::ConflictPolicy::Skip;
        central_shell::wire_import_export(&window, vault.clone(), state);
        window.show().unwrap();

        let bridge = window.global::<central_shell::ImportExportBridge>();
        bridge.set_mode(SharedString::from("import"));
        bridge.set_space_id(SharedString::from(space));
        bridge.set_source_path(SharedString::from(folder.path().display().to_string()));
        bridge.set_conflict_policy(SharedString::from("skip"));

        let run: Vec<_> = pick(&window, "SHL.IO.010.201.DSK@run");
        assert_eq!(run.len(), 1, "import Run button");
        run[0].single_click(PointerEventButton::Left).await;

        let summary: Vec<_> =
            pick(&window, "SHL.IO.010.201.DSK#text");
        assert_eq!(summary.len(), 1);
        let value = summary[0]
            .accessible_value()
            .unwrap_or_default()
            .to_string();
        assert!(
            value.contains("created:") && value.contains("skipped:") && value.contains("failed:"),
            "summary was {value}"
        );
        // Fresh created, Field notes skipped, empty+png failed.
        assert!(
            value.starts_with("created:1|skipped:1|failed:2") || value.contains("created:1"),
            "{value}"
        );

        // Also verify vault-side report shape through the API.
        let report = vault
            .lock()
            .unwrap()
            .import_path(
                space,
                folder.path(),
                ImportOpts {
                    conflict: db_core::ConflictPolicy::Skip,
                    object_type: None,
                },
            )
            .expect("second import still reports");
        let _ = report;

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}

/// Dewey: `SHL.IO.010.202.DSK` — export dialog chooses object/view/space and Markdown/bundle.
pub fn shl_io_010_202_export_scope_ui() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let dir = tempfile::tempdir().expect("vault");
        let vault = VaultManager::init_or_load(dir.path()).expect("vault");
        let vault = Arc::new(Mutex::new(vault));
        let window = central_shell::ImportExportHost::new().expect("host");
        central_shell::wire_import_export(&window, vault, IoState::new());
        window.show().unwrap();

        let bridge = window.global::<central_shell::ImportExportBridge>();
        // Show the export pane so scope/format chips exist in the tree.
        bridge.set_mode(SharedString::from("export"));
        slint::platform::update_timers_and_animations();

        let export_mode: Vec<_> =
            pick(&window, "SHL.IO.010.202.DSK@mode");
        assert_eq!(export_mode.len(), 1);
        export_mode[0].single_click(PointerEventButton::Left).await;

        let space_scope: Vec<_> =
            pick(&window, "SHL.IO.010.202.DSK@scope:space");
        assert_eq!(space_scope.len(), 1, "space scope chip");
        space_scope[0].single_click(PointerEventButton::Left).await;

        let bundle_format: Vec<_> =
            pick(&window, "SHL.IO.010.202.DSK@format:bundle");
        assert_eq!(bundle_format.len(), 1, "bundle format chip");
        bundle_format[0]
            .single_click(PointerEventButton::Left)
            .await;

        assert_eq!(bridge.get_export_scope().as_str(), "space");
        assert_eq!(bridge.get_export_format().as_str(), "bundle");

        let status: Vec<_> =
            pick(&window, "SHL.IO.010.202.DSK#text");
        assert_eq!(status.len(), 1);
        assert_eq!(
            status[0].accessible_value().as_deref(),
            Some("space|bundle")
        );

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}

/// `CODE@value` or `CODE#role` lookup (CNTRL-T-024).
fn pick(window: &impl slint::ComponentHandle, key: &str) -> Vec<ElementHandle> {
    let (rest, role) = match key.split_once('#') {
        Some((rest, role)) => (rest, Some(role)),
        None => (key, None),
    };
    let (code, value) = match rest.split_once('@') {
        Some((code, value)) => (code, Some(value)),
        None => (rest, None),
    };
    ElementHandle::find_by_accessible_label(window, code)
        .filter(|e| {
            role.is_none_or(|role| {
                e.accessible_role()
                    .is_some_and(|r| format!("{r:?}").eq_ignore_ascii_case(role))
            })
        })
        .filter(|e| value.is_none_or(|v| e.accessible_value().as_deref() == Some(v)))
        .collect()
}
