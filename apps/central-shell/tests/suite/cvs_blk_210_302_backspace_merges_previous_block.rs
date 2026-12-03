#![allow(dead_code, unused_imports)]
include!("support/cvs_blk_harness.rs");

/// Dewey: `CVS.BLK.210.302.DSK`
pub fn cvs_blk_210_302_backspace_merges_previous_block() {
    let _guard = lock_slint();
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();
    slint::spawn_local(async move {
        let window = open_editor(
            vec![text_prop("alpha", true)],
            vec![block("b0", 0, "Hello"), block("b1", 1, "")],
        );
        let bridge = window.global::<central_shell::CentralUiBridge>();
        // Every Backspace-driven call: ("backspace-start", block id) from the editor
        // intent path and ("legacy-merge", index) from the old callback.
        let calls = Rc::new(RefCell::new(Vec::<(String, String)>::new()));
        let intent_cb = calls.clone();
        bridge.on_editor_intent(move |action, arg1, _arg2, _arg3| {
            if action.as_str() == "backspace-start" {
                intent_cb
                    .borrow_mut()
                    .push(("backspace-start".to_string(), arg1.to_string()));
            }
        });
        let legacy_cb = calls.clone();
        bridge.on_merge_with_previous_block(move |index| {
            legacy_cb
                .borrow_mut()
                .push(("legacy-merge".to_string(), index.to_string()));
        });
        let fields: Vec<_> =
            ElementHandle::find_by_element_id(&window, "ObjectPageEditor::block-text-input")
                .collect();
        if fields.len() != 2 {
            *slot.borrow_mut() = format!("expected 2 block fields, found {}", fields.len());
        } else {
            fields[1].single_click(PointerEventButton::Left).await;
            let key = SharedString::from(slint::platform::Key::Backspace);
            window
                .window()
                .dispatch_event(slint::platform::WindowEvent::KeyPressed { text: key.clone() });
            window
                .window()
                .dispatch_event(slint::platform::WindowEvent::KeyReleased { text: key });
            // Regression: one Backspace used to merge twice.
            let seen = calls.borrow().clone();
            if seen != vec![("backspace-start".to_string(), "b1".to_string())] {
                *slot.borrow_mut() =
                    format!("expected exactly one backspace-start for b1, saw {seen:?}");
            }
        }
        let _ = slint::quit_event_loop();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
    finish(failure);
}
