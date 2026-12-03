#![allow(dead_code, unused_imports)]
include!("support/sprint18_harness.rs");

use db_core::{ObjectType, QueryCapability, VaultManager};
use slint::platform::PointerEventButton;
use ui_bridge::{
    compose_mention_text, query_object_directory, BlockNode, MentionPiece,
};

/// Dewey: `CVS.BLK.210.310.DSK`
#[test]
fn cvs_blk_210_310() {
    let _guard = lock_slint();
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();
    slint::spawn_local(async move {
        let dir = tempfile::tempdir().expect("vault dir");
        let vault = Rc::new(RefCell::new(
            VaultManager::init_or_load(dir.path()).expect("vault"),
        ));
        let page = vault
            .borrow()
            .create_object("space-personal-vault", ObjectType::Page, "Atlas", None)
            .expect("page");
        let person = vault
            .borrow()
            .create_object("space-personal-vault", ObjectType::Person, "Ada", None)
            .expect("person");
        let blocked = query_object_directory(&vault.borrow(), "space-personal-vault", None)
            .expect("empty");
        if !blocked.is_empty() {
            *slot.borrow_mut() = "mention query without a capability returned rows".to_string();
            let _ = slint::quit_event_loop();
            return;
        }
        let directory = query_object_directory(
            &vault.borrow(),
            "space-personal-vault",
            Some(&QueryCapability::owner()),
        )
        .expect("directory");
        let Some(page_entry) = directory.get(&page.id).cloned() else {
            *slot.borrow_mut() = "owner query missed Atlas".to_string();
            let _ = slint::quit_event_loop();
            return;
        };
        let Some(member) = directory.get(&person.id).cloned() else {
            *slot.borrow_mut() = "owner query missed Ada".to_string();
            let _ = slint::quit_event_loop();
            return;
        };
        if page_entry.member || !member.member || page_entry.title != "Atlas" || member.title != "Ada"
        {
            *slot.borrow_mut() = format!("page {page_entry:?} member {member:?}");
            let _ = slint::quit_event_loop();
            return;
        }
        let kind = compose_mention_text(&[
            MentionPiece {
                text: "See ",
                target: None,
            },
            MentionPiece {
                text: "",
                target: Some(&page_entry),
            },
            MentionPiece {
                text: " and ",
                target: None,
            },
            MentionPiece {
                text: "",
                target: Some(&member),
            },
        ]);
        let mut editor = BlockTreeStateMachine::new();
        editor
            .append_block(BlockNode::with_id("mentions", kind))
            .unwrap();
        let editor = Rc::new(RefCell::new(persisted(&mut editor)));
        let window = show(&editor.borrow());
        let digest = match label_value(&window, "CVS.BLK.210.310.DSK#list") {
            Ok(value) => value,
            Err(err) => {
                *slot.borrow_mut() = err;
                let _ = slint::quit_event_loop();
                return;
            }
        };
        let object_chip = format!("object:{}:Atlas", page.id);
        let member_chip = format!("member:{}:Ada", person.id);
        if !digest.contains("See @Atlas and @Ada")
            || !digest.contains(&object_chip)
            || !digest.contains(&member_chip)
        {
            *slot.borrow_mut() = format!("mention digest {digest}");
            let _ = slint::quit_event_loop();
            return;
        }

        vault
            .borrow()
            .update_object_title(&person.id, "Ada Lovelace")
            .expect("rename");
        let vault_cb = vault.clone();
        let editor_cb = editor.clone();
        let weak = window.as_weak();
        window
            .global::<central_shell::CentralUiBridge>()
            .on_sprint18_refresh_mentions(move || {
                let directory = query_object_directory(
                    &vault_cb.borrow(),
                    "space-personal-vault",
                    Some(&QueryCapability::owner()),
                )
                .expect("refresh query");
                let nodes = {
                    let mut editor = editor_cb.borrow_mut();
                    editor.refresh_from_directory(&directory).expect("refresh");
                    editor.blocks().expect("blocks")
                };
                if let Some(win) = weak.upgrade() {
                    publish(&win, &Sprint18Surface::from_nodes(&nodes));
                }
            });

        let refresh = by_label(&window, "CVS.BLK.210.310.DSK@refresh");
        if refresh.len() != 1 {
            *slot.borrow_mut() = format!("expected one refresh, found {}", refresh.len());
        } else {
            refresh[0].single_click(PointerEventButton::Left).await;
            let digest = label_value(&window, "CVS.BLK.210.310.DSK#list").unwrap_or_default();
            let renamed = format!("member:{}:Ada Lovelace", person.id);
            if !digest.contains("See @Atlas and @Ada Lovelace") || !digest.contains(&renamed) {
                let blocks = editor.borrow().blocks().map(|nodes| format!("{nodes:?}"));
                let directory = query_object_directory(
                    &vault.borrow(),
                    "space-personal-vault",
                    Some(&QueryCapability::owner()),
                );
                let member_title = directory
                    .as_ref()
                    .ok()
                    .and_then(|dir| dir.get(&person.id))
                    .map(|entry| entry.title.clone());
                *slot.borrow_mut() = format!(
                    "refreshed mentions {digest} member_title={member_title:?} blocks={blocks:?} dir_err={:?}",
                    directory.as_ref().err()
                );
            }
        }
        let _ = slint::quit_event_loop();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
    finish(failure);
}
