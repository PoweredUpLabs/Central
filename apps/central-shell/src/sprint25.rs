//! Wires the sprint 25 surface to vault accounts, conversation, and agents.

use std::cell::RefCell;
use std::rc::Rc;

use db_core::sprint25::Sprint25Session;
use slint::{ComponentHandle, Global, SharedString};

use crate::{resolve_vault_data_dir, CentralWin11Shell, Sprint25Bridge, Sprint25Host};

const IDS: &[&str] = &[
    "SHL.SET.220.202.DSK",
    "SHL.SET.220.203.DSK",
    "CVS.SHR.220.101.DSK",
    "SHL.SET.240.101.DSK",
    "SHL.SET.240.201.DSK",
    "SHL.SET.250.201.DSK",
    "SHL.SET.260.101.DSK",
    "CVS.BLK.260.101.DSK",
    "CVS.BLK.260.202.DSK",
    "CVS.BLK.260.203.DSK",
    "CVS.BLK.260.204.DSK",
    "CVS.BLK.260.205.DSK",
    "CVS.BLK.260.102.DSK",
    "CVS.BLK.260.206.DSK",
    "CVS.BLK.260.401.DSK",
    "CVS.BLK.260.402.DSK",
    "CVS.BLK.260.403.DSK",
    "CVS.BLK.270.101.DSK",
    "CVS.SHR.230.201.DSK",
    "AGT.CMD.210.204.DSK",
    "AGT.CMD.210.205.DSK",
    "AGT.CMD.210.206.DSK",
    "AGT.CMD.220.201.DSK",
    "AGT.CMD.220.202.DSK",
    "AGT.OBJ.110.405.DSK",
];

struct Slot {
    _dir: Option<tempfile::TempDir>,
    session: Sprint25Session,
}

pub fn wire_sprint25_host(window: &Sprint25Host) -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| err.to_string())?;
    let session = Sprint25Session::open(dir.path()).map_err(|err| err.to_string())?;
    install(
        window,
        Rc::new(RefCell::new(Slot {
            _dir: Some(dir),
            session,
        })),
    );
    Ok(())
}

pub fn wire_sprint25_shell(window: &CentralWin11Shell) -> Result<(), String> {
    // Sprint 50: use the user vault directory (no separate sprint25/ folder).
    let dir = resolve_vault_data_dir();
    let session = Sprint25Session::open(&dir).map_err(|err| err.to_string())?;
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
    for<'a> Sprint25Bridge<'a>: Global<'a, W>,
{
    publish(window, &slot.borrow().session);
    let weak = window.as_weak();
    window.global::<Sprint25Bridge>().on_activate(move |dewey| {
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

fn publish<W>(window: &W, session: &Sprint25Session)
where
    W: ComponentHandle,
    for<'a> Sprint25Bridge<'a>: Global<'a, W>,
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
    for<'a> Sprint25Bridge<'a>: Global<'a, W>,
{
    let bridge = window.global::<Sprint25Bridge>();
    let value = SharedString::from(value);
    match dewey {
        "SHL.SET.220.202.DSK" => bridge.set_recovery_value(value),
        "SHL.SET.220.203.DSK" => bridge.set_account_value(value),
        "CVS.SHR.220.101.DSK" => bridge.set_member_value(value),
        "SHL.SET.240.101.DSK" => bridge.set_devices_value(value),
        "SHL.SET.240.201.DSK" => bridge.set_device_key_value(value),
        "SHL.SET.250.201.DSK" => bridge.set_advertise_value(value),
        "SHL.SET.260.101.DSK" => bridge.set_help_value(value),
        "CVS.BLK.260.101.DSK" => bridge.set_unread_value(value),
        "CVS.BLK.260.202.DSK" => bridge.set_reaction_value(value),
        "CVS.BLK.260.203.DSK" => bridge.set_message_value(value),
        "CVS.BLK.260.204.DSK" => bridge.set_mention_value(value),
        "CVS.BLK.260.205.DSK" => bridge.set_attach_value(value),
        "CVS.BLK.260.102.DSK" => bridge.set_search_value(value),
        "CVS.BLK.260.206.DSK" => bridge.set_action_value(value),
        "CVS.BLK.260.401.DSK" => bridge.set_notice_value(value),
        "CVS.BLK.260.402.DSK" => bridge.set_note_value(value),
        "CVS.BLK.260.403.DSK" => bridge.set_watch_value(value),
        "CVS.BLK.270.101.DSK" => bridge.set_meeting_value(value),
        "CVS.SHR.230.201.DSK" => bridge.set_incoming_value(value),
        "AGT.CMD.210.204.DSK" => bridge.set_runner_value(value),
        "AGT.CMD.210.205.DSK" => bridge.set_trace_value(value),
        "AGT.CMD.210.206.DSK" => bridge.set_memory_value(value),
        "AGT.CMD.220.201.DSK" => bridge.set_schedule_value(value),
        "AGT.CMD.220.202.DSK" => bridge.set_program_value(value),
        "AGT.OBJ.110.405.DSK" => bridge.set_credential_value(value),
        _ => {}
    }
}
