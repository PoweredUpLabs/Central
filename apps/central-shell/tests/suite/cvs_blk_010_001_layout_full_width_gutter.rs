#![allow(dead_code, unused_imports)]
include!("support/cvs_blk_harness.rs");

/// Figma 1660:24152 — at layout width 100% the header sits 112px into the canvas, block text 32px further.
pub fn cvs_blk_010_001_layout_full_width_gutter() {
    let _guard = lock_slint();
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();
    slint::spawn_local(async move {
        let window = open_editor(vec![text_prop("alpha", true)], vec![block("b0", 0, "Line")]);
        let bridge = window.global::<central_shell::CentralUiBridge>();
        bridge.set_editor_layout_width(100.0);
        bridge.set_editor_full_width(true);
        // The frame's own size.
        window
            .window()
            .set_size(slint::LogicalSize::new(2560.0, 1440.0));
        slint::platform::update_timers_and_animations();
        let canvas = by_label(&window, "CVS.BLK.010.001.DSK");
        let icon = by_label(&window, "CVS.BLK.110.202.DSK");
        let block = by_label(&window, "CVS.BLK.210.301.DSK");
        if canvas.len() != 1 || icon.len() != 1 || block.len() != 1 {
            *slot.borrow_mut() = format!(
                "canvas {} icon {} block {}",
                canvas.len(),
                icon.len(),
                block.len()
            );
        } else {
            let left = canvas[0].absolute_position().x;
            let inset = icon[0].absolute_position().x - left;
            let text = block[0].absolute_position().x - left;
            if (inset - 112.0).abs() > 0.5 || (text - 144.0).abs() > 2.0 {
                *slot.borrow_mut() =
                    format!("expected header 112 and text 144 in, got {inset} and {text}");
            }
        }
        let _ = slint::quit_event_loop();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
    finish(failure);
}
