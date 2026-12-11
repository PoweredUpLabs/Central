//! Dewey: `CVS.BLK.140.003.DSK` — a note is title-first, like Anytype's Page.

#![allow(dead_code, unused_imports)]
include!("support/cvs_blk_harness.rs");

use slint::platform::Key;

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
            if by_label(&window, "CVS.BLK.110.205.DSK").is_empty() {
                return Err("a note hides the description".into());
            }
            if !by_label(&window, "CVS.BLK.140.002.DSK").is_empty() {
                return Err("a note shows a task checkbox".into());
            }
            if !value.contains("description:shown") {
                return Err(format!("description should show by default: {value}"));
            }
            // SHL.RSB.320.205 (#198): a type can hide the description line.
            bridge.set_editor_description_visible(false);
            slint::platform::update_timers_and_animations();
            if !by_label(&window, "CVS.BLK.110.205.DSK").is_empty() {
                return Err("a hidden description still shows".into());
            }
            let hidden = value_of(&by_label(&window, "CVS.BLK.140.003.DSK")[0]);
            if !hidden.contains("description:hidden") {
                return Err(format!(
                    "note layout should say the description is hidden: {hidden}"
                ));
            }
            bridge.set_editor_description_visible(true);
            slint::platform::update_timers_and_animations();

            let title = by_label(&window, "CVS.BLK.110.201.DSK");
            if title.len() != 1 {
                return Err(format!("expected one title field, found {}", title.len()));
            }
            title[0].single_click(PointerEventButton::Left).await;
            let body = by_label(&window, "CVS.BLK.210.301.DSK");
            if body.len() != 1 {
                return Err(format!(
                    "expected one first paragraph, found {}",
                    body.len()
                ));
            }
            body[0].single_click(PointerEventButton::Left).await;
            slint::platform::update_timers_and_animations();
            title[0].single_click(PointerEventButton::Left).await;
            slint::platform::update_timers_and_animations();
            let after_title = value_of(&by_label(&window, "CVS.BLK.140.003.DSK")[0]);
            if !after_title.contains("focus:title") {
                return Err(format!(
                    "clicking the title should put focus back on it: {after_title}"
                ));
            }
            let enter = SharedString::from(Key::Return);
            window
                .window()
                .dispatch_event(slint::platform::WindowEvent::KeyPressed {
                    text: enter.clone(),
                });
            window
                .window()
                .dispatch_event(slint::platform::WindowEvent::KeyReleased { text: enter });
            slint::platform::update_timers_and_animations();
            let after_enter = value_of(&by_label(&window, "CVS.BLK.140.003.DSK")[0]);
            if !after_enter.contains("focus:b0") {
                return Err(format!(
                    "Enter from the title should focus the first paragraph: {after_enter}"
                ));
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
