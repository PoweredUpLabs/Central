#![allow(dead_code, unused_imports)]
include!("support/cvs_blk_harness.rs");

/// Dewey: `CVS.BLK.110.203.DSK`
#[test]
fn cvs_blk_110_203_type_badge_mutation() {
    let _guard = lock_slint();
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();
    slint::spawn_local(async move {
        let window = open_editor(vec![text_prop("alpha", true)], vec![block("b0", 0, "")]);
        let bridge = window.global::<central_shell::CentralUiBridge>();
        let chosen = Rc::new(RefCell::new(String::new()));
        let chosen_cb = chosen.clone();
        bridge.on_change_object_type(move |_id, type_key| {
            *chosen_cb.borrow_mut() = type_key.to_string();
        });
        let found = by_label(&window, "CVS.BLK.110.203.DSK");
        if found.len() != 1 {
            *slot.borrow_mut() = format!("expected 1 type badge, found {}", found.len());
        } else {
            found[0].single_click(PointerEventButton::Left).await;
            if !bridge.get_type_picker_open() {
                *slot.borrow_mut() = "type picker stayed closed".to_string();
            } else {
                let note = by_label(&window, "CVS.BLK.110.203.DSK@option:note");
                if note.len() != 1 {
                    *slot.borrow_mut() = format!("expected note type, found {}", note.len());
                } else {
                    note[0].single_click(PointerEventButton::Left).await;
                    if chosen.borrow().as_str() != "note" {
                        *slot.borrow_mut() = format!("type callback {:?}", chosen.borrow());
                    } else if bridge.get_type_picker_open() {
                        *slot.borrow_mut() = "type picker stayed open".to_string();
                    }
                }
            }
        }
        let _ = slint::quit_event_loop();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
    finish(failure);
}
