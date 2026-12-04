//! Dewey: `SHL.TOP.020.001.DSK` — the status bar along the bottom of the canvas, as in
//! the Team Library `shell-status-bar` (Figma node 29:403, 24px tall): sync status
//! (`SHL.TOP.140.101.DSK`, value `status-bar|…`) and vault privacy
//! (`SHL.TOP.140.402.DSK`) on the left; Pepper (`SHL.TOP.150.101.DSK`), the open
//! object's counts (`SHL.TOP.180.101.DSK`) and the version (`SHL.SET.270.101.DSK`,
//! opens Settings › Updates) on the right.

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
    // Counts: words across blocks, and to-dos not yet ticked.
    assert_eq!(
        central_shell::object_stats_label(&[
            block("paragraph", "Ship the status bar today", false),
            block("todo", "Write tests", false),
            block("todo", "Merge it", true),
        ]),
        "9 words · 1 task open"
    );
    assert_eq!(
        central_shell::object_stats_label(&[block("paragraph", "One", false)]),
        "1 word"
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
        bridge.set_ai_enabled(false);
        settings.set_app_version("26.12.3".into());

        // A 24px strip at the bottom of the canvas, as wide as the top bar.
        let bar = one(&window, "SHL.TOP.020.001.DSK#groupbox");
        assert!((bar.size().height - 24.0).abs() < 0.5, "{:?}", bar.size());
        let bottom = bar.absolute_position().y + bar.size().height;
        assert!((bottom - 900.0).abs() < 1.0, "bar ends at {bottom}");
        assert!(
            bar.absolute_position().x > 0.0,
            "bar runs under the sidebars"
        );

        // Left: sync, then vault privacy. Right: Pepper, then the version.
        let sync = one(&window, "SHL.TOP.140.101.DSK@status-bar|synced");
        let privacy = one(&window, "SHL.TOP.140.402.DSK@private");
        let pepper = one(&window, "SHL.TOP.150.101.DSK@off");
        let version = one(&window, "SHL.SET.270.101.DSK@26.12.3");
        assert!(sync.absolute_position().x < privacy.absolute_position().x);
        assert!(privacy.absolute_position().x + 200.0 < pepper.absolute_position().x);
        assert!(pepper.absolute_position().x < version.absolute_position().x);
        for item in [&sync, &privacy, &pepper, &version] {
            let y = item.absolute_position().y;
            assert!(y >= bar.absolute_position().y && y + item.size().height <= bottom + 0.5);
        }

        // Object counts show on an object page only.
        bridge.set_status_object_stats("412 words · 2 tasks open".into());
        bridge.set_active_view_mode("query_view".into());
        assert!(dewey_select(&window, "SHL.TOP.180.101.DSK").is_empty());
        bridge.set_active_view_mode("object_editor".into());
        let stats = one(&window, "SHL.TOP.180.101.DSK@412 words · 2 tasks open");
        assert!(pepper.absolute_position().x < stats.absolute_position().x);
        assert!(stats.absolute_position().x < version.absolute_position().x);

        // A shared space says so.
        bridge.set_active_space_is_private(false);
        one(&window, "SHL.TOP.140.402.DSK@shared");

        // The sync item opens the sync settings.
        sync.single_click(PointerEventButton::Left).await;
        assert!(bridge.get_settings_modal_open());
        assert_eq!(settings.get_settings_tab(), "vault");
        bridge.set_settings_modal_open(false);

        // The version opens Settings › Updates.
        version.single_click(PointerEventButton::Left).await;
        assert!(bridge.get_settings_modal_open());
        assert_eq!(settings.get_settings_tab(), "updates");
        bridge.set_settings_modal_open(false);

        // Pepper: off does nothing; on, a click opens the drawer.
        pepper.single_click(PointerEventButton::Left).await;
        assert!(!bridge.get_copilot_drawer_open());
        bridge.set_ai_enabled(true);
        one(&window, "SHL.TOP.150.101.DSK@idle")
            .single_click(PointerEventButton::Left)
            .await;
        assert!(bridge.get_copilot_drawer_open());
        one(&window, "SHL.TOP.150.101.DSK@open");
        bridge.set_copilot_drawer_open(false);

        // Sync states read as words on the bar too.
        bridge.set_sync_tone("offline".into());
        one(&window, "SHL.TOP.140.101.DSK@status-bar|offline");

        // On a phone-width window the bottom tabs take its place.
        window
            .window()
            .set_size(slint::LogicalSize::new(700.0, 900.0));
        assert!(dewey_select(&window, "SHL.TOP.020.001.DSK").is_empty());

        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}

include!("support/dewey_select.rs");
