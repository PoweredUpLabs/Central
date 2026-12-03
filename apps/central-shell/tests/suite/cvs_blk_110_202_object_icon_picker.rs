#![allow(dead_code, unused_imports)]
include!("support/cvs_blk_harness.rs");

/// Dewey: `CVS.BLK.110.202.DSK`
pub fn cvs_blk_110_202_object_icon_picker() {
    let _guard = lock_slint();
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();
    slint::spawn_local(async move {
        let window = open_editor(vec![text_prop("alpha", true)], vec![block("b0", 0, "")]);
        let bridge = window.global::<central_shell::CentralUiBridge>();
        let picked = Rc::new(RefCell::new(String::new()));
        let picked_cb = picked.clone();
        bridge.on_update_object_property(move |_id, key, _ty, value, _public| {
            if key.as_str() == "icon" {
                *picked_cb.borrow_mut() = value.to_string();
            }
        });
        let found = by_label(&window, "CVS.BLK.110.202.DSK");
        if found.len() != 1 {
            *slot.borrow_mut() = format!("expected 1 icon picker, found {}", found.len());
        } else {
            found[0].single_click(PointerEventButton::Left).await;
            if found[0].accessible_value().as_deref() != Some("open:star") {
                *slot.borrow_mut() =
                    format!("picker did not open: {:?}", found[0].accessible_value());
            } else {
                let choice = by_label(&window, "CVS.BLK.110.202.DSK@option:home");
                if choice.len() != 1 {
                    *slot.borrow_mut() = format!("expected home icon, found {}", choice.len());
                } else {
                    choice[0].single_click(PointerEventButton::Left).await;
                    if bridge.get_active_object_icon().as_str() != "home" {
                        *slot.borrow_mut() =
                            format!("icon stayed {}", bridge.get_active_object_icon());
                    } else if picked.borrow().as_str() != "home" {
                        *slot.borrow_mut() =
                            format!("icon property callback {:?}", picked.borrow());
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
