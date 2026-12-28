//! Dewey: `CVS.BLK.140.003.DSK` — a note is title-first, like Anytype's Page.

#![allow(dead_code, unused_imports)]
include!("support/cvs_blk_harness.rs");

use slint::platform::Key;

fn value_of(element: &ElementHandle) -> String {
    element.accessible_value().unwrap_or_default().to_string()
}

fn press(window: &central_shell::CentralShell, text: SharedString) {
    window
        .window()
        .dispatch_event(slint::platform::WindowEvent::KeyPressed { text: text.clone() });
    window
        .window()
        .dispatch_event(slint::platform::WindowEvent::KeyReleased { text });
    slint::platform::update_timers_and_animations();
}

fn type_text(window: &central_shell::CentralShell, text: &str) {
    for ch in text.chars() {
        press(window, SharedString::from(ch.to_string()));
    }
}

fn note(id: &str, title: &str) -> central_shell::UiObjectCard {
    let mut card = card();
    card.id = id.into();
    card.type_key = "note".into();
    card.type_name = "Note".into();
    card.title = title.into();
    card.status = "".into();
    card.priority = "".into();
    card
}

/// Dewey: `CVS.BLK.140.003.DSK` — a Note opens with the title ("Untitled"
/// placeholder), description and properties above the body. Like Anytype, only a
/// new note with no title puts the caret in the title; typing lands there, and
/// Enter moves the caret to the body. A named note opens without taking focus.
pub fn cvs_blk_140_003_note_leads_with_title_then_body() {
    let _guard = lock_slint();
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();
    slint::spawn_local(async move {
        let outcome: Result<(), String> = async {
            let window = open_editor(Vec::new(), vec![block("b0", 0, "")]);
            let bridge = window.global::<central_shell::CentralUiBridge>();
            let marker = |window: &central_shell::CentralShell| -> Result<String, String> {
                let markers = by_label(window, "CVS.BLK.140.003.DSK");
                if markers.len() != 1 {
                    return Err(format!(
                        "expected one note-layout marker, found {}",
                        markers.len()
                    ));
                }
                Ok(value_of(&markers[0]))
            };
            let field =
                |window: &central_shell::CentralShell, label: &str| -> Result<String, String> {
                    let found = by_label(window, label);
                    if found.len() != 1 {
                        return Err(format!("expected one {label}, found {}", found.len()));
                    }
                    Ok(value_of(&found[0]))
                };

            // A note that already has a name opens without taking the caret.
            bridge.set_active_object(note("named", "Kept"));
            slint::platform::update_timers_and_animations();
            let named = marker(&window)?;
            if named.contains("focus:title") {
                return Err(format!("a named note took focus: {named}"));
            }

            // A new note: title-first, description shown, no task checkbox, and the
            // caret really is in the title.
            bridge.set_active_object(note("fresh", ""));
            slint::platform::update_timers_and_animations();
            let fresh = marker(&window)?;
            if !fresh.contains("title-first")
                || !fresh.contains("title:placeholder")
                || !fresh.contains("focus:title")
            {
                return Err(format!("new note layout {fresh}"));
            }
            if by_label(&window, "CVS.BLK.110.205.DSK").is_empty() {
                return Err("a note hides the description".into());
            }
            if !by_label(&window, "CVS.BLK.140.002.DSK").is_empty() {
                return Err("a note shows a task checkbox".into());
            }
            if !fresh.contains("description:shown") {
                return Err(format!("description should show by default: {fresh}"));
            }
            // Figma 1100:15728: the empty body says what to do.
            if by_label(&window, "CVS.BLK.180.201.DSK@hint").len() != 1 {
                return Err("a new note's empty body has no hint".into());
            }
            type_text(&window, "Idea");
            let title = field(&window, "CVS.BLK.110.201.DSK")?;
            if title != "Idea" {
                return Err(format!("typing went to the title, got {title:?}"));
            }

            press(&window, SharedString::from(Key::Return));
            let after_enter = marker(&window)?;
            if !after_enter.contains("focus:b0") {
                return Err(format!(
                    "Enter from the title should focus the first paragraph: {after_enter}"
                ));
            }
            type_text(&window, "Body");
            let body = field(&window, "CVS.BLK.210.301.DSK")?;
            let title = field(&window, "CVS.BLK.110.201.DSK")?;
            if !body.contains("Body") || title != "Idea" {
                return Err(format!(
                    "after Enter typing should land in the body: body {body:?}, title {title:?}"
                ));
            }

            if !by_label(&window, "CVS.BLK.180.201.DSK@hint").is_empty() {
                return Err("the hint stayed after typing in the body".into());
            }

            // SHL.RAL.320.205 (#198): a type can hide the description line.
            bridge.set_editor_description_visible(false);
            slint::platform::update_timers_and_animations();
            if !by_label(&window, "CVS.BLK.110.205.DSK").is_empty() {
                return Err("a hidden description still shows".into());
            }
            let hidden = marker(&window)?;
            if !hidden.contains("description:hidden") {
                return Err(format!(
                    "note layout should say the description is hidden: {hidden}"
                ));
            }
            bridge.set_editor_description_visible(true);
            slint::platform::update_timers_and_animations();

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
