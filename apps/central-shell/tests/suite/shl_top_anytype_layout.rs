//! Dewey: `SHL.TOP.010.001.DSK` — the top bar in Anytype's layout (Figma page 6,
//! shell-topbar): back/forward, plain breadcrumbs with the open item last, a 240px
//! search field, a one-word sync pill, a share icon and one New button at the right.
//! The old "All …" chip, settings gear and drawn window controls are gone.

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

        // Breadcrumbs: the open item is shown on its own, after its parent.
        let crumbs = one(&window, "SHL.TOP.110.101.DSK");
        assert_eq!(
            crumbs.accessible_value().as_deref(),
            Some("Powered Up Labs / Weekly plan")
        );
        let parent: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "Powered Up Labs").collect();
        let current: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "Weekly plan").collect();
        assert_eq!(parent.len(), 1, "parent crumb");
        assert_eq!(current.len(), 1, "current crumb");
        assert!(current[0].absolute_position().x > parent[0].absolute_position().x);
        assert!(crumbs.absolute_position().x > forward.absolute_position().x);

        // Search is a 240px field right of the breadcrumbs.
        let search = one(&window, "SHL.TOP.120.101.DSK-inline");
        let search_x = search.absolute_position().x;
        assert!(search_x > crumbs.absolute_position().x);
        let field_width = search.size().width;
        assert!(
            field_width > 120.0 && field_width < 240.0,
            "search input {field_width}"
        );

        // Sync pill: one word, 23px tall, the full label kept in its value.
        central_shell::set_topbar_sync_status(&window, ui_bridge::SyncPillStatus::Synced);
        let sync = one(&window, "SHL.TOP.140.301.DSK");
        assert!(
            near(sync.size().height, 23.0),
            "sync {}",
            sync.size().height
        );
        assert!(sync.size().width < 90.0, "sync width {}", sync.size().width);
        assert!(sync.absolute_position().x > search_x);

        // New ends the middle slot; Share, by name, follows at the right.
        let share = one(&window, "SHL.TOP.140.401.DSK@!grant");
        assert!(near(share.size().height, 36.0));
        assert!(share.absolute_position().x > sync.absolute_position().x);
        let new = one(&window, "SHL.TOP.130.201.DSK");
        assert!(share.absolute_position().x > new.absolute_position().x);
        assert!(near(new.size().height, 32.0));
        let new_right = new.absolute_position().x + new.size().width;
        assert!(new_right <= bar_right, "New sits inside the bar");
        let rail_toggle = one(&window, "SHL.ENT.011.203.DSK");
        assert!(rail_toggle.absolute_position().x > share.absolute_position().x);
        for control in [&back, &share, &new] {
            let mid = control.absolute_position().y + control.size().height / 2.0;
            assert!(near(mid, bar_y + 20.0), "control centred in the bar: {mid}");
        }

        // The time tracker pill no longer covers New.
        let timer = one(&window, "PLG.TPO.350.201.DSK");
        assert!(
            timer.absolute_position().x >= new_right,
            "timer {} overlaps New ending at {new_right}",
            timer.absolute_position().x
        );

        // Old chrome is gone: no type chip, no drawn window controls.
        for gone in ["□", "—", "Search or run a command", "+ New", "Share"] {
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
