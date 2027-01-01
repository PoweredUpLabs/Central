//! Dewey: `SHL.BNT.110.202.DSK` — Customize Dashboard Layout.

use central_shell::dashboard::{format_dashboard_route, format_layout_editor};
use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;

fn click(window: &central_shell::CentralShell, label: &str) -> ElementHandle {
    let found: Vec<_> = dewey_select(window, label);
    assert_eq!(found.len(), 1, "{label}");
    found.into_iter().next().unwrap()
}

pub fn shl_bnt_110_202_customize_dashboard_layout() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralShell::new().expect("shell window");
        let dash = window.global::<central_shell::ShlBnt>();
        dash.set_open(true);
        window
            .window()
            .set_size(slint::LogicalSize::new(1680.0, 920.0));
        window.show().unwrap();

        let customize = click(&window, "SHL.BNT.110.202.DSK@!set:*");
        assert_eq!(
            customize.accessible_value().as_deref(),
            Some(format_layout_editor(false, 0, 0).as_str())
        );

        customize.single_click(PointerEventButton::Left).await;
        assert_eq!(
            customize.accessible_value().as_deref(),
            Some(format_layout_editor(true, 0, 0).as_str())
        );

        click(&window, "SHL.BNT.110.202.DSK@set:columns:2")
            .single_click(PointerEventButton::Left)
            .await;
        click(&window, "SHL.BNT.110.202.DSK@set:move-later")
            .single_click(PointerEventButton::Left)
            .await;
        central_shell::dashboard::refresh_routed_slots(&dash);

        assert_eq!(
            customize.accessible_value().as_deref(),
            Some(format_layout_editor(true, 2, 1).as_str())
        );
        assert!(dash.get_customize());
        assert_eq!(dash.get_layout_columns(), 2);
        assert_eq!(dash.get_rotation(), 1);

        let canvas = click(&window, "SHL.BNT.010.002.DSK#text");
        let width = canvas.size().width;
        assert_eq!(
            canvas.accessible_value().unwrap().as_str(),
            format_dashboard_route(width, true, 2, 1, 0)
        );

        // The arrangement is saved on the device and comes back after a restart.
        let (_dir, vault) = temp_vault();
        let first = central_shell::CentralShell::new().expect("first run");
        central_shell::dashboard::wire_dashboard(&first, vault.clone());
        let controls = first.global::<central_shell::ShlBnt>();
        controls.set_layout_columns(2);
        // Rotation 1 stays distinct while `pinned-objects` is hidden (#1150).
        controls.set_rotation(1);
        controls.set_extra_slots(1);
        let saved = vault
            .lock()
            .unwrap()
            .data_dir()
            .join("dashboard_layouts.json");
        assert!(wait_until(|| saved.exists()).await, "layout was not saved");

        let second = central_shell::CentralShell::new().expect("second run");
        central_shell::dashboard::wire_dashboard(&second, vault);
        let controls = second.global::<central_shell::ShlBnt>();
        assert_eq!(controls.get_layout_columns(), 2);
        assert_eq!(controls.get_rotation(), 1);
        assert_eq!(controls.get_extra_slots(), 1);

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}

include!("support/dewey_select.rs");
include!("support/dashboard_vault.rs");
