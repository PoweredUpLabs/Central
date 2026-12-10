//! Dewey: `SHL.CHN.010.001.DSK` — channel sidebar surface, right border, and the top-left
//! toggle that steps it 200px -> 64px -> 0px. Also covers the widgets sidebar toggle
//! (`SHL.SPC.010.001.DSK`) beside it, and that both toggles stay on the canvas.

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
        let full = tokens.get_layout_channels_rail_width().get();
        let slim = tokens.get_layout_channels_rail_slim_width().get();
        let widgets_w = tokens.get_layout_space_sidebar_width().get();
        assert!(near(full, 200.0), "token full width {full}");
        assert!(near(slim, 64.0), "token slim width {slim}");
        assert!(near(widgets_w, 200.0), "token widgets width {widgets_w}");

        let rail: Vec<_> = dewey_select(&window, "SHL.CHN.010.001.DSK#navigation");
        assert_eq!(rail.len(), 1, "channel sidebar surface");
        assert_eq!(
            rail[0].accessible_label().as_deref(),
            Some("SHL.CHN.010.001.DSK")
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
        assert!(near(space[0].size().width, 200.0), "widgets sidebar width");

        // Both toggles sit together in the window's top-left corner.
        let toggle: Vec<_> = dewey_select(&window, "SHL.CHN.010.001.DSK#button");
        assert_eq!(toggle.len(), 1, "one channel sidebar toggle");
        let widgets: Vec<_> = dewey_select(&window, "SHL.SPC.010.001.DSK@hide");
        assert_eq!(widgets.len(), 1, "one widgets sidebar toggle");
        let corner = |handle: &ElementHandle| {
            let pos = handle.absolute_position();
            assert!(
                pos.x < 64.0 && pos.y < 44.0,
                "toggle off the top-left corner: {pos:?}"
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
        assert!(near(space[0].size().width, 200.0));
        assert_eq!(toggle[0].accessible_value().as_deref(), Some("hide"));
        // Spaces stay reachable as avatars in the slim rail.
        let rows: Vec<_> = dewey_select(&window, "SHL.CHN.210.201.DSK");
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
        let topbar: Vec<_> =
            ElementHandle::find_by_element_id(&window, "CentralShell::zone-topbar").collect();
        let widgets_right = widgets[0].absolute_position().x + widgets[0].size().width;
        assert!(
            topbar[0].absolute_position().x >= widgets_right,
            "topbar {} should clear the toggles {}",
            topbar[0].absolute_position().x,
            widgets_right
        );

        widgets[0].single_click(PointerEventButton::Left).await;
        assert!(!bridge.get_space_sidebar_collapsed());
        assert!(near(space[0].size().width, 200.0));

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
