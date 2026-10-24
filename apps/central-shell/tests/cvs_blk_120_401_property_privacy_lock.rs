#![allow(dead_code, unused_imports)]
include!("support/cvs_blk_harness.rs");

/// Dewey: `CVS.BLK.120.401.DSK`
#[test]
fn cvs_blk_120_401_property_privacy_lock() {
    let _guard = lock_slint();
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();
    slint::spawn_local(async move {
        let window = open_editor(vec![text_prop("alpha", true)], vec![block("b0", 0, "")]);
        let bridge = window.global::<central_shell::CentralUiBridge>();
        let toggled = Rc::new(RefCell::new(String::new()));
        let toggled_cb = toggled.clone();
        bridge.on_toggle_property_visibility(move |_id, key| {
            *toggled_cb.borrow_mut() = key.to_string();
        });
        let found = by_label(&window, "CVS.BLK.120.401.DSK");
        if found.len() != 1 {
            *slot.borrow_mut() = format!("expected 1 privacy lock, found {}", found.len());
        } else if found[0].accessible_value().as_deref() != Some("public") {
            *slot.borrow_mut() = format!("privacy value {:?}", found[0].accessible_value());
        } else {
            found[0].single_click(PointerEventButton::Left).await;
            if toggled.borrow().as_str() != "notes" {
                *slot.borrow_mut() = format!("privacy callback {:?}", toggled.borrow());
            }
        }
        let _ = slint::quit_event_loop();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
    finish(failure);
}
