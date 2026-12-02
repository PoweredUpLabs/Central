//! Wires the sprint 30 settings and search surface.

use std::cell::RefCell;
use std::rc::Rc;

use db_core::sprint30::Sprint30Session;
use slint::{ComponentHandle, Global, SharedString};

use crate::{resolve_vault_data_dir, CentralWin11Shell, Sprint30Bridge, Sprint30Host};

const IDS: &[&str] = &[
    "SHL.SET.210.203.DSK",
    "SHL.SET.210.204.DSK",
    "SHL.SET.210.205.DSK",
    "SHL.SET.210.206.DSK",
    "SHL.SET.220.204.DSK",
    "SHL.SET.240.102.DSK",
    "SHL.SET.240.202.DSK",
    "SHL.SET.240.203.DSK",
    "SHL.SET.250.202.DSK",
    "SHL.SET.270.201.DSK",
    "SHL.SET.800.301.DSK",
    "SHL.SET.500.801.DSK",
    "SHL.SET.800.801.DSK",
    "SHL.TOP.120.105.DSK",
    "SHL.SET.230.202.DSK",
];

struct Slot {
    _dir: Option<tempfile::TempDir>,
    session: Sprint30Session,
}

pub fn wire_sprint30_host(window: &Sprint30Host) -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| err.to_string())?;
    let session = Sprint30Session::open(dir.path()).map_err(|err| err.to_string())?;
    install(
        window,
        Rc::new(RefCell::new(Slot {
            _dir: Some(dir),
            session,
        })),
    );
    Ok(())
}

pub fn wire_sprint30_shell(window: &CentralWin11Shell) -> Result<(), String> {
    // Sprint 50: use the user vault directory (no separate sprint30/ folder).
    let dir = resolve_vault_data_dir();
    let session = Sprint30Session::open(&dir).map_err(|err| err.to_string())?;
    install(
        window,
        Rc::new(RefCell::new(Slot {
            _dir: None,
            session,
        })),
    );
    Ok(())
}

fn install<W>(window: &W, slot: Rc<RefCell<Slot>>)
where
    W: ComponentHandle + 'static,
    for<'a> Sprint30Bridge<'a>: Global<'a, W>,
{
    publish(window, &slot.borrow().session);
    let weak = window.as_weak();
    window.global::<Sprint30Bridge>().on_activate(move |dewey| {
        let Some(window) = weak.upgrade() else {
            return;
        };
        let dewey = dewey.to_string();
        let mut slot = slot.borrow_mut();
        if let Err(err) = slot.session.act(&dewey) {
            set_value(&window, &dewey, &format!("error:{err}"));
            return;
        }
        match slot.session.label(&dewey) {
            Ok(value) => set_value(&window, &dewey, &value),
            Err(err) => set_value(&window, &dewey, &format!("error:{err}")),
        }
    });
}

fn publish<W>(window: &W, session: &Sprint30Session)
where
    W: ComponentHandle,
    for<'a> Sprint30Bridge<'a>: Global<'a, W>,
{
    for id in IDS {
        match session.label(id) {
            Ok(value) => set_value(window, id, &value),
            Err(err) => set_value(window, id, &format!("error:{err}")),
        }
    }
}

fn set_value<W>(window: &W, dewey: &str, value: &str)
where
    W: ComponentHandle,
    for<'a> Sprint30Bridge<'a>: Global<'a, W>,
{
    let bridge = window.global::<Sprint30Bridge>();
    let value = SharedString::from(value);
    match dewey {
        "SHL.SET.210.203.DSK" => bridge.set_editor_value(value),
        "SHL.SET.210.204.DSK" => bridge.set_typed_value(value),
        "SHL.SET.210.205.DSK" => bridge.set_sidebar_value(value),
        "SHL.SET.210.206.DSK" => bridge.set_date_value(value),
        "SHL.SET.220.204.DSK" => bridge.set_profile_value(value),
        "SHL.SET.240.102.DSK" => bridge.set_storage_value(value),
        "SHL.SET.240.202.DSK" => bridge.set_folder_value(value),
        "SHL.SET.240.203.DSK" => bridge.set_local_only_value(value),
        "SHL.SET.250.202.DSK" => bridge.set_pin_value(value),
        "SHL.SET.270.201.DSK" => bridge.set_update_value(value),
        "SHL.SET.800.301.DSK" => bridge.set_shortcuts_value(value),
        "SHL.SET.500.801.DSK" => bridge.set_a11y_value(value),
        "SHL.SET.800.801.DSK" => bridge.set_language_value(value),
        "SHL.TOP.120.105.DSK" => bridge.set_search_value(value),
        "SHL.SET.230.202.DSK" => bridge.set_local_key_value(value),
        _ => {}
    }
}
