#![allow(dead_code, unused_imports)]
include!("support/cvs_blk_harness.rs");

/// Figma 1660:24152 — at layout width 100% the header stays 64px in and block text 32px further.
pub fn cvs_blk_010_001_layout_full_width_gutter() {
    let _guard = lock_slint();
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();
    slint::spawn_local(async move {
        let window = open_editor(vec![text_prop("alpha", true)], vec![block("b0", 0, "Line")]);
        let bridge = window.global::<central_shell::CentralUiBridge>();
        bridge.set_editor_layout_width(100.0);
        bridge.set_editor_full_width(true);
        let layout = by_label(&window, "CVS.BLK.010.001.DSK@layout:full*");
        if layout.len() != 1 {
            *slot.borrow_mut() = format!("expected layout group, found {}", layout.len());
        } else {
            let value = layout[0].accessible_value().unwrap_or_default().to_string();
            let inset = value
                .split("header-inset:")
                .nth(1)
                .and_then(|part| part.split('|').next())
                .and_then(|n| n.parse::<f32>().ok());
            let Some(inset) = inset else {
                *slot.borrow_mut() = format!("layout value missing header-inset: {value}");
                let _ = slint::quit_event_loop();
                return;
            };
            if (inset - 64.0).abs() > 0.5 {
                *slot.borrow_mut() = format!("expected header-inset 64, got {inset} ({value})");
            }
            let icon = by_label(&window, "CVS.BLK.110.202.DSK");
            let block = by_label(&window, "CVS.BLK.210.301.DSK");
            if icon.len() != 1 || block.len() != 1 {
                *slot.borrow_mut() = format!("icon {} block {}", icon.len(), block.len());
            } else {
                let icon_l = icon[0].absolute_position().x;
                let block_l = block[0].absolute_position().x;
                let delta = block_l - icon_l;
                if (delta - 32.0).abs() > 2.0 {
                    *slot.borrow_mut() =
                        format!("expected block text 32px right of icon, got {delta}");
                }
            }
        }
        let _ = slint::quit_event_loop();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
    finish(failure);
}
