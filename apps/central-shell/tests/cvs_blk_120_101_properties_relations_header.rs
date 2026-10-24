#![allow(dead_code, unused_imports)]
include!("support/cvs_blk_harness.rs");

/// Dewey: `CVS.BLK.120.101.DSK`
#[test]
fn cvs_blk_120_101_properties_relations_header() {
    let _guard = lock_slint();
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();
    slint::spawn_local(async move {
        let window = open_editor(vec![text_prop("alpha", true)], vec![block("b0", 0, "")]);
        let found = by_label(&window, "CVS.BLK.120.101.DSK");
        if found.len() != 1 {
            *slot.borrow_mut() = format!("expected 1 properties header, found {}", found.len());
        } else if found[0].accessible_value().as_deref() != Some("properties:1") {
            *slot.borrow_mut() = format!("header value {:?}", found[0].accessible_value());
        }
        let _ = slint::quit_event_loop();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
    finish(failure);
}
