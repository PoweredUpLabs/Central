//! Dewey: `SHL.SPC.270.201.DSK` — open today's journal page, creating it when missing.

mod common;

use std::cell::RefCell;
use std::rc::Rc;

use common::sprint23::prepare;
use common::{click_label, label_value, SPACE};
use db_core::VaultManager;

#[test]
fn shl_spc_270_201_open_todays_journal_page() {
    let dir = tempfile::tempdir().expect("vault dir");
    let vault = Rc::new(RefCell::new(
        VaultManager::init_or_load(dir.path()).expect("vault"),
    ));
    let vault_ui = vault.clone();
    common::with_shell(move |window| async move {
        prepare(&window, &vault_ui, SPACE, "SHL.SPC.270.201.DSK");
        let initial = label_value(&window, "SHL.SPC.270.201.DSK");
        let today = initial
            .strip_prefix("date:")
            .and_then(|rest| rest.strip_suffix("|title:|created:no|id:"))
            .expect(&initial)
            .to_string();
        click_label(&window, "SHL.SPC.270.201.DSK").await;
        let created = label_value(&window, "SHL.SPC.270.201.DSK");
        let id = created
            .strip_prefix(&format!("date:{today}|title:{today}|created:yes|id:"))
            .expect(&created);
        assert!(!id.is_empty(), "{created}");
        click_label(&window, "SHL.SPC.270.201.DSK").await;
        assert_eq!(
            label_value(&window, "SHL.SPC.270.201.DSK"),
            format!("date:{today}|title:{today}|created:no|id:{id}")
        );
    });
}
