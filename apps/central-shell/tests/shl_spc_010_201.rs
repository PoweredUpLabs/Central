//! Dewey: `SHL.SPC.010.201.DSK` — edit the Space name, icon, and description.

mod common;

use std::cell::RefCell;
use std::rc::Rc;

use common::sprint23::{prepare, replace_text};
use common::{click_label, label_value, SPACE};
use db_core::VaultManager;

#[test]
fn shl_spc_010_201_edit_space_name_icon_and_description() {
    let dir = tempfile::tempdir().expect("vault dir");
    let vault = Rc::new(RefCell::new(
        VaultManager::init_or_load(dir.path()).expect("vault"),
    ));
    let vault_ui = vault.clone();
    common::with_shell(move |window| async move {
        prepare(&window, &vault_ui, SPACE, "SHL.SPC.010.201.DSK");
        assert_eq!(
            label_value(&window, "SHL.SPC.010.201.DSK#button"),
            "name:Personal Vault|icon:P|description:"
        );
        replace_text(&window, "SHL.SPC.010.201.DSK@name=*", "Field Lab").await;
        replace_text(&window, "SHL.SPC.010.201.DSK@icon=*", "flask").await;
        replace_text(&window, "SHL.SPC.010.201.DSK@description=*", "Lab notes").await;
        click_label(&window, "SHL.SPC.010.201.DSK#button").await;
        assert_eq!(
            label_value(&window, "SHL.SPC.010.201.DSK#button"),
            "name:Field Lab|icon:flask|description:Lab notes"
        );
        let spaces = vault_ui.borrow().list_spaces().expect("spaces");
        let personal = spaces
            .iter()
            .find(|space| space.space_id == SPACE)
            .expect("personal");
        assert_eq!(personal.name, "Field Lab");
    });
}
