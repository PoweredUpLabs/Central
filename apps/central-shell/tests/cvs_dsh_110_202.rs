//! Dewey: `CVS.DSH.110.202.DSK` — Customize Dashboard Layout.

use central_shell::dashboard::{format_dashboard_route, format_layout_editor};
use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;

fn click(window: &central_shell::CentralWin11Shell, label: &str) -> ElementHandle {
    let found: Vec<_> = dewey_select(window, label);
    assert_eq!(found.len(), 1, "{label}");
    found.into_iter().next().unwrap()
}

#[test]
fn cvs_dsh_110_202_customize_dashboard_layout() {
    i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralWin11Shell::new().expect("shell window");
        let dash = window.global::<central_shell::CvsDsh>();
        dash.set_open(true);
        window
            .window()
            .set_size(slint::LogicalSize::new(1680.0, 920.0));
        window.show().unwrap();

        let customize = click(&window, "CVS.DSH.110.202.DSK@!set:*");
        assert_eq!(
            customize.accessible_value().as_deref(),
            Some(format_layout_editor(false, 0, 0).as_str())
        );

        customize.single_click(PointerEventButton::Left).await;
        assert_eq!(
            customize.accessible_value().as_deref(),
            Some(format_layout_editor(true, 0, 0).as_str())
        );

        click(&window, "CVS.DSH.110.202.DSK@set:columns:2")
            .single_click(PointerEventButton::Left)
            .await;
        click(&window, "CVS.DSH.110.202.DSK@set:move-later")
            .single_click(PointerEventButton::Left)
            .await;

        assert_eq!(
            customize.accessible_value().as_deref(),
            Some(format_layout_editor(true, 2, 1).as_str())
        );
        assert!(dash.get_customize());
        assert_eq!(dash.get_layout_columns(), 2);
        assert_eq!(dash.get_rotation(), 1);

        let canvas = click(&window, "CVS.DSH.010.001.DSK#text");
        let width = canvas.size().width;
        assert_eq!(
            canvas.accessible_value().unwrap().as_str(),
            format_dashboard_route(width, true, 2, 1, 0)
        );

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}

include!("support/dewey_select.rs");
