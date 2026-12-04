#![allow(dead_code, unused_imports)]
include!("support/cvs_blk_harness.rs");

fn prop(key: &str, prop_type: &str, value: &str, public: bool) -> central_shell::UiProperty {
    central_shell::UiProperty {
        key: key.into(),
        name: key.into(),
        prop_type: prop_type.into(),
        value: value.into(),
        is_public: public,
        target_object_id: String::new().into(),
        target_object_title: String::new().into(),
        ..Default::default()
    }
}

fn value_of(element: &ElementHandle) -> String {
    element.accessible_value().unwrap_or_default().to_string()
}

fn find_value(
    window: &central_shell::CentralShell,
    label: &str,
    value: &str,
) -> Option<ElementHandle> {
    by_label(window, label)
        .into_iter()
        .find(|e| value_of(e) == value)
}

/// Dewey: `CVS.BLK.140.002.DSK` — like Anytype, a task's page has a Done checkbox
/// before its title; ticking it saves `done` and strikes the title through.
/// Notes have no checkbox.
pub fn cvs_blk_140_002_task_done_checkbox() {
    let _guard = lock_slint();
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();
    slint::spawn_local(async move {
        let outcome: Result<(), String> = async {
            let window = open_editor(
                vec![prop("done", "checkbox", "false", false)],
                vec![block("b0", 0, "")],
            );
            let bridge = window.global::<central_shell::CentralUiBridge>();
            let saved = Rc::new(RefCell::new(String::new()));
            let saved_cb = saved.clone();
            bridge.on_update_object_property(move |_id, key, prop_type, value, public| {
                *saved_cb.borrow_mut() = format!("{key}|{prop_type}|{value}|{public}");
            });

            let boxes = by_label(&window, "CVS.BLK.140.002.DSK");
            if boxes.len() != 1 {
                return Err(format!("expected 1 task checkbox, found {}", boxes.len()));
            }
            if value_of(&boxes[0]) != "open" {
                return Err(format!("checkbox starts {:?}", value_of(&boxes[0])));
            }
            if !by_label(&window, "CVS.BLK.140.002.DSK-strike").is_empty() {
                return Err("open task title is struck through".into());
            }

            boxes[0].single_click(PointerEventButton::Left).await;
            if saved.borrow().as_str() != "done|checkbox|true|false" {
                return Err(format!("ticking saved {:?}", saved.borrow()));
            }

            // The vault reads back done = true.
            bridge.set_active_object_done(true);
            let boxes = by_label(&window, "CVS.BLK.140.002.DSK");
            if boxes.len() != 1 || value_of(&boxes[0]) != "done" {
                return Err("checkbox does not show done".into());
            }
            if by_label(&window, "CVS.BLK.140.002.DSK-strike").len() != 1 {
                return Err("done task title is not struck through".into());
            }

            boxes[0].single_click(PointerEventButton::Left).await;
            if saved.borrow().as_str() != "done|checkbox|false|false" {
                return Err(format!("unticking saved {:?}", saved.borrow()));
            }

            // A note has no checkbox.
            bridge.set_active_object_done(false);
            let mut note = bridge.get_active_object();
            note.type_key = "note".into();
            note.type_name = "Note".into();
            bridge.set_active_object(note);
            if !by_label(&window, "CVS.BLK.140.002.DSK").is_empty() {
                return Err("a note shows a task checkbox".into());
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

/// Dewey: `CVS.BLK.140.005.DSK` — like Anytype, a date property opens a calendar.
/// Picking a day, Today or Tomorrow saves that date; Clear empties it.
pub fn cvs_blk_140_005_due_date_calendar() {
    let _guard = lock_slint();
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();
    slint::spawn_local(async move {
        let outcome: Result<(), String> = async {
            let window = open_editor(
                vec![prop("due_date", "date", "", true)],
                vec![block("b0", 0, "")],
            );
            let bridge = window.global::<central_shell::CentralUiBridge>();
            bridge.set_today_year(2026);
            bridge.set_today_month(12);
            bridge.set_today_day(31);
            let saved = Rc::new(RefCell::new(String::new()));
            let saved_cb = saved.clone();
            bridge.on_update_object_property(move |_id, key, prop_type, value, public| {
                *saved_cb.borrow_mut() = format!("{key}|{prop_type}|{value}|{public}");
            });

            if !by_label(&window, "CVS.BLK.140.005.DSK").is_empty() {
                return Err("calendar is open before it is asked for".into());
            }
            let open = |window: &central_shell::CentralShell| {
                // Clicking a date value opens the calendar under it, as in Anytype.
                find_value(window, "CVS.BLK.120.201.DSK", "due_date=")
            };

            // Pick a day.
            open(&window)
                .ok_or("no date value in the properties panel")?
                .single_click(PointerEventButton::Left)
                .await;
            let cal = by_label(&window, "CVS.BLK.140.005.DSK");
            if cal.len() != 1 || value_of(&cal[0]) != "2026-12" {
                return Err(format!(
                    "calendar should open once on Dec 2026, got {:?}",
                    cal.iter().map(value_of).collect::<Vec<_>>()
                ));
            }
            let day = find_value(&window, "CVS.BLK.140.005.DSK-day", "2026-12-10")
                .ok_or("no Dec 10 cell")?;
            day.single_click(PointerEventButton::Left).await;
            if saved.borrow().as_str() != "due_date|date|2026-12-10|true" {
                return Err(format!("picking Dec 10 saved {:?}", saved.borrow()));
            }
            if !by_label(&window, "CVS.BLK.140.005.DSK").is_empty() {
                return Err("calendar stays open after a pick".into());
            }

            // Next month, then Tomorrow rolls over the year end.
            open(&window)
                .ok_or("date value gone")?
                .single_click(PointerEventButton::Left)
                .await;
            by_label(&window, "CVS.BLK.140.005.DSK-next")
                .into_iter()
                .next()
                .ok_or("no next-month button")?
                .single_click(PointerEventButton::Left)
                .await;
            let cal = by_label(&window, "CVS.BLK.140.005.DSK");
            if cal.len() != 1 || value_of(&cal[0]) != "2027-01" {
                return Err("next month did not move to Jan 2027".into());
            }
            by_label(&window, "CVS.BLK.140.005.DSK-Tomorrow")
                .into_iter()
                .next()
                .ok_or("no Tomorrow button")?
                .single_click(PointerEventButton::Left)
                .await;
            if saved.borrow().as_str() != "due_date|date|2027-01-01|true" {
                return Err(format!("Tomorrow saved {:?}", saved.borrow()));
            }

            // Today.
            open(&window)
                .ok_or("date value gone")?
                .single_click(PointerEventButton::Left)
                .await;
            by_label(&window, "CVS.BLK.140.005.DSK-Today")
                .into_iter()
                .next()
                .ok_or("no Today button")?
                .single_click(PointerEventButton::Left)
                .await;
            if saved.borrow().as_str() != "due_date|date|2026-12-31|true" {
                return Err(format!("Today saved {:?}", saved.borrow()));
            }

            // Clear.
            open(&window)
                .ok_or("date value gone")?
                .single_click(PointerEventButton::Left)
                .await;
            by_label(&window, "CVS.BLK.140.005.DSK-Clear")
                .into_iter()
                .next()
                .ok_or("no Clear button")?
                .single_click(PointerEventButton::Left)
                .await;
            if saved.borrow().as_str() != "due_date|date||true" {
                return Err(format!("Clear saved {:?}", saved.borrow()));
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
