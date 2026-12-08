#![allow(dead_code, unused_imports)]
include!("support/cvs_blk_harness.rs");

/// Dewey: `CVS.BLK.110.201.DSK`
#[test]
fn cvs_blk_110_201_editable_object_title() {
    let _guard = lock_slint();
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();
    slint::spawn_local(async move {
        let window = open_editor(vec![text_prop("alpha", true)], vec![block("b0", 0, "")]);
        let bridge = window.global::<central_shell::CentralUiBridge>();
        let seen = Rc::new(RefCell::new(String::new()));
        let seen_cb = seen.clone();
        bridge.on_update_object_title(move |_id, title| {
            *seen_cb.borrow_mut() = title.to_string();
        });
        let found = by_label(&window, "CVS.BLK.110.201.DSK");
        if found.len() != 1 {
            *slot.borrow_mut() = format!("expected 1 title field, found {}", found.len());
        } else if found[0].accessible_value().as_deref() != Some("Draft title") {
            *slot.borrow_mut() = format!("title value {:?}", found[0].accessible_value());
        } else {
            found[0].single_click(PointerEventButton::Left).await;
            window
                .window()
                .dispatch_event(slint::platform::WindowEvent::KeyPressed {
                    text: SharedString::from("!"),
                });
            window
                .window()
                .dispatch_event(slint::platform::WindowEvent::KeyReleased {
                    text: SharedString::from("!"),
                });
            let value = found[0].accessible_value().unwrap_or_default().to_string();
            let callback = seen.borrow().clone();
            if !value.contains('!') && !callback.contains('!') {
                *slot.borrow_mut() =
                    format!("title did not accept input, value {value:?}, callback {callback:?}");
            }
        }
        let _ = slint::quit_event_loop();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
    finish(failure);
}
