#![allow(dead_code, unused_imports)]
include!("support/sprint18_harness.rs");

use slint::platform::PointerEventButton;
use ui_bridge::{BlockKind, BlockNode};

/// Dewey: `CVS.BLK.230.203.DSK`
#[test]
fn cvs_blk_230_203() {
    let _guard = lock_slint();
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();
    slint::spawn_local(async move {
        let mut editor = BlockTreeStateMachine::new();
        editor
            .append_block(BlockNode::with_id(
                "h-intro",
                BlockKind::Heading {
                    level: 1,
                    text: "Intro".to_string(),
                },
            ))
            .unwrap();
        editor
            .append_block(BlockNode::with_id(
                "h-detail",
                BlockKind::Heading {
                    level: 2,
                    text: "Detail".to_string(),
                },
            ))
            .unwrap();
        editor
            .append_block(BlockNode::with_id(
                "toc",
                BlockKind::TableOfContents { depth: 2 },
            ))
            .unwrap();
        editor
            .append_block(BlockNode::with_id(
                "cols",
                BlockKind::Columns {
                    left: "Left page".to_string(),
                    right: "Right page".to_string(),
                },
            ))
            .unwrap();
        let editor = persisted(&mut editor);
        let window = show(&editor);
        let digest = match label_value(&window, "CVS.BLK.230.203.DSK#list") {
            Ok(value) => value,
            Err(err) => {
                *slot.borrow_mut() = err;
                let _ = slint::quit_event_loop();
                return;
            }
        };
        if !digest.contains("1:h-intro:Intro")
            || !digest.contains("2:h-detail:Detail")
            || !digest.contains("columns|closed|Left page|Right page")
            || !digest.ends_with("focus:")
        {
            *slot.borrow_mut() = format!("structure digest {digest}");
            let _ = slint::quit_event_loop();
            return;
        }
        let left = by_label(&window, "CVS.BLK.230.203.DSK@left:*");
        let right = by_label(&window, "CVS.BLK.230.203.DSK@right:*");
        if left.len() != 1 || right.len() != 1 {
            *slot.borrow_mut() = format!("columns left {} right {}", left.len(), right.len());
            let _ = slint::quit_event_loop();
            return;
        }
        let left_pos = left[0].absolute_position();
        let right_pos = right[0].absolute_position();
        if left[0].accessible_value().as_deref() != Some("left:Left page")
            || right[0].accessible_value().as_deref() != Some("right:Right page")
            || left_pos.x >= right_pos.x
            || (left_pos.y - right_pos.y).abs() > 4.0
        {
            *slot.borrow_mut() = format!(
                "columns placed left ({}, {}) right ({}, {})",
                left_pos.x, left_pos.y, right_pos.x, right_pos.y
            );
            let _ = slint::quit_event_loop();
            return;
        }

        let toc = by_label(&window, "CVS.BLK.230.203.DSK@toc:h-intro");
        if toc.len() != 1 {
            *slot.borrow_mut() = format!("expected one toc entry, found {}", toc.len());
        } else {
            toc[0].single_click(PointerEventButton::Left).await;
            let digest = label_value(&window, "CVS.BLK.230.203.DSK#list").unwrap_or_default();
            if !digest.contains("focus:h-intro") {
                *slot.borrow_mut() = format!("toc focus digest {digest}");
            }
        }
        let _ = slint::quit_event_loop();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
    finish(failure);
}
