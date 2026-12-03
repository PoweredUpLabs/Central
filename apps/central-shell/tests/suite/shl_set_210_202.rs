//! Dewey: `SHL.SET.210.202.DSK` — rail collapse preferences.

use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;

fn near(actual: f32, expected: f32) -> bool {
    (actual - expected).abs() < 2.0
}

pub fn shl_set_210_202_rail_collapse_preferences() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralShell::new().expect("shell window");
        window.show().unwrap();
        let opener: Vec<_> =
            ElementHandle::find_by_element_id(&window, "CentralShell::open-settings").collect();
        opener[0].single_click(PointerEventButton::Left).await;
        ElementHandle::find_by_accessible_label(&window, "SHL.SET.070.003.DSK-nav")
            .next()
            .expect("Appearance page")
            .single_click(PointerEventButton::Left)
            .await;

        // Two switches on Settings · Appearance: collapse the channels rail, show widgets.
        let rails: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.SET.210.202.DSK").collect();
        assert_eq!(rails.len(), 1);
        let widgets: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.SET.210.202.DSK-widgets")
                .collect();
        assert_eq!(widgets.len(), 1);
        assert_eq!(
            rails[0].accessible_value().as_deref(),
            Some("channels:open,space:open")
        );
        assert_eq!(rails[0].accessible_checked(), Some(false));
        assert_eq!(widgets[0].accessible_checked(), Some(true));

        rails[0].single_click(PointerEventButton::Left).await;
        assert_eq!(
            rails[0].accessible_value().as_deref(),
            Some("channels:collapsed,space:open")
        );
        assert_eq!(rails[0].accessible_checked(), Some(true));
        let channels: Vec<_> =
            ElementHandle::find_by_element_id(&window, "CentralShell::zone-channels").collect();
        assert!(
            near(channels[0].size().width, 64.0),
            "collapsed channels width {}",
            channels[0].size().width
        );

        widgets[0].single_click(PointerEventButton::Left).await;
        assert_eq!(
            rails[0].accessible_value().as_deref(),
            Some("channels:collapsed,space:collapsed")
        );
        assert_eq!(widgets[0].accessible_checked(), Some(false));
        let space: Vec<_> =
            ElementHandle::find_by_element_id(&window, "CentralShell::zone-space").collect();
        assert!(
            near(space[0].size().width, 0.0),
            "collapsed space width {}",
            space[0].size().width
        );

        rails[0].single_click(PointerEventButton::Left).await;
        widgets[0].single_click(PointerEventButton::Left).await;
        assert_eq!(
            rails[0].accessible_value().as_deref(),
            Some("channels:open,space:open")
        );
        assert!(near(channels[0].size().width, 200.0));
        assert!(near(space[0].size().width, 200.0));

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
