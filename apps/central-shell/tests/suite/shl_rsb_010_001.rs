#![allow(dead_code, unused_imports)]
include!("support/cvs_blk_harness.rs");

/// Dewey: `SHL.RSB.010.001.DSK` — Zone 5, the right sidebar frame beside the
/// object page: 320px wide, one frame, one panel at a time, chosen by its mode.
pub fn shl_rsb_010_001_right_sidebar_frame() {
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
            let frame = || -> Result<ElementHandle, String> {
                let found = by_label(&window, "SHL.RSB.010.001.DSK");
                if found.len() != 1 {
                    return Err(format!(
                        "expected 1 right sidebar frame, found {}",
                        found.len()
                    ));
                }
                Ok(found.into_iter().next().unwrap())
            };

            let f = frame()?;
            if (f.size().width - 320.0).abs() > 0.5 {
                return Err(format!("frame width {}", f.size().width));
            }
            if f.accessible_value().as_deref() != Some("mode:properties") {
                return Err(format!("frame value {:?}", f.accessible_value()));
            }
            if by_label(&window, "CVS.BLK.130.101.DSK#groupbox").len() != 1
                || !by_label(&window, "CVS.BLK.160.101.DSK#groupbox").is_empty()
            {
                return Err("properties mode should show the properties panel only".into());
            }

            // Version history takes the properties panel's place in the same frame.
            bridge.set_version_history_open(true);
            let f = frame()?;
            if f.accessible_value().as_deref() != Some("mode:history") {
                return Err(format!(
                    "frame value with history {:?}",
                    f.accessible_value()
                ));
            }
            if (f.size().width - 320.0).abs() > 0.5 {
                return Err(format!("frame width with history {}", f.size().width));
            }
            if by_label(&window, "CVS.BLK.160.101.DSK#groupbox").len() != 1
                || !by_label(&window, "CVS.BLK.130.101.DSK#groupbox").is_empty()
            {
                return Err("history mode should show the history panel only".into());
            }

            // Closing history brings the properties panel back.
            bridge.set_version_history_open(false);
            if frame()?.accessible_value().as_deref() != Some("mode:properties") {
                return Err("closing history did not return to properties".into());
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
