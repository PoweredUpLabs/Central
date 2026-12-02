use std::cell::RefCell;
use std::future::Future;
use std::rc::Rc;
use std::sync::{Mutex, Once};

use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::{ComponentHandle, SharedString};

#[allow(dead_code)]
const SPACE: &str = "space-personal-vault";

#[allow(dead_code)]
fn lock_slint() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    static INIT: Once = Once::new();
    let guard = LOCK.lock().unwrap_or_else(|poison| poison.into_inner());
    INIT.call_once(|| {
        crate::i_slint_backend_testing::init_integration_test_with_system_time();
    });
    guard
}

#[allow(dead_code)]
struct Session {
    _dir: tempfile::TempDir,
    vault: Rc<RefCell<db_core::VaultManager>>,
    window: central_shell::CentralWin11Shell,
}

#[allow(dead_code)]
fn session() -> Session {
    let dir = tempfile::tempdir().expect("tempdir");
    let vault = db_core::VaultManager::init_or_load(dir.path()).expect("vault");
    let vault = Rc::new(RefCell::new(vault));
    let window = central_shell::CentralWin11Shell::new().expect("shell");
    window
        .window()
        .set_size(slint::LogicalSize::new(1280.0, 900.0));
    wire(&window, &vault);
    window
        .global::<central_shell::Sprint15Chrome>()
        .set_open(true);
    Session {
        _dir: dir,
        vault,
        window,
    }
}

#[allow(dead_code)]
fn wire(window: &central_shell::CentralWin11Shell, vault: &Rc<RefCell<db_core::VaultManager>>) {
    bind_click(window, vault, "refresh", |chrome| {
        central_shell::chrome_payload("refresh", chrome)
    });
    bind_click(window, vault, "create", |chrome| {
        central_shell::chrome_payload("create", chrome)
    });
    bind_click(window, vault, "save-settings", |chrome| {
        central_shell::chrome_payload("save-settings", chrome)
    });
    bind_click(window, vault, "assign-zones", |chrome| {
        central_shell::chrome_payload("assign-zones", chrome)
    });
    bind_click(window, vault, "set-defaults", |chrome| {
        central_shell::chrome_payload("set-defaults", chrome)
    });
    bind_click(window, vault, "choose-layout", |chrome| {
        central_shell::chrome_payload("choose-layout", chrome)
    });
    bind_click(window, vault, "duplicate", |chrome| {
        central_shell::chrome_payload("duplicate", chrome)
    });
    bind_click(window, vault, "copy-link", |chrome| {
        central_shell::chrome_payload("copy-link", chrome)
    });
    bind_click(window, vault, "save-template", |chrome| {
        central_shell::chrome_payload("save-template", chrome)
    });
    bind_click(window, vault, "publish", |chrome| {
        central_shell::chrome_payload("publish", chrome)
    });
    bind_click(window, vault, "restore", |chrome| {
        central_shell::chrome_payload("restore", chrome)
    });
    bind_click(window, vault, "set-cover", |chrome| {
        central_shell::chrome_payload("set-cover", chrome)
    });
    // Sprint 57 — "Use as template" Dewey control in ui/templates/editor.slint.
    let weak = window.as_weak();
    let vault = vault.clone();
    window
        .global::<central_shell::TemplatesUiBridge>()
        .on_use_as_template(move |object_id, label| {
            let Some(win) = weak.upgrade() else { return };
            let created = vault
                .borrow()
                .create_template_from_object(&object_id, &label)
                .expect("use as template");
            let proof = format!("template:{}", created.id);
            win.global::<central_shell::TemplatesUiBridge>()
                .set_last_result(SharedString::from(proof.as_str()));
            win.global::<central_shell::TemplatesUiBridge>()
                .set_selected_template_id(SharedString::from(created.id.as_str()));
        });
}

#[allow(dead_code)]
fn bind_click<F>(
    window: &central_shell::CentralWin11Shell,
    vault: &Rc<RefCell<db_core::VaultManager>>,
    action: &'static str,
    payload: F,
) where
    F: Fn(&central_shell::Sprint15Chrome) -> String + 'static,
{
    let weak = window.as_weak();
    let vault = vault.clone();
    let chrome = window.global::<central_shell::Sprint15Chrome>();
    let invoke = move || {
        let Some(win) = weak.upgrade() else { return };
        let body = payload(&win.global::<central_shell::Sprint15Chrome>());
        let view = vault
            .borrow_mut()
            .apply_object_chrome(SPACE, action, &body)
            .unwrap_or_else(|err| panic!("{action}: {err}"));
        let focused = view.editor_focused;
        central_shell::bind_chrome_view(&win.global::<central_shell::Sprint15Chrome>(), &view);
        if action == "create" && focused {
            win.global::<central_shell::CentralUiBridge>()
                .set_active_view_mode(SharedString::from("object_editor"));
        }
    };
    match action {
        "refresh" => chrome.on_refresh(invoke),
        "create" => chrome.on_commit_create(invoke),
        "save-settings" => chrome.on_save_settings(invoke),
        "assign-zones" => chrome.on_assign_zones(invoke),
        "set-defaults" => chrome.on_set_defaults(invoke),
        "choose-layout" => chrome.on_choose_layout(invoke),
        "duplicate" => chrome.on_duplicate(invoke),
        "copy-link" => chrome.on_copy_link(invoke),
        "save-template" => chrome.on_save_template(invoke),
        "publish" => chrome.on_publish(invoke),
        "restore" => chrome.on_restore(invoke),
        "set-cover" => chrome.on_set_cover(invoke),
        _ => panic!("unknown sprint 15 action {action}"),
    }
}

#[allow(dead_code)]
fn paint(session: &Session) {
    let view = session.vault.borrow().object_chrome_view(SPACE);
    central_shell::bind_chrome_view(
        &session.window.global::<central_shell::Sprint15Chrome>(),
        &view,
    );
}

#[allow(dead_code)]
fn show(session: &Session) {
    session.window.show().expect("show shell");
}

#[allow(dead_code)]
fn by_label(window: &central_shell::CentralWin11Shell, label: &str) -> Vec<ElementHandle> {
    ElementHandle::find_by_accessible_label(window, label).collect()
}

#[allow(dead_code)]
async fn click(window: &central_shell::CentralWin11Shell, label: &str) -> Result<String, String> {
    let found = by_label(window, label);
    if found.len() != 1 {
        return Err(format!("{label} count {}", found.len()));
    }
    found[0].single_click(PointerEventButton::Left).await;
    let again = by_label(window, label);
    if again.len() != 1 {
        return Err(format!("{label} count after click {}", again.len()));
    }
    Ok(again[0]
        .accessible_value()
        .unwrap_or_default()
        .to_string())
}

#[allow(dead_code)]
fn value(window: &central_shell::CentralWin11Shell, label: &str) -> Result<String, String> {
    let found = by_label(window, label);
    if found.len() != 1 {
        return Err(format!("{label} count {}", found.len()));
    }
    Ok(found[0]
        .accessible_value()
        .unwrap_or_default()
        .to_string())
}

#[allow(dead_code)]
fn chrome(session: &Session) -> central_shell::Sprint15Chrome<'_> {
    session.window.global::<central_shell::Sprint15Chrome>()
}

#[allow(dead_code)]
fn run_test<Fut>(test: impl FnOnce(Session) -> Fut + 'static)
where
    Fut: Future<Output = Result<(), String>> + 'static,
{
    // Slint's testing backend provides one event loop per process. Each Dewey
    // test re-executes itself so a later case is not left without a provider.
    let case = std::thread::current()
        .name()
        .unwrap_or("sprint15")
        .to_string();
    match std::env::var("SPRINT15_INNER") {
        Ok(inner) if inner == case => {}
        Ok(inner) => panic!("sprint 15 child {inner} ran as {case}"),
        Err(_) => {
            let output = std::process::Command::new(std::env::current_exe().expect("test exe"))
                .args(["--exact", &case, "--test-threads=1"])
                .env("SPRINT15_INNER", &case)
                .output()
                .expect("re-exec sprint 15 test");
            if !output.status.success() {
                panic!(
                    "{case} failed\n{}{}",
                    String::from_utf8_lossy(&output.stdout),
                    String::from_utf8_lossy(&output.stderr)
                );
            }
            return;
        }
    }

    let _guard = lock_slint();
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();
    slint::spawn_local(async move {
        let session = session();
        if let Err(err) = test(session).await {
            *slot.borrow_mut() = err;
        }
        let _ = slint::quit_event_loop();
    })
    .expect("spawn");
    slint::run_event_loop().expect("event loop");
    let message = failure.borrow().clone();
    assert!(message.is_empty(), "{message}");
}
