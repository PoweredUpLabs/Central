#![allow(dead_code, unused_imports)]
include!("support/cvs_blk_harness.rs");

/// Dewey: `CVS.BLK.120.201.DSK`
pub fn cvs_blk_120_201_inline_property_value() {
    let _guard = lock_slint();
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();
    slint::spawn_local(async move {
        let window = open_editor(vec![text_prop("alpha", true)], vec![block("b0", 0, "")]);
        let bridge = window.global::<central_shell::CentralUiBridge>();
        let edited = Rc::new(RefCell::new(String::new()));
        let edited_cb = edited.clone();
        bridge.on_update_object_property(move |_id, key, prop_type, value, is_public| {
            *edited_cb.borrow_mut() = format!("{key}|{prop_type}|{value}|{is_public}");
        });
        // Anytype layout: the value sits in the properties panel beside the page,
        // as a plain cell ("notes=alpha") with a text field inside it.
        let cell = by_label(&window, "CVS.BLK.120.201.DSK@notes=alpha");
        let input = by_label(&window, "CVS.BLK.120.201.DSK#textinput");
        if cell.len() != 1 || input.len() != 1 {
            *slot.borrow_mut() = format!(
                "expected 1 value cell and 1 input, found {} and {}",
                cell.len(),
                input.len()
            );
        } else {
            cell[0].single_click(PointerEventButton::Left).await;
            input[0].set_accessible_value("alpha!");
            let callback = edited.borrow().clone();
            if callback != "notes|text|alpha!|true" {
                *slot.borrow_mut() = format!("property edit callback {callback:?}");
            }
        }
        let _ = slint::quit_event_loop();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
    finish(failure);
}
