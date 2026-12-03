//! Dewey: `CVS.DSH.110.201.DSK` — Add Widget toolbar.

use central_shell::dashboard::{format_added_widgets, format_dashboard_route};
use slint::platform::PointerEventButton;
use slint::ComponentHandle;

#[test]
fn cvs_dsh_110_201_add_widget_toolbar() {
    i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralWin11Shell::new().expect("shell window");
        window.global::<central_shell::CvsDsh>().set_open(true);
        window
            .window()
            .set_size(slint::LogicalSize::new(1680.0, 1600.0));
        window.show().unwrap();

        let add: Vec<_> =
            dewey_select(&window, "CVS.DSH.110.201.DSK#button");
        assert_eq!(add.len(), 1);
        assert_eq!(
            add[0].accessible_value().as_deref(),
            Some(format_added_widgets(0).as_str())
        );

        add[0].single_click(PointerEventButton::Left).await;
        assert_eq!(
            add[0].accessible_value().as_deref(),
            Some(format_added_widgets(1).as_str())
        );

        let added: Vec<_> =
            dewey_select(&window, "CVS.DSH.110.201.DSK@added-slot-1");
        assert_eq!(added.len(), 1);

        let canvas: Vec<_> =
            dewey_select(&window, "CVS.DSH.010.001.DSK#text");
        let width = canvas[0].size().width;
        assert_eq!(
            canvas[0].accessible_value().unwrap().as_str(),
            format_dashboard_route(width, false, 0, 0, 1)
        );

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}

include!("support/dewey_select.rs");
