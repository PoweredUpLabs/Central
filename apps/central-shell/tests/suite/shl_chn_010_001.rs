//! Dewey: `SHL.CHN.010.001.DSK` — channels rail surface, right border, collapse toggle.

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

        let rail: Vec<_> =
            dewey_select(&window, "SHL.CHN.010.001.DSK#navigation");
        assert_eq!(rail.len(), 1, "channels rail surface");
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

        let border: Vec<_> =
            ElementHandle::find_by_element_id(&window, "ChannelsRail::channels-rail-right-border")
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

        let toggle: Vec<_> =
            ElementHandle::find_by_element_id(&window, "ChannelsRail::channels-rail-collapse")
                .collect();
        assert_eq!(toggle.len(), 1);
        toggle[0].single_click(PointerEventButton::Left).await;
        assert!(bridge.get_channels_rail_collapsed());
        assert!(
            !bridge.get_space_sidebar_collapsed(),
            "channels toggle must not collapse the space sidebar"
        );
        assert!(
            near(rail[0].size().width, 56.0),
            "collapsed width {}",
            rail[0].size().width
        );
        let space: Vec<_> =
            ElementHandle::find_by_element_id(&window, "CentralShell::zone-space").collect();
        assert!(
            near(space[0].size().width, 240.0),
            "space sidebar width {}",
            space[0].size().width
        );

        toggle[0].single_click(PointerEventButton::Left).await;
        assert!(!bridge.get_channels_rail_collapsed());
        assert_eq!(rail[0].accessible_value().as_deref(), Some("open"));
        assert!(near(rail[0].size().width, 200.0));

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}

include!("support/dewey_select.rs");
