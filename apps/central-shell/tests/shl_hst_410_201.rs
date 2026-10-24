//! Dewey: `SHL.HST.410.201.DSK` — a link opens a Space, object, block, file, or member.

mod common;

use std::cell::RefCell;
use std::rc::Rc;

use common::sprint23::prepare;
use common::{click_label, label_value, SPACE};
use db_core::{format_deep_link, DeepLinkKind, ObjectType, VaultManager};

#[test]
fn shl_hst_410_201_link_opens_space_object_block_file_or_member() {
    let dir = tempfile::tempdir().expect("vault dir");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let note = vault
        .create_object(SPACE, ObjectType::Note, "Alpha", None)
        .expect("note");
    let block = vault.append_block(&note.id, "section").expect("block");
    let file = vault
        .create_object(SPACE, ObjectType::File, "Spec", None)
        .expect("file");
    let member = vault
        .create_object(SPACE, ObjectType::Person, "Ada", None)
        .expect("member");
    let urls = vec![
        format_deep_link(DeepLinkKind::Space, SPACE, None),
        format_deep_link(DeepLinkKind::Object, &note.id, None),
        format_deep_link(DeepLinkKind::Block, &note.id, Some(&block)),
        format_deep_link(DeepLinkKind::File, &file.id, None),
        format_deep_link(DeepLinkKind::Member, &member.id, None),
    ];
    vault.stage_deep_links(SPACE, &urls).expect("stage");
    let prefix = "space:Personal Vault|object:Alpha|block:Alpha|file:Spec|member:Ada";
    let vault = Rc::new(RefCell::new(vault));
    let vault_ui = vault.clone();
    common::with_shell(move |window| async move {
        prepare(&window, &vault_ui, SPACE, "SHL.HST.410.201.DSK");
        assert_eq!(
            label_value(&window, "SHL.HST.410.201.DSK"),
            format!("{prefix}|open:none")
        );
        for opened in [
            "space:Personal Vault",
            "object:Alpha",
            "block:Alpha",
            "file:Spec",
            "member:Ada",
        ] {
            click_label(&window, "SHL.HST.410.201.DSK").await;
            assert_eq!(
                label_value(&window, "SHL.HST.410.201.DSK"),
                format!("{prefix}|open:{opened}")
            );
        }
    });
}
