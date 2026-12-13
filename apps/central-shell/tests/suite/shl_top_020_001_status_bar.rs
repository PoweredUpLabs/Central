//! Dewey: `SHL.TOP.020.001.DSK` — status bar layout without plugin-only Central agent chrome.

use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;

fn one(window: &central_shell::CentralShell, key: &str) -> ElementHandle {
    let found = dewey_select(window, key);
    assert_eq!(found.len(), 1, "expected one {key}, found {}", found.len());
    found.into_iter().next().expect(key)
}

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
        let settings = window.global::<central_shell::SettingsUiBridge>();
        bridge.set_sync_tone("synced".into());
        bridge.set_sync_status_label("Iroh QUIC · 1 Peer".into());
        bridge.set_active_space_is_private(true);
        settings.set_app_version("26.12.3".into());

        let bar = one(&window, "SHL.TOP.020.001.DSK#groupbox");
        assert!((bar.size().height - 24.0).abs() < 0.5, "{:?}", bar.size());

        let sync = one(&window, "SHL.TOP.140.101.DSK@status-bar|synced");
        let privacy = one(&window, "SHL.TOP.140.402.DSK@private");
        let version = one(&window, "SHL.SET.270.101.DSK@26.12.3");
        assert!(sync.absolute_position().x < privacy.absolute_position().x);
        assert!(privacy.absolute_position().x < version.absolute_position().x);
        assert!(
            ElementHandle::find_by_accessible_label(&window, "SHL.TOP.150.101.DSK")
                .next()
                .is_none()
        );

        bridge.set_status_object_stats("412 words · 2 tasks open".into());
        bridge.set_active_view_mode("object_editor".into());
        let stats = one(&window, "SHL.TOP.180.101.DSK@412 words · 2 tasks open");
        assert!(stats.absolute_position().x < version.absolute_position().x);

        sync.single_click(PointerEventButton::Left).await;
        assert!(bridge.get_settings_modal_open());
        bridge.set_settings_modal_open(false);

        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}

include!("support/dewey_select.rs");
