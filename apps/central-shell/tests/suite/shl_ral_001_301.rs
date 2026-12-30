//! Dewey: `SHL.RAL.001.301.DSK` — the right side rail's resize handle. It steps
//! one 64px column between 320 and 256, and narrower than that hides the rail.

#![allow(dead_code, unused_imports)]
include!("support/cvs_blk_harness.rs");

use slint::platform::{Key, WindowEvent};

pub fn shl_ral_001_301_right_rail_resize_handle() {
    let _guard = lock_slint();
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();
    slint::spawn_local(async move {
        let result: Result<(), String> = async {
            let window = open_editor(
                vec![text_prop("alpha", true)],
                vec![block("b0", 0, "First")],
            );
            let bridge = window.global::<central_shell::CentralUiBridge>();
            let handle = || -> Result<ElementHandle, String> {
                by_label(&window, "SHL.RAL.001.301.DSK")
                    .into_iter()
                    .find(|el| el.accessible_description().as_deref() != Some("left"))
                    .ok_or_else(|| "no resize handle".to_string())
            };
            let width = || -> f32 {
                by_label(&window, "SHL.RAL.040.001.DSK")
                    .first()
                    .map_or(0.0, |rail| rail.size().width)
            };
            let expect = |want: f32, step: &str| -> Result<(), String> {
                if (width() - want).abs() > 0.5 {
                    return Err(format!("{step}: rail is {}px, not {want}px", width()));
                }
                Ok(())
            };

            expect(320.0, "start")?;
            handle()?.invoke_accessible_decrement_action();
            expect(256.0, "one column narrower")?;
            handle()?.invoke_accessible_increment_action();
            expect(320.0, "one column wider")?;

            // With focus on the grip, the arrow keys move one column.
            handle()?.single_click(PointerEventButton::Left).await;
            for (key, want, step) in [
                (Key::RightArrow, 256.0, "Right arrow"),
                (Key::LeftArrow, 320.0, "Left arrow"),
            ] {
                let text: SharedString = key.into();
                window
                    .window()
                    .dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
                window
                    .window()
                    .dispatch_event(WindowEvent::KeyReleased { text });
                expect(want, step)?;
            }

            // Below the panel's smallest width the rail hides.
            handle()?.invoke_accessible_decrement_action();
            handle()?.invoke_accessible_decrement_action();
            if bridge.get_object_properties_open() {
                return Err("rail still open below its smallest width".into());
            }
            Ok(())
        }
        .await;
        if let Err(e) = result {
            *slot.borrow_mut() = e;
        }
        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
    let failure = failure.borrow();
    assert!(failure.is_empty(), "{failure}");
}

/// The left rail's grip stays at 256: it does not widen, and narrower than that hides the rail.
pub fn shl_ral_001_301_left_rail_resize_handle() {
    let _guard = lock_slint();
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();
    slint::spawn_local(async move {
        let result: Result<(), String> = async {
            let window = open_editor(
                vec![text_prop("alpha", true)],
                vec![block("b0", 0, "First")],
            );
            let bridge = window.global::<central_shell::CentralUiBridge>();
            let handle = || -> Result<ElementHandle, String> {
                by_label(&window, "SHL.RAL.001.301.DSK")
                    .into_iter()
                    .find(|el| el.accessible_description().as_deref() == Some("left"))
                    .ok_or_else(|| "no left resize handle".to_string())
            };
            if bridge.get_space_sidebar_collapsed() {
                return Err("left rail starts hidden".into());
            }
            handle()?.invoke_accessible_increment_action();
            if bridge.get_space_sidebar_collapsed() {
                return Err("wider hid the rail".into());
            }
            handle()?.invoke_accessible_decrement_action();
            if !bridge.get_space_sidebar_collapsed() {
                return Err("narrower than 256 should hide the rail".into());
            }
            Ok(())
        }
        .await;
        if let Err(e) = result {
            *slot.borrow_mut() = e;
        }
        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
    let failure = failure.borrow();
    assert!(failure.is_empty(), "{failure}");
}
