//! Dewey: `SHL.TOP.120.103.DSK` — search every readable Space, then one author.

mod common;

use std::cell::RefCell;
use std::rc::Rc;

use common::sprint23::prepare;
use common::{click_label, label_value, SPACE};
use db_core::{ObjectType, QueryCapability, VaultManager};

#[test]
fn shl_top_120_103_search_every_space_then_one_author() {
    let dir = tempfile::tempdir().expect("vault dir");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let alpha = vault
        .create_object(SPACE, ObjectType::Note, "Alpha guide", None)
        .expect("alpha");
    vault.set_object_author(&alpha.id, "ada").expect("ada");
    let zebra = vault
        .create_object(SPACE, ObjectType::Note, "Zebra", None)
        .expect("zebra");
    vault.set_object_author(&zebra.id, "ben").expect("ben");
    vault
        .append_block(&zebra.id, "alpha snippet")
        .expect("block");
    let field = vault.create_space("Field Lab", true).expect("field");
    let memo = vault
        .create_object(&field.space_id, ObjectType::Note, "alpha memo", None)
        .expect("memo");
    vault.set_object_author(&memo.id, "ada").expect("memo ada");
    vault
        .append_message(&field.space_id, "cara", "alpha ping")
        .expect("ping");
    vault.set_search_query(SPACE, "alpha").expect("query");

    let field_only = QueryCapability::Ucan {
        allowed_space_ids: vec![field.space_id.clone()],
        allow_private_fields: true,
        allowed_object_ids: None,
    };
    let scoped = vault
        .search_readable("alpha", None, &field_only)
        .expect("ucan search");
    assert!(scoped.iter().all(|hit| hit.space_id == field.space_id));
    assert!(scoped.iter().any(|hit| hit.title == "alpha memo"));

    let before =
        "spaces:Field Lab,Personal Vault|author:all|hits:Alpha guide,alpha memo,Zebra,alpha ping";
    let after = "spaces:Field Lab,Personal Vault|author:ada|hits:Alpha guide,alpha memo";
    let vault = Rc::new(RefCell::new(vault));
    let vault_ui = vault.clone();
    common::with_shell(move |window| async move {
        prepare(&window, &vault_ui, SPACE, "SHL.TOP.120.103.DSK");
        assert_eq!(label_value(&window, "SHL.TOP.120.103.DSK"), before);
        click_label(&window, "SHL.TOP.120.103.DSK").await;
        assert_eq!(label_value(&window, "SHL.TOP.120.103.DSK"), after);
    });
}
