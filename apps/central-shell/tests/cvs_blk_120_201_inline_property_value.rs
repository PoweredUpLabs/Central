#![allow(dead_code, unused_imports)]
include!("support/cvs_blk_harness.rs");

/// Dewey: `CVS.BLK.120.201.DSK`
#[test]
fn cvs_blk_120_201_inline_property_value() {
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
        let found = by_label(&window, "CVS.BLK.120.201.DSK");
        if found.len() != 1 {
            *slot.borrow_mut() = format!("expected 1 property editor, found {}", found.len());
        } else if found[0].accessible_value().as_deref() != Some("alpha") {
            *slot.borrow_mut() = format!("property value {:?}", found[0].accessible_value());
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
            let callback = edited.borrow().clone();
            let value = found[0].accessible_value().unwrap_or_default().to_string();
            if !callback.contains("notes|text|") || !callback.contains('!') {
                if !value.contains('!') {
                    *slot.borrow_mut() =
                        format!("property edit callback {callback:?}, value {value:?}");
                }
            }
        }
        let _ = slint::quit_event_loop();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
    finish(failure);
}
