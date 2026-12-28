//! Dewey: `SHL.TOP.020.001.DSK` — the status bar was removed (Powerline, 2026-12-28).
//! The word and task count it showed is still worked out, for when it has a home.

use i_slint_backend_testing::ElementHandle;
use slint::ComponentHandle;

fn block(kind: &str, text: &str, checked: bool) -> ui_bridge::UiBlock {
    ui_bridge::UiBlock {
        id: text.into(),
        index: 0,
        block_type: kind.into(),
        text: text.into(),
        checked,
        meta: String::new(),
        depth: 1,
    }
}

pub fn shl_top_020_001_status_bar() {
    assert_eq!(
        central_shell::object_stats_label(&[
            block("paragraph", "Ship the status bar today", false),
            block("todo", "Write tests", false),
            block("todo", "Merge it", true),
        ]),
        "9 words · 1 task open"
    );

    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    slint::spawn_local(async move {
        let window = central_shell::CentralShell::new().expect("shell window");
        window
            .window()
            .set_size(slint::LogicalSize::new(1440.0, 900.0));
        window.show().unwrap();
        let bridge = window.global::<central_shell::CentralUiBridge>();
        bridge.set_status_object_stats("412 words · 2 tasks open".into());
        bridge.set_active_view_mode("object_editor".into());
        for gone in [
            "SHL.TOP.020.001.DSK#groupbox",
            "SHL.TOP.140.402.DSK@private",
            "SHL.TOP.180.101.DSK@412 words · 2 tasks open",
        ] {
            assert!(dewey_select(&window, gone).is_empty(), "{gone} still shows");
        }

        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}

include!("support/dewey_select.rs");
