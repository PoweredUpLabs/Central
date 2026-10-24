//! Wires the sprint 29 surface to session restore, navigation, and chat.

use std::cell::RefCell;
use std::rc::Rc;

use db_core::sprint29::Sprint29Session;
use slint::{ComponentHandle, Global, SharedString};

use crate::{resolve_vault_data_dir, CentralWin11Shell, Sprint29Bridge, Sprint29Host};

const IDS: &[&str] = &[
    "SHL.HST.010.004.WEB",
    "SHL.HST.040.201.DSK",
    "SHL.HST.040.202.DSK",
    "SHL.HST.040.203.DSK",
    "SHL.HST.060.001.MOB",
    "SHL.CHN.210.202.DSK",
    "SHL.CHN.240.101.DSK",
    "SHL.CHN.250.101.DSK",
    "SHL.CHN.410.203.DSK",
    "SHL.SPC.220.203.DSK",
    "SHL.SPC.230.104.DSK",
    "SHL.SPC.240.205.DSK",
    "SHL.SPC.250.204.DSK",
    "SHL.SPC.250.205.DSK",
    "SHL.SPC.250.206.DSK",
    "SHL.SPC.260.101.DSK",
    "SHL.SPC.260.202.DSK",
    "SHL.SPC.270.101.DSK",
    "CVS.BLK.260.207.DSK",
    "CVS.BLK.290.201.DSK",
];

struct Slot {
    _dir: Option<tempfile::TempDir>,
    session: Sprint29Session,
}

pub fn wire_sprint29_host(window: &Sprint29Host) -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| err.to_string())?;
    let session = Sprint29Session::open(dir.path()).map_err(|err| err.to_string())?;
    install(
        window,
        Rc::new(RefCell::new(Slot {
            _dir: Some(dir),
            session,
        })),
    );
    Ok(())
}

pub fn wire_sprint29_shell(window: &CentralWin11Shell) -> Result<(), String> {
    let dir = resolve_vault_data_dir().join("sprint29");
    let session = Sprint29Session::open(&dir).map_err(|err| err.to_string())?;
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
    for<'a> Sprint29Bridge<'a>: Global<'a, W>,
{
    publish(window, &slot.borrow().session);
    let weak = window.as_weak();
    window.global::<Sprint29Bridge>().on_activate(move |dewey| {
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

fn publish<W>(window: &W, session: &Sprint29Session)
where
    W: ComponentHandle,
    for<'a> Sprint29Bridge<'a>: Global<'a, W>,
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
    for<'a> Sprint29Bridge<'a>: Global<'a, W>,
{
    let bridge = window.global::<Sprint29Bridge>();
    let value = SharedString::from(value);
    match dewey {
        "SHL.HST.010.004.WEB" => bridge.set_browser_value(value),
        "SHL.HST.040.201.DSK" => bridge.set_restore_value(value),
        "SHL.HST.040.202.DSK" => bridge.set_tabs_value(value),
        "SHL.HST.040.203.DSK" => bridge.set_split_value(value),
        "SHL.HST.060.001.MOB" => bridge.set_tablet_value(value),
        "SHL.CHN.210.202.DSK" => bridge.set_pins_value(value),
        "SHL.CHN.240.101.DSK" => bridge.set_notify_value(value),
        "SHL.CHN.250.101.DSK" => bridge.set_contacts_value(value),
        "SHL.CHN.410.203.DSK" => bridge.set_sandbox_value(value),
        "SHL.SPC.220.203.DSK" => bridge.set_empty_value(value),
        "SHL.SPC.230.104.DSK" => bridge.set_favorites_value(value),
        "SHL.SPC.240.205.DSK" => bridge.set_cleanup_value(value),
        "SHL.SPC.250.204.DSK" => bridge.set_widget_value(value),
        "SHL.SPC.250.205.DSK" => bridge.set_layout_value(value),
        "SHL.SPC.250.206.DSK" => bridge.set_tree_value(value),
        "SHL.SPC.260.101.DSK" => bridge.set_all_objects_value(value),
        "SHL.SPC.260.202.DSK" => bridge.set_recently_value(value),
        "SHL.SPC.270.101.DSK" => bridge.set_three_pane_value(value),
        "CVS.BLK.260.207.DSK" => bridge.set_chat_value(value),
        "CVS.BLK.290.201.DSK" => bridge.set_discussion_value(value),
        _ => {}
    }
}
