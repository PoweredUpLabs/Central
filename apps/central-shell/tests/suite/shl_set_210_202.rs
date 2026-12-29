//! Dewey: `SHL.SET.210.202.DSK` — rail preferences. The Dock has one width, so only the
//! widgets sidebar has a switch.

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
        window
            .global::<central_shell::CentralUiBridge>()
            .set_settings_modal_open(true);
        slint::platform::update_timers_and_animations();
        ElementHandle::find_by_accessible_label(&window, "SHL.SET.070.003.DSK-nav")
            .next()
            .expect("Appearance page")
            .single_click(PointerEventButton::Left)
            .await;

        // One switch on Settings · Appearance: show the widgets sidebar.
        assert_eq!(
            ElementHandle::find_by_accessible_label(&window, "SHL.SET.210.202.DSK").count(),
            0,
            "no channels rail switch"
        );
        let widgets: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.SET.210.202.DSK-widgets")
                .collect();
        assert_eq!(widgets.len(), 1);
        assert_eq!(widgets[0].accessible_checked(), Some(true));

        widgets[0].single_click(PointerEventButton::Left).await;
        assert_eq!(widgets[0].accessible_checked(), Some(false));
        let space: Vec<_> =
            ElementHandle::find_by_element_id(&window, "CentralShell::zone-space").collect();
        assert!(
            near(space[0].size().width, 0.0),
            "collapsed space width {}",
            space[0].size().width
        );
        widgets[0].single_click(PointerEventButton::Left).await;
        assert!(near(space[0].size().width, 256.0));

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
