//! Dewey: `SHL.TOP.120.102.DSK` — search leads with titles, then a snippet.

mod common;

use std::cell::RefCell;
use std::rc::Rc;

use common::sprint23::prepare;
use common::{click_label, label_value, SPACE};
use db_core::{ObjectType, VaultManager};

#[test]
fn shl_top_120_102_search_leads_with_title_then_snippet() {
    let dir = tempfile::tempdir().expect("vault dir");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    vault
        .create_object(SPACE, ObjectType::Note, "Alpha guide", None)
        .expect("title");
    let zebra = vault
        .create_object(SPACE, ObjectType::Note, "Zebra", None)
        .expect("zebra");
    let block = vault
        .append_block(&zebra.id, "alpha snippet")
        .expect("block");
    let message = vault
        .append_message(SPACE, "ada", "alpha ping")
        .expect("message");
    vault.set_search_query(SPACE, "alpha").expect("query");
    let before = format!(
        "titles:Alpha guide|snippets:block:Zebra@{block}:alpha snippet,message:{message}:alpha ping"
    );
    let opened = format!("open:block:Zebra@{block}");
    let vault = Rc::new(RefCell::new(vault));
    let vault_ui = vault.clone();
    common::with_shell(move |window| async move {
        prepare(&window, &vault_ui, SPACE, "SHL.TOP.120.102.DSK");
        assert_eq!(label_value(&window, "SHL.TOP.120.102.DSK"), before);
        click_label(&window, "SHL.TOP.120.102.DSK").await;
        assert_eq!(label_value(&window, "SHL.TOP.120.102.DSK"), opened);
    });
}
