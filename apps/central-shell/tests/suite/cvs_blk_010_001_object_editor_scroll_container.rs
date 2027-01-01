#![allow(dead_code, unused_imports)]
include!("support/cvs_blk_harness.rs");

/// Dewey: `CVS.BLK.010.001.DSK`
pub fn cvs_blk_010_001_object_editor_scroll_container() {
    let _guard = lock_slint();
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();
    slint::spawn_local(async move {
        let window = open_editor(vec![], vec![block("b0", 0, "Hi")]);
        let found = by_label(&window, "CVS.BLK.010.001.DSK@scroll");
        if found.len() != 1 {
            *slot.borrow_mut() = format!("expected 1 scroll container, found {}", found.len());
        } else if found[0].accessible_value().as_deref() != Some("scroll") {
            *slot.borrow_mut() = format!("scroll value {:?}", found[0].accessible_value());
        } else if found[0].size().width < 100.0 || found[0].size().height < 100.0 {
            *slot.borrow_mut() = format!(
                "scroll size {}x{}",
                found[0].size().width,
                found[0].size().height
            );
        }
        let _ = slint::quit_event_loop();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
    finish(failure);
}
