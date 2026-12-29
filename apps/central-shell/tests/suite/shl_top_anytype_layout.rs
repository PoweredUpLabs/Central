//! Dewey: `SHL.TOP.010.001.DSK` — the top bar in Anytype's layout (Figma page 6,
//! Home frame 1502:6689): the rail toggle, sync and bell, back/forward, the title
//! centred over the canvas, then Share, Favorite, More and the right rail toggle.
//! Breadcrumbs, the search field, New, the sync pill and the timer pill are gone.

use i_slint_backend_testing::ElementHandle;
use slint::ComponentHandle;

fn one(window: &central_shell::CentralShell, key: &str) -> ElementHandle {
    let found = dewey_select(window, key);
    assert_eq!(found.len(), 1, "expected one {key}, found {}", found.len());
    found.into_iter().next().expect(key)
}

fn near(actual: f32, expected: f32) -> bool {
    (actual - expected).abs() < 1.5
}

pub fn shl_top_anytype_layout() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    slint::spawn_local(async move {
        let window = central_shell::CentralShell::new().expect("shell window");
        window.show().unwrap();
        window
            .window()
            .set_size(slint::LogicalSize::new(1440.0, 900.0));
        let bridge = window.global::<central_shell::CentralUiBridge>();
        bridge.set_breadcrumb_trail("Powered Up Labs / Weekly plan".into());
        bridge.set_breadcrumb_parent("Powered Up Labs".into());
        bridge.set_breadcrumb_current("Weekly plan".into());

        let bar = one(&window, "SHL.TOP.010.001.DSK");
        assert!(near(bar.size().height, 40.0), "bar {}", bar.size().height);
        let bar_y = bar.absolute_position().y;
        let bar_right = bar.absolute_position().x + bar.size().width;

        // Back and forward are 36px ghost buttons at the left.
        let back = one(&window, "SHL.TOP.110.102.DSK@back");
        let forward = one(&window, "SHL.TOP.110.102.DSK@forward");
        assert!(near(back.size().width, 36.0) && near(back.size().height, 36.0));
        assert!(forward.absolute_position().x > back.absolute_position().x);

        // The title is centred over the canvas section.
        let title = one(&window, "SHL.TOP.120.501.DSK");
        assert_eq!(title.accessible_value().as_deref(), Some("Weekly plan"));
        assert!(title.absolute_position().x > forward.absolute_position().x);

        // Sync is the globe button in the left rail's section, before Back.
        central_shell::set_topbar_sync_status(&window, ui_bridge::SyncPillStatus::Synced);
        let sync = one(&window, "SHL.ENT.011.204.DSK");
        assert!(near(sync.size().width, 36.0) && near(sync.size().height, 36.0));
        assert!(sync.absolute_position().x < back.absolute_position().x);

        // Share, by name, then the right rail toggle at the far right.
        let share = one(&window, "SHL.TOP.140.401.DSK@!grant");
        assert!(near(share.size().height, 36.0));
        assert!(share.absolute_position().x > title.absolute_position().x);
        let rail_toggle = one(&window, "SHL.ENT.011.203.DSK");
        assert!(rail_toggle.absolute_position().x > share.absolute_position().x);
        assert!(rail_toggle.absolute_position().x + rail_toggle.size().width <= bar_right);
        for control in [&back, &share, &sync] {
            let mid = control.absolute_position().y + control.size().height / 2.0;
            assert!(near(mid, bar_y + 20.0), "control centred in the bar: {mid}");
        }

        for gone in [
            "SHL.TOP.110.101.DSK",
            "SHL.TOP.120.101.DSK-inline",
            "SHL.TOP.130.201.DSK",
            "SHL.TOP.140.301.DSK",
            "PLG.TPO.350.201.DSK",
        ] {
            assert!(dewey_select(&window, gone).is_empty(), "{gone} still shown");
        }

        // Old chrome is gone: no type chip, no drawn window controls.
        for gone in [
            "□",
            "—",
            "Search or run a command",
            "+ New",
            "Search",
            "Ctrl K",
        ] {
            let left: Vec<_> = ElementHandle::find_by_accessible_label(&window, gone)
                .filter(|el| {
                    let y = el.absolute_position().y;
                    y >= bar_y && y < bar_y + 44.0
                })
                .collect();
            assert!(left.is_empty(), "old top bar text {gone:?} still shown");
        }
        let all_chip: Vec<_> = ElementHandle::find_by_accessible_label(&window, "All Tasks")
            .chain(ElementHandle::find_by_accessible_label(
                &window,
                "All tasks",
            ))
            .collect();
        assert!(all_chip.is_empty(), "the All … chip is gone");

        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}

include!("support/dewey_select.rs");
