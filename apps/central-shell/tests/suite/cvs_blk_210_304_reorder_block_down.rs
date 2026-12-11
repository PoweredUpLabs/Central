#![allow(dead_code, unused_imports)]
include!("support/cvs_blk_harness.rs");

/// Dewey: `CVS.BLK.210.304.DSK`
pub fn cvs_blk_210_304_reorder_block_down() {
    let _guard = lock_slint();
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();
    slint::spawn_local(async move {
        let window = open_editor(
            vec![text_prop("alpha", true)],
            vec![block("b0", 0, "A"), block("b1", 1, "B")],
        );
        let bridge = window.global::<central_shell::CentralUiBridge>();
        let moved = Rc::new(RefCell::new((-1, -1)));
        let moved_cb = moved.clone();
        bridge.on_reorder_block(move |from_index, to_index| {
            *moved_cb.borrow_mut() = (from_index, to_index);
        });
        if !by_label(&window, "CVS.BLK.210.304.DSK").is_empty() {
            *slot.borrow_mut() =
                "move down shows on the row before the block menu opens".to_string();
        }
        // Anytype layout: per-block actions live in the block menu, opened from the
        // drag handle in the gutter (CVS.BLK.180.203.DSK), not as buttons on the row.
        let handle = by_label(&window, "CVS.BLK.180.203.DSK@b0#button");
        if handle.len() != 1 {
            *slot.borrow_mut() = format!("expected 1 block handle, found {}", handle.len());
        } else {
            handle[0].single_click(PointerEventButton::Left).await;
            let found = by_label(&window, "CVS.BLK.210.304.DSK@down");
            if found.len() != 1 {
                *slot.borrow_mut() = format!("expected 1 Move down, found {}", found.len());
            } else {
                found[0].single_click(PointerEventButton::Left).await;
                if *moved.borrow() != (0, 1) {
                    *slot.borrow_mut() = format!("reorder callback {:?}", moved.borrow());
                } else if !by_label(&window, "CVS.BLK.210.304.DSK").is_empty() {
                    *slot.borrow_mut() = "block menu stayed open".to_string();
                }
            }
        }
        let _ = slint::quit_event_loop();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
    finish(failure);
}
