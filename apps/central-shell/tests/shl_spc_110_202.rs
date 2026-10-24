//! Dewey: `SHL.SPC.110.202.DSK` — choose a widget board, the link graph, or one object.

mod common;

use std::cell::RefCell;
use std::rc::Rc;

use common::sprint23::prepare;
use common::{click_label, label_value, SPACE};
use db_core::{ObjectType, VaultManager};

#[test]
fn shl_spc_110_202_choose_space_home_board_graph_or_object() {
    let dir = tempfile::tempdir().expect("vault dir");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    vault
        .create_object(SPACE, ObjectType::Note, "Home Object", None)
        .expect("home");
    let vault = Rc::new(RefCell::new(vault));
    let vault_ui = vault.clone();
    common::with_shell(move |window| async move {
        prepare(&window, &vault_ui, SPACE, "SHL.SPC.110.202.DSK");
        assert_eq!(label_value(&window, "SHL.SPC.110.202.DSK"), "home:widgets");
        click_label(&window, "SHL.SPC.110.202.DSK").await;
        assert_eq!(label_value(&window, "SHL.SPC.110.202.DSK"), "home:graph");
        click_label(&window, "SHL.SPC.110.202.DSK").await;
        assert_eq!(
            label_value(&window, "SHL.SPC.110.202.DSK"),
            "home:object:Home Object"
        );
        click_label(&window, "SHL.SPC.110.202.DSK").await;
        assert_eq!(label_value(&window, "SHL.SPC.110.202.DSK"), "home:widgets");
    });
}
