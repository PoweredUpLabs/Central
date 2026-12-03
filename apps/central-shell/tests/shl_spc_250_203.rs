//! Dewey: `SHL.SPC.250.203.DSK` — drag sidebar entries to reorder them.

mod common;

use std::cell::RefCell;
use std::rc::Rc;

use common::sprint23::{click_value, prepare};
use common::{label_value, SPACE};
use db_core::VaultManager;

#[test]
fn shl_spc_250_203_drag_sidebar_entries_to_reorder_them() {
    let dir = tempfile::tempdir().expect("vault dir");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    vault
        .create_custom_type(SPACE, "Notes", Vec::new())
        .expect("notes");
    vault
        .create_custom_type(SPACE, "Projects", Vec::new())
        .expect("projects");
    vault
        .create_custom_type(SPACE, "Tasks", Vec::new())
        .expect("tasks");
    let vault = Rc::new(RefCell::new(vault));
    let vault_ui = vault.clone();
    common::with_shell(move |window| async move {
        prepare(&window, &vault_ui, SPACE, "SHL.SPC.250.203.DSK");
        assert_eq!(
            label_value(&window, "SHL.SPC.250.203.DSK#button"),
            "order:Notes,Projects,Tasks"
        );
        click_value(&window, "SHL.SPC.250.203.DSK", "row:Tasks").await;
        click_value(&window, "SHL.SPC.250.203.DSK", "row:Notes").await;
        assert_eq!(
            label_value(&window, "SHL.SPC.250.203.DSK#button"),
            "order:Tasks,Notes,Projects"
        );
    });
}
