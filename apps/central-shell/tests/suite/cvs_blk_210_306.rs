#![allow(dead_code, unused_imports)]
include!("support/sprint18_harness.rs");

use slint::platform::PointerEventButton;
use ui_bridge::{BlockKind, BlockNode};

/// Dewey: `CVS.BLK.210.306.DSK`
pub fn cvs_blk_210_306() {
    let _guard = lock_slint();
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();
    slint::spawn_local(async move {
        let mut scratch = BlockTreeStateMachine::new();
        scratch
            .append_block(BlockNode::with_id(
                "seed",
                BlockKind::Paragraph {
                    text: String::new(),
                },
            ))
            .unwrap();
        let quoted = scratch
            .update_block_text_or_slash("seed", "/quote Said")
            .unwrap()
            .unwrap();
        if quoted.kind
            != (BlockKind::Quote {
                text: "Said".to_string(),
            })
        {
            *slot.borrow_mut() = format!("slash quote produced {:?}", quoted.kind);
            let _ = slint::quit_event_loop();
            return;
        }

        let mut editor = BlockTreeStateMachine::new();
        for (id, kind) in [
            (
                "b",
                BlockKind::BulletedItem {
                    text: "Milk".to_string(),
                },
            ),
            (
                "n",
                BlockKind::NumberedItem {
                    text: "Eggs".to_string(),
                },
            ),
            (
                "q",
                BlockKind::Quote {
                    text: "Said".to_string(),
                },
            ),
            (
                "t",
                BlockKind::Toggle {
                    summary: "Details".to_string(),
                    body: "Hidden".to_string(),
                    open: true,
                },
            ),
            (
                "c",
                BlockKind::Callout {
                    text: "Watch".to_string(),
                    tone: "note".to_string(),
                },
            ),
            (
                "d",
                BlockKind::Divider {
                    rule: "horizontal".to_string(),
                },
            ),
        ] {
            editor.append_block(BlockNode::with_id(id, kind)).unwrap();
        }
        let editor = Rc::new(RefCell::new(persisted(&mut editor)));
        let window = show(&editor.borrow());
        let prose = match label_value(&window, "CVS.BLK.210.306.DSK#list") {
            Ok(value) => value,
            Err(err) => {
                *slot.borrow_mut() = err;
                let _ = slint::quit_event_loop();
                return;
            }
        };
        for piece in [
            "bullet|closed|Milk|",
            "numbered|closed|Eggs|1",
            "quote|closed|Said|",
            "toggle|open|Details|Hidden",
            "callout|closed|Watch|note",
            "divider|closed||horizontal",
        ] {
            if !prose.contains(piece) {
                *slot.borrow_mut() = format!("digest missing {piece}: {prose}");
                let _ = slint::quit_event_loop();
                return;
            }
        }

        let editor_cb = editor.clone();
        let weak = window.as_weak();
        window
            .global::<central_shell::CentralUiBridge>()
            .on_sprint18_toggle(move |id| {
                let nodes = {
                    let mut editor = editor_cb.borrow_mut();
                    editor.toggle_disclosure(id.as_str()).expect("toggle");
                    editor.blocks().expect("blocks")
                };
                if let Some(win) = weak.upgrade() {
                    publish(&win, &Sprint18Surface::from_nodes(&nodes));
                }
            });

        let button = by_label(&window, "CVS.BLK.210.306.DSK#button");
        if button.len() != 1 {
            *slot.borrow_mut() = format!("expected one toggle, found {}", button.len());
        } else if button[0].accessible_value().as_deref() != Some("toggle:open") {
            *slot.borrow_mut() = format!("toggle started {:?}", button[0].accessible_value());
        } else {
            button[0].single_click(PointerEventButton::Left).await;
            let closed = label_value(&window, "CVS.BLK.210.306.DSK#button").unwrap_or_default();
            let prose = label_value(&window, "CVS.BLK.210.306.DSK#list").unwrap_or_default();
            if closed != "toggle:closed" || !prose.contains("toggle|closed|Details|Hidden") {
                *slot.borrow_mut() = format!("after toggle button {closed} digest {prose}");
            }
        }
        let _ = slint::quit_event_loop();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
    finish(failure);
}
