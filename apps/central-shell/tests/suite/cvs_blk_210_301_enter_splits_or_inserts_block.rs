#![allow(dead_code, unused_imports)]
include!("support/cvs_blk_harness.rs");

/// Dewey: `CVS.BLK.210.301.DSK`
pub fn cvs_blk_210_301_enter_splits_or_inserts_block() {
    let _guard = lock_slint();
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();
    slint::spawn_local(async move {
        let window = open_editor(
            vec![text_prop("alpha", true)],
            vec![block("b0", 0, "Hello")],
        );
        let bridge = window.global::<central_shell::CentralUiBridge>();
        // Every Enter-driven call, in order: ("enter", block id) from the editor
        // intent path and ("legacy-split", block id) from the old callback.
        let calls = Rc::new(RefCell::new(Vec::<(String, String)>::new()));
        let enter_cb = calls.clone();
        bridge.on_editor_intent(move |action, arg1, _arg2, _arg3| {
            if action.as_str() == "enter" {
                enter_cb
                    .borrow_mut()
                    .push(("enter".to_string(), arg1.to_string()));
            }
        });
        let legacy_cb = calls.clone();
        bridge.on_split_or_insert_block(move |after_id| {
            legacy_cb
                .borrow_mut()
                .push(("legacy-split".to_string(), after_id.to_string()));
        });
        let found = by_label(&window, "CVS.BLK.210.301.DSK");
        if found.len() != 1 {
            *slot.borrow_mut() = format!("expected 1 block field, found {}", found.len());
        } else {
            found[0].single_click(PointerEventButton::Left).await;
            let enter = SharedString::from(slint::platform::Key::Return);
            window
                .window()
                .dispatch_event(slint::platform::WindowEvent::KeyPressed {
                    text: enter.clone(),
                });
            window
                .window()
                .dispatch_event(slint::platform::WindowEvent::KeyReleased { text: enter });
            // Regression: one Enter used to fire both paths and add two blocks.
            let seen = calls.borrow().clone();
            if seen != vec![("enter".to_string(), "b0".to_string())] {
                *slot.borrow_mut() = format!("expected exactly one enter for b0, saw {seen:?}");
            }
        }
        let _ = slint::quit_event_loop();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
    finish(failure);
}
