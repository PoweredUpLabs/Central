#![allow(dead_code, unused_imports)]
include!("support/cvs_blk_harness.rs");

use slint::platform::{Key, WindowEvent};

fn key_down(window: &central_shell::CentralShell, text: SharedString) {
    window
        .window()
        .dispatch_event(WindowEvent::KeyPressed { text });
}

fn key_up(window: &central_shell::CentralShell, text: SharedString) {
    window
        .window()
        .dispatch_event(WindowEvent::KeyReleased { text });
}

/// Ctrl+Shift+R, dispatched as in `shl_top_150_201`.
fn ctrl_shift_r(window: &central_shell::CentralShell) {
    let control: SharedString = Key::Control.into();
    let shift: SharedString = Key::Shift.into();
    key_down(window, control.clone());
    key_down(window, shift.clone());
    key_down(window, SharedString::from("R"));
    key_up(window, SharedString::from("R"));
    key_up(window, shift);
    key_up(window, control);
}

/// Dewey: `SHL.RSB.110.301.DSK` — the object page's Properties button (Lucide
/// `info`) and Ctrl+Shift+R open and close the right sidebar.
pub fn shl_rsb_110_301_properties_toggle_and_ctrl_shift_r() {
    let _guard = lock_slint();
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();
    slint::spawn_local(async move {
        let result: Result<(), String> = async {
            let window = open_editor(
                vec![text_prop("alpha", true)],
                vec![block("b0", 0, "First"), block("b1", 1, "Second")],
            );
            let bridge = window.global::<central_shell::CentralUiBridge>();
            let toggle = || -> Result<ElementHandle, String> {
                let found = by_label(&window, "SHL.RSB.110.301.DSK");
                if found.len() != 1 {
                    return Err(format!(
                        "expected 1 Properties button, found {}",
                        found.len()
                    ));
                }
                Ok(found.into_iter().next().unwrap())
            };
            let expect = |open: bool, step: &str| -> Result<(), String> {
                let want = if open { "panel:open" } else { "panel:closed" };
                let have = toggle()?.accessible_value().unwrap_or_default();
                if have.as_str() != want || bridge.get_object_properties_open() != open {
                    return Err(format!(
                        "{step}: button {have}, object_properties_open {}",
                        bridge.get_object_properties_open()
                    ));
                }
                let frames = by_label(&window, "SHL.RSB.010.001.DSK").len();
                if frames != usize::from(open) {
                    return Err(format!("{step}: {frames} right sidebar frames"));
                }
                Ok(())
            };

            if !by_label(&window, "CVS.BLK.130.101.DSK@panel:open").is_empty()
                || !by_label(&window, "CVS.BLK.130.101.DSK@panel:closed").is_empty()
            {
                return Err("the old CVS.BLK.130.101 toggle is still on the page".into());
            }

            // Click closes and reopens.
            expect(true, "start")?;
            toggle()?.single_click(PointerEventButton::Left).await;
            expect(false, "after click")?;
            toggle()?.single_click(PointerEventButton::Left).await;
            expect(true, "after second click")?;

            // Ctrl+Shift+R while typing in a block bubbles up to the page.
            let fields: Vec<_> =
                ElementHandle::find_by_element_id(&window, "ObjectPageEditor::block-text-input")
                    .collect();
            if fields.len() != 2 {
                return Err(format!("expected 2 block fields, found {}", fields.len()));
            }
            fields[0].single_click(PointerEventButton::Left).await;
            ctrl_shift_r(&window);
            expect(false, "Ctrl+Shift+R in a block")?;
            ctrl_shift_r(&window);
            expect(true, "second Ctrl+Shift+R in a block")?;

            // With version history open, the button closes the frame; the next press
            // opens Properties.
            bridge.set_version_history_open(true);
            if toggle()?.accessible_value().as_deref() != Some("panel:open") {
                return Err("button not pressed while history shows".into());
            }
            toggle()?.single_click(PointerEventButton::Left).await;
            if bridge.get_version_history_open() || bridge.get_object_properties_open() {
                return Err("button did not close the frame from history".into());
            }
            expect(false, "closed from history")?;
            toggle()?.single_click(PointerEventButton::Left).await;
            expect(true, "reopened after history")?;
            let mode = by_label(&window, "SHL.RSB.010.001.DSK")[0]
                .accessible_value()
                .unwrap_or_default();
            if mode.as_str() != "mode:properties" {
                return Err(format!("reopened in {mode}"));
            }

            // The top bar handles the chord on an object page ...
            window.invoke_focus_topbar();
            ctrl_shift_r(&window);
            expect(false, "Ctrl+Shift+R from the top bar")?;
            ctrl_shift_r(&window);
            expect(true, "second Ctrl+Shift+R from the top bar")?;

            // ... and does nothing on a screen without an object page.
            bridge.set_active_view_mode(SharedString::from("query_view"));
            window.invoke_focus_topbar();
            ctrl_shift_r(&window);
            if !bridge.get_object_properties_open() {
                return Err("Ctrl+Shift+R changed the sidebar without an object page".into());
            }
            Ok(())
        }
        .await;
        if let Err(message) = result {
            *slot.borrow_mut() = message;
        }
        let _ = slint::quit_event_loop();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
    finish(failure);
}
