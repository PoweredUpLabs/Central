#![allow(dead_code, unused_imports)]
include!("support/cvs_blk_harness.rs");

/// Dewey: `CVS.BLK.210.305.DSK`
pub fn cvs_blk_210_305_delete_selected_block() {
    let _guard = lock_slint();
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();
    slint::spawn_local(async move {
        let window = open_editor(vec![text_prop("alpha", true)], vec![block("b0", 0, "")]);
        let bridge = window.global::<central_shell::CentralUiBridge>();
        let deleted = Rc::new(RefCell::new(String::new()));
        let deleted_cb = deleted.clone();
        bridge.on_delete_block(move |block_id| {
            *deleted_cb.borrow_mut() = block_id.to_string();
        });
        if !by_label(&window, "CVS.BLK.210.305.DSK").is_empty() {
            *slot.borrow_mut() = "delete shows on the row before the block menu opens".to_string();
        }
        // Anytype layout: per-block actions live in the block menu, opened from the
        // drag handle in the gutter (CVS.BLK.180.203.DSK), not as buttons on the row.
        let handle = by_label(&window, "CVS.BLK.180.203.DSK@b0#button");
        if handle.len() != 1 {
            *slot.borrow_mut() = format!("expected 1 block handle, found {}", handle.len());
        } else {
            handle[0].single_click(PointerEventButton::Left).await;
            let found = by_label(&window, "CVS.BLK.210.305.DSK@b0");
            if found.len() != 1 {
                *slot.borrow_mut() = format!("expected 1 Delete, found {}", found.len());
            } else {
                found[0].single_click(PointerEventButton::Left).await;
                if deleted.borrow().as_str() != "b0" {
                    *slot.borrow_mut() = format!("delete callback {:?}", deleted.borrow());
                }
            }
        }
        let _ = slint::quit_event_loop();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
    finish(failure);
}
