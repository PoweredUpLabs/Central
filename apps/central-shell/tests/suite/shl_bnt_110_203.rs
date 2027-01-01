//! Dewey: `SHL.BNT.110.203.DSK` — Add Bento toolbar.

use central_shell::dashboard::{format_added_bentos, format_dashboard_route, refresh_routed_slots};
use slint::platform::PointerEventButton;
use slint::ComponentHandle;

pub fn shl_bnt_110_203_add_bento_toolbar() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralShell::new().expect("shell window");
        window.global::<central_shell::ShlBnt>().set_open(true);
        window
            .window()
            .set_size(slint::LogicalSize::new(1680.0, 1600.0));
        window.show().unwrap();

        let add: Vec<_> = dewey_select(&window, "SHL.BNT.110.203.DSK#button");
        assert_eq!(add.len(), 1);
        assert_eq!(
            add[0].accessible_value().as_deref(),
            Some(format_added_bentos(0).as_str())
        );

        add[0].single_click(PointerEventButton::Left).await;
        refresh_routed_slots(&window.global::<central_shell::ShlBnt>());
        assert_eq!(
            add[0].accessible_value().as_deref(),
            Some(format_added_bentos(1).as_str())
        );

        let added: Vec<_> = dewey_select(&window, "SHL.BNT.110.203.DSK@added-slot-1");
        assert_eq!(added.len(), 1);

        let canvas: Vec<_> = dewey_select(&window, "SHL.BNT.010.002.DSK#text");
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
