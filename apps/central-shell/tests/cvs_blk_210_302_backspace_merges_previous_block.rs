#![allow(dead_code, unused_imports)]
include!("support/cvs_blk_harness.rs");

/// Dewey: `CVS.BLK.210.302.DSK`
#[test]
fn cvs_blk_210_302_backspace_merges_previous_block() {
    let _guard = lock_slint();
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();
    slint::spawn_local(async move {
        let window = open_editor(
            vec![text_prop("alpha", true)],
            vec![block("b0", 0, "Hello"), block("b1", 1, "")],
        );
        let bridge = window.global::<central_shell::CentralUiBridge>();
        let merged = Rc::new(RefCell::new(-1));
        let merged_cb = merged.clone();
        bridge.on_merge_with_previous_block(move |index| {
            *merged_cb.borrow_mut() = index;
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
            if *merged.borrow() != 1 {
                *slot.borrow_mut() = format!("merge index {}", merged.borrow());
            }
        }
        let _ = slint::quit_event_loop();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
    finish(failure);
}
