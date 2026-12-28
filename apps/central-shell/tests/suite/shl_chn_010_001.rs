//! Dewey: `SHL.DOK.010.001.DSK` — channel sidebar surface, right border, and the top-left
//! toggle that steps it 200px -> 64px -> 0px. Also covers the widgets sidebar toggle
//! (`SHL.RAL.020.001.DSK`) beside it, and that both toggles stay on the canvas.

use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;

fn near(actual: f32, expected: f32) -> bool {
    (actual - expected).abs() < 2.0
}

pub fn shl_chn_010_001_rail_surface_right_border_and_collapse() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralShell::new().expect("shell window");
        window.show().unwrap();
        let bridge = window.global::<central_shell::CentralUiBridge>();
        let tokens = window.global::<central_shell::CentralTokens>();
        let full = tokens.get_layout_channels_rail_width();
        let slim = tokens.get_layout_channels_rail_slim_width();
        let widgets_w = tokens.get_layout_space_sidebar_width();
        assert!(near(full, 200.0), "token full width {full}");
        assert!(near(slim, 64.0), "token slim width {slim}");
        assert!(near(widgets_w, 256.0), "token widgets width {widgets_w}");

        let rail: Vec<_> = dewey_select(&window, "SHL.DOK.010.001.DSK#navigation");
        assert_eq!(rail.len(), 1, "channel sidebar surface");
        assert_eq!(
            rail[0].accessible_label().as_deref(),
            Some("SHL.DOK.010.001.DSK")
        );
        assert_eq!(rail[0].accessible_value().as_deref(), Some("open"));
        assert!(
            near(rail[0].size().width, 200.0),
            "open width {}",
            rail[0].size().width
        );

        let border: Vec<_> = ElementHandle::find_by_element_id(
            &window,
            "ChannelSidebar::channels-rail-right-border",
        )
        .collect();
        assert_eq!(border.len(), 1, "subtle right border");
        assert!(
            near(border[0].size().width, 1.0),
            "border width {}",
            border[0].size().width
        );
        let rail_right = rail[0].absolute_position().x + rail[0].size().width;
        let border_right = border[0].absolute_position().x + border[0].size().width;
        assert!(
            (rail_right - border_right).abs() < 1.5,
            "border should sit on the rail's right edge: rail {rail_right} border {border_right}"
        );

        let space: Vec<_> =
            ElementHandle::find_by_element_id(&window, "CentralShell::zone-space").collect();
        assert!(near(space[0].size().width, 256.0), "widgets sidebar width");

        // The dock toggle sits over the Dock, the rail toggle over the left rail.
        let toggle: Vec<_> = dewey_select(&window, "SHL.DOK.010.001.DSK#button");
        assert_eq!(toggle.len(), 1, "one channel sidebar toggle");
        let widgets: Vec<_> = dewey_select(&window, "SHL.RAL.020.001.DSK@hide");
        assert_eq!(widgets.len(), 1, "one widgets sidebar toggle");
        let dock_width = rail[0].size().width;
        assert!(
            toggle[0].absolute_position().x < dock_width,
            "over the Dock"
        );
        assert!(
            widgets[0].absolute_position().x >= dock_width
                && widgets[0].absolute_position().x < dock_width + 256.0,
            "over the left rail"
        );
        // In the top bar under the 44px title bar, at the left end of the bar.
        let corner = |handle: &ElementHandle| {
            let pos = handle.absolute_position();
            let edge = rail[0].size().width.max(44.0) + 256.0;
            assert!(
                pos.x < edge && pos.y >= 44.0 && pos.y < 84.0,
                "toggle off the bar's left end: {pos:?}"
            );
        };
        corner(&toggle[0]);
        corner(&widgets[0]);
        assert!(widgets[0].absolute_position().x > toggle[0].absolute_position().x);
        assert_eq!(toggle[0].accessible_value().as_deref(), Some("collapse"));

        // Click 1: full -> slim 64px icon rail.
        toggle[0].single_click(PointerEventButton::Left).await;
        assert!(bridge.get_channels_rail_collapsed());
        assert!(!bridge.get_channels_rail_hidden());
        assert!(
            !bridge.get_space_sidebar_collapsed(),
            "channel toggle must not touch the widgets sidebar"
        );
        assert_eq!(rail[0].accessible_value().as_deref(), Some("collapsed"));
        assert!(
            near(rail[0].size().width, 64.0),
            "slim width must be 64 (cycle 200 / 64 / 0), got {}",
            rail[0].size().width
        );
        assert!(near(space[0].size().width, 256.0));
        assert_eq!(toggle[0].accessible_value().as_deref(), Some("hide"));
        // Spaces stay reachable as avatars in the slim rail.
        let rows: Vec<_> = dewey_select(&window, "SHL.DOK.210.201.DSK");
        for row in &rows {
            assert!(
                row.size().width <= 64.0,
                "slim space row {}",
                row.size().width
            );
        }

        // Click 2: slim -> hidden.
        toggle[0].single_click(PointerEventButton::Left).await;
        assert!(bridge.get_channels_rail_hidden());
        assert_eq!(rail[0].accessible_value().as_deref(), Some("hidden"));
        assert!(
            near(rail[0].size().width, 0.0),
            "hidden width {}",
            rail[0].size().width
        );
        assert_eq!(toggle[0].accessible_value().as_deref(), Some("expand"));
        corner(&toggle[0]);

        // Widgets toggle: 200px -> 0px; the canvas then runs full width and the toggles
        // stay on it, with the topbar moved clear of them.
        widgets[0].single_click(PointerEventButton::Left).await;
        assert!(bridge.get_space_sidebar_collapsed());
        assert!(
            near(space[0].size().width, 0.0),
            "hidden widgets width {}",
            space[0].size().width
        );
        assert_eq!(widgets[0].accessible_value().as_deref(), Some("show"));
        corner(&toggle[0]);
        corner(&widgets[0]);
        // The toggles are part of the top bar, so Back starts clear of them.
        let back: Vec<_> = dewey_select(&window, "SHL.TOP.110.102.DSK@back");
        let widgets_right = widgets[0].absolute_position().x + widgets[0].size().width;
        assert!(
            back[0].absolute_position().x >= widgets_right,
            "back {} should clear the toggles {}",
            back[0].absolute_position().x,
            widgets_right
        );

        widgets[0].single_click(PointerEventButton::Left).await;
        assert!(!bridge.get_space_sidebar_collapsed());
        assert!(near(space[0].size().width, 256.0));

        // Click 3: hidden -> full 200px.
        toggle[0].single_click(PointerEventButton::Left).await;
        assert!(!bridge.get_channels_rail_collapsed());
        assert!(!bridge.get_channels_rail_hidden());
        assert_eq!(rail[0].accessible_value().as_deref(), Some("open"));
        assert!(near(rail[0].size().width, 200.0));

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}

include!("support/dewey_select.rs");

/// The slim Dock (frame 1472:9032): Command Center, the spaces, and the apps grid.
pub fn shl_dok_010_001_dock_tiles() {
    i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralShell::new().expect("shell");
        window.show().unwrap();
        window
            .window()
            .set_size(slint::LogicalSize::new(1440.0, 900.0));
        let bridge = window.global::<central_shell::CentralUiBridge>();
        bridge.set_spaces(slint::ModelRc::from(std::rc::Rc::new(
            slint::VecModel::from(vec![central_shell::UiSpace {
                id: "work".into(),
                name: "Work".into(),
                icon: "W".into(),
                ..Default::default()
            }]),
        )));
        bridge.set_channels_rail_collapsed(true);
        slint::platform::update_timers_and_animations();

        let tiles: Vec<_> = dewey_select(&window, "SHL.DOK.210.201.DSK");
        assert_eq!(tiles.len(), 1, "one tile per space, not doubled");
        assert!(near(tiles[0].size().width, 40.0));
        let pin: Vec<_> = dewey_select(&window, "SHL.DOK.110.201.DSK");
        assert_eq!(pin.len(), 1);
        assert!(pin[0].absolute_position().y < tiles[0].absolute_position().y);
        assert!(dewey_select(&window, "SHL.DOK.130.201.DSK").is_empty());

        // The shell's own title bar sits above, with its three window buttons.
        let bar = dewey_select(&window, "SHL.TTL.010.001.DSK");
        assert!(near(bar[0].size().height, 44.0));
        for button in ["201", "202", "203"] {
            let code = format!("SHL.TTL.140.{button}.DSK");
            assert_eq!(dewey_select(&window, &code).len(), 1, "{code}");
        }
        // Vault entry keeps the system's title bar.
        let entry = window.global::<central_shell::OnboardingUiBridge>();
        entry.set_onboarding_open(true);
        slint::platform::update_timers_and_animations();
        assert!(dewey_select(&window, "SHL.TTL.010.001.DSK").is_empty());
        entry.set_onboarding_open(false);
        slint::platform::update_timers_and_animations();

        pin[0].single_click(PointerEventButton::Left).await;
        assert_eq!(bridge.get_channels_active_pin(), "command_center");
        tiles[0].single_click(PointerEventButton::Left).await;
        assert_eq!(bridge.get_channels_active_pin(), "");

        let apps: Vec<_> = dewey_select(&window, "SHL.DOK.140.201.DSK");
        // The apps grid is the Start menu button (it used to open the full
        // sidebar; Powerline had that replaced). Escape and an outside click close it.
        apps[0].single_click(PointerEventButton::Left).await;
        assert!(bridge.get_start_menu_open());
        assert!(
            bridge.get_channels_rail_collapsed(),
            "the sidebar stays put"
        );
        assert_eq!(dewey_select(&window, "SHL.STM.410.001.DSK").len(), 1);
        window
            .window()
            .dispatch_event(slint::platform::WindowEvent::KeyPressed {
                text: slint::platform::Key::Escape.into(),
            });
        assert!(!bridge.get_start_menu_open());

        let apps: Vec<_> = dewey_select(&window, "SHL.DOK.140.201.DSK");
        apps[0].single_click(PointerEventButton::Left).await;
        let click = slint::LogicalPosition::new(1200.0, 400.0);
        let button = PointerEventButton::Left;
        for event in [
            slint::platform::WindowEvent::PointerPressed {
                position: click,
                button,
            },
            slint::platform::WindowEvent::PointerReleased {
                position: click,
                button,
            },
        ] {
            window.window().dispatch_event(event);
        }
        assert!(!bridge.get_start_menu_open(), "outside click closes it");

        // A tile opens its view; one with no view yet does nothing.
        let apps: Vec<_> = dewey_select(&window, "SHL.DOK.140.201.DSK");
        apps[0].single_click(PointerEventButton::Left).await;
        dewey_select(&window, "SHL.DOK.310.101.DSK@inbox")[0]
            .single_click(PointerEventButton::Left)
            .await;
        assert!(bridge.get_start_menu_open(), "nothing to open yet");
        dewey_select(&window, "SHL.DOK.310.101.DSK@tasks")[0]
            .single_click(PointerEventButton::Left)
            .await;
        assert!(!bridge.get_start_menu_open());
        assert_eq!(bridge.get_selected_type_key(), "task");
        assert_eq!(bridge.get_active_view_mode(), "query_view");

        let apps: Vec<_> = dewey_select(&window, "SHL.DOK.140.201.DSK");
        apps[0].single_click(PointerEventButton::Left).await;
        dewey_select(&window, "SHL.ENT.011.074.DSK@marketplace")[0]
            .single_click(PointerEventButton::Left)
            .await;
        assert!(bridge.get_extension_library_open());
        bridge.set_extension_library_open(false);

        let apps: Vec<_> = dewey_select(&window, "SHL.DOK.140.201.DSK");
        apps[0].single_click(PointerEventButton::Left).await;
        dewey_select(&window, "SHL.ENT.011.142.DSK@settings")[0]
            .single_click(PointerEventButton::Left)
            .await;
        assert!(bridge.get_settings_modal_open());
        assert!(!bridge.get_start_menu_open());

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
