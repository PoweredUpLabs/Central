//! Dewey: `SHL.CHN.410.202.DSK` — delete a Space after the user types its name.

mod common;

use std::cell::RefCell;
use std::rc::Rc;

use common::sprint23::{prepare, replace_text};
use common::{label_value, SPACE};
use db_core::{QueryCapability, VaultManager};

#[test]
fn shl_chn_410_202_delete_a_space_after_typing_its_name() {
    let dir = tempfile::tempdir().expect("vault dir");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let owner = QueryCapability::owner();
    let personal = vault
        .space_conversation(SPACE, &owner)
        .expect("personal")
        .id;
    let field = vault.create_space("Field Lab", true).expect("field");
    let field_id = field.space_id.clone();
    let field_conversation = vault
        .space_conversation(&field_id, &owner)
        .expect("conversation")
        .id;
    let vault = Rc::new(RefCell::new(vault));
    let vault_ui = vault.clone();
    common::with_shell(move |window| async move {
        prepare(&window, &vault_ui, &field_id, "SHL.CHN.410.202.DSK");
        assert_eq!(
            label_value(&window, "SHL.CHN.410.202.DSK"),
            "space:Field Lab|typed:|deleted:no"
        );
        replace_text(&window, "SHL.CHN.410.202.DSK", "Nope").await;
        assert_eq!(
            label_value(&window, "SHL.CHN.410.202.DSK"),
            "space:Field Lab|typed:Nope|deleted:no"
        );
        assert!(vault_ui
            .borrow()
            .list_spaces()
            .expect("spaces")
            .iter()
            .any(|space| space.space_id == field_id));
        replace_text(&window, "SHL.CHN.410.202.DSK", "Field Lab").await;
        assert_eq!(
            label_value(&window, "SHL.CHN.410.202.DSK"),
            "space:Field Lab|typed:Field Lab|deleted:yes"
        );
        let vault = vault_ui.borrow();
        assert!(vault
            .list_spaces()
            .expect("spaces")
            .iter()
            .all(|space| space.space_id != field_id));
        assert!(vault
            .get_object(&field_conversation)
            .expect("gone")
            .is_none());
        assert_eq!(
            vault
                .space_conversation(SPACE, &owner)
                .expect("personal remains")
                .id,
            personal
        );
    });
}
