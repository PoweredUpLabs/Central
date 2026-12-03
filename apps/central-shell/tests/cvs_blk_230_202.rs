#![allow(dead_code, unused_imports)]
include!("support/sprint18_harness.rs");

use db_core::{ObjectType, QueryCapability, VaultManager};
use slint::platform::PointerEventButton;
use ui_bridge::{
    inline_property_kind, link_card_kind, query_object_directory, BlockNode, LinkCardStyle,
};

/// Dewey: `CVS.BLK.230.202.DSK`
#[test]
fn cvs_blk_230_202() {
    let _guard = lock_slint();
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();
    slint::spawn_local(async move {
        let dir = tempfile::tempdir().expect("vault dir");
        let vault = VaultManager::init_or_load(dir.path()).expect("vault");
        let page = vault
            .create_object("space-personal-vault", ObjectType::Page, "Atlas", None)
            .expect("page");
        let blocked = query_object_directory(&vault, "space-personal-vault", None).expect("empty");
        if !blocked.is_empty() || blocked.get(&page.id).is_some() {
            *slot.borrow_mut() = "query without a capability returned rows".to_string();
            let _ = slint::quit_event_loop();
            return;
        }
        let directory = query_object_directory(
            &vault,
            "space-personal-vault",
            Some(&QueryCapability::owner()),
        )
        .expect("directory");
        let Some(entry) = directory.get(&page.id).cloned() else {
            *slot.borrow_mut() = "owner query missed Atlas".to_string();
            let _ = slint::quit_event_loop();
            return;
        };
        if entry.title != "Atlas" || entry.member {
            *slot.borrow_mut() = format!("atlas entry {entry:?}");
            let _ = slint::quit_event_loop();
            return;
        }
        let status = entry.properties.get("status").cloned().unwrap_or_default();
        let mut editor = BlockTreeStateMachine::new();
        editor
            .append_block(BlockNode::with_id(
                "link",
                link_card_kind(&entry, LinkCardStyle::Card),
            ))
            .unwrap();
        editor
            .append_block(BlockNode::with_id(
                "prop",
                inline_property_kind(&entry, "status"),
            ))
            .unwrap();
        let editor = Rc::new(RefCell::new(persisted(&mut editor)));
        let window = show(&editor.borrow());
        let digest = match label_value(&window, "CVS.BLK.230.202.DSK#list") {
            Ok(value) => value,
            Err(err) => {
                *slot.borrow_mut() = err;
                let _ = slint::quit_event_loop();
                return;
            }
        };
        let property = label_value(&window, "CVS.BLK.230.202.DSK@property:*").unwrap_or_default();
        if !digest.contains(&format!("link_card|closed|Atlas|{}", entry.id))
            || !digest.contains(&format!("inline_property|closed|{status}|status\tstatus"))
            || property != format!("property:status\tstatus={status}")
        {
            *slot.borrow_mut() = format!("links digest {digest} property {property}");
            let _ = slint::quit_event_loop();
            return;
        }

        let editor_cb = editor.clone();
        let weak = window.as_weak();
        window
            .global::<central_shell::CentralUiBridge>()
            .on_sprint18_link_style(move |id, style| {
                let nodes = {
                    let mut editor = editor_cb.borrow_mut();
                    let parsed = LinkCardStyle::parse(style.as_str()).expect("style");
                    editor.set_link_style(id.as_str(), parsed).expect("style");
                    editor.blocks().expect("blocks")
                };
                if let Some(win) = weak.upgrade() {
                    publish(&win, &Sprint18Surface::from_nodes(&nodes));
                }
            });

        let text_style = by_label(&window, "CVS.BLK.230.202.DSK@style:text");
        if text_style.len() != 1 {
            *slot.borrow_mut() = format!("style buttons text {}", text_style.len());
        } else {
            text_style[0].single_click(PointerEventButton::Left).await;
            let as_text = label_value(&window, "CVS.BLK.230.202.DSK#list").unwrap_or_default();
            let inline_style = by_label(&window, "CVS.BLK.230.202.DSK@style:inline");
            if inline_style.len() != 1 {
                *slot.borrow_mut() = format!("style buttons inline {}", inline_style.len());
            } else {
                inline_style[0].single_click(PointerEventButton::Left).await;
                let as_inline = label_value(&window, "CVS.BLK.230.202.DSK#list").unwrap_or_default();
                if !as_text.contains("link_text|closed|Atlas|")
                    || !as_inline.contains("link_inline|closed|Atlas|")
                    || !as_inline.contains(&format!("inline_property|closed|{status}|"))
                {
                    *slot.borrow_mut() = format!("text style {as_text} inline style {as_inline}");
                }
            }
        }
        let _ = slint::quit_event_loop();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
    finish(failure);
}
