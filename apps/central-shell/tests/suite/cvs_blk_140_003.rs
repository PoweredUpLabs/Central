//! Dewey: `CVS.BLK.140.003.DSK` — a note is title-first, like Anytype's Page.

#![allow(dead_code, unused_imports)]
include!("support/cvs_blk_harness.rs");

fn value_of(element: &ElementHandle) -> String {
    element.accessible_value().unwrap_or_default().to_string()
}

/// Dewey: `CVS.BLK.140.003.DSK` — a Note opens with the title ("Untitled"
/// placeholder), description and properties above the body. The caret starts
/// in the title; Enter moves to the body. Pages keep the same chrome.
pub fn cvs_blk_140_003_note_leads_with_title_then_body() {
    let _guard = lock_slint();
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();
    slint::spawn_local(async move {
        let outcome: Result<(), String> = async {
            let window = open_editor(Vec::new(), vec![block("b0", 0, "")]);
            let bridge = window.global::<central_shell::CentralUiBridge>();
            let mut note = bridge.get_active_object();
            note.type_key = "note".into();
            note.type_name = "Note".into();
            note.title = "".into();
            bridge.set_active_object(note);
            slint::platform::update_timers_and_animations();

            let markers = by_label(&window, "CVS.BLK.140.003.DSK");
            if markers.len() != 1 {
                return Err(format!(
                    "expected one note-layout marker, found {}",
                    markers.len()
                ));
            }
            let value = value_of(&markers[0]);
            if !value.contains("title-first") || !value.contains("title:placeholder") {
                return Err(format!("note layout {value}"));
            }
            if !value.contains("description") || !value.contains("focus:title") {
                return Err(format!("note should focus the title: {value}"));
            }
            if !value.contains("enter:body") {
                return Err(format!("note should move Enter to the body: {value}"));
            }
            if by_label(&window, "CVS.BLK.110.205.DSK").is_empty() {
                return Err("a note hides the description".into());
            }
            if !by_label(&window, "CVS.BLK.140.002.DSK").is_empty() {
                return Err("a note shows a task checkbox".into());
            }

            let mut page = bridge.get_active_object();
            page.type_key = "page".into();
            page.type_name = "Page".into();
            page.title = "Named page".into();
            bridge.set_active_object(page);
            slint::platform::update_timers_and_animations();
            if !by_label(&window, "CVS.BLK.140.003.DSK").is_empty() {
                return Err("a page uses the note layout".into());
            }
            Ok(())
        }
        .await;
        if let Err(message) = outcome {
            *slot.borrow_mut() = message;
        }
        let _ = slint::quit_event_loop();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
    finish(failure);
}
