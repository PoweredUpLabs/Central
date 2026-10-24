//! Dewey: `CVS.SCM.410.203.DSK` — a type can add a second document or a record list.

mod common;

use std::cell::RefCell;
use std::rc::Rc;

use common::sprint23::prepare;
use common::{click_label, label_value, SPACE};
use db_core::{TypeSurfaceKind, VaultManager};

#[test]
fn cvs_scm_410_203_type_adds_a_second_document_or_record_list() {
    let dir = tempfile::tempdir().expect("vault dir");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    vault
        .add_type_surface(SPACE, "note", TypeSurfaceKind::Document, "Body")
        .expect("body");
    let vault = Rc::new(RefCell::new(vault));
    let vault_ui = vault.clone();
    common::with_shell(move |window| async move {
        prepare(&window, &vault_ui, SPACE, "CVS.SCM.410.203.DSK");
        assert_eq!(
            label_value(&window, "CVS.SCM.410.203.DSK"),
            "type:Page / Note|surfaces:document:Body|active:Body"
        );
        click_label(&window, "CVS.SCM.410.203.DSK").await;
        assert_eq!(
            label_value(&window, "CVS.SCM.410.203.DSK"),
            "type:Page / Note|surfaces:document:Body,document:Notes|active:Notes"
        );
        click_label(&window, "CVS.SCM.410.203.DSK").await;
        assert_eq!(
            label_value(&window, "CVS.SCM.410.203.DSK"),
            "type:Page / Note|surfaces:document:Body,document:Notes,record:Records|active:Records"
        );
        let surfaces = vault_ui
            .borrow()
            .type_surfaces(SPACE, "note")
            .expect("surfaces");
        assert_eq!(surfaces.len(), 3);
    });
}
