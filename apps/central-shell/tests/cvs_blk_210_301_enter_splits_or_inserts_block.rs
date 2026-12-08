#![allow(dead_code, unused_imports)]
include!("support/cvs_blk_harness.rs");

/// Dewey: `CVS.BLK.210.301.DSK`
#[test]
fn cvs_blk_210_301_enter_splits_or_inserts_block() {
    let _guard = lock_slint();
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();
    slint::spawn_local(async move {
        let window = open_editor(
            vec![text_prop("alpha", true)],
            vec![block("b0", 0, "Hello")],
        );
        let bridge = window.global::<central_shell::CentralUiBridge>();
        let split = Rc::new(RefCell::new(String::new()));
        let split_cb = split.clone();
        bridge.on_split_or_insert_block(move |after_id| {
            *split_cb.borrow_mut() = after_id.to_string();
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
            if split.borrow().as_str() != "b0" {
                *slot.borrow_mut() = format!("split callback {:?}", split.borrow());
            }
        }
        let _ = slint::quit_event_loop();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
    finish(failure);
}
