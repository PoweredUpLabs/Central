//! Dewey: `SHL.TOP.110.102.DSK` — back / forward navigation stack.

use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;

fn click(window: &central_shell::CentralWin11Shell, label: &str) -> ElementHandle {
    let found: Vec<_> = dewey_select(window, label);
    assert_eq!(found.len(), 1, "expected one {label}");
    found.into_iter().next().expect(label)
}

#[test]
fn shl_top_110_102_back_forward_navigation_stack() {
    i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralWin11Shell::new().expect("shell window");
        central_shell::install_topbar(&window, None);
        window.show().unwrap();
        let bridge = window.global::<central_shell::CentralUiBridge>();

        let stack = click(&window, "SHL.TOP.110.102.DSK#text");
        assert_eq!(
            stack.accessible_value().as_deref(),
            Some("noback|noforward")
        );

        bridge.set_active_view_mode("object_editor".into());
        bridge.set_breadcrumb_trail("Personal Vault / Tasks / Note".into());
        let mut card = bridge.get_active_object();
        card.id = "obj-note".into();
        bridge.set_active_object(card);
        central_shell::record_topbar_navigation(&window);
        assert_eq!(stack.accessible_value().as_deref(), Some("back|noforward"));

        click(&window, "SHL.TOP.110.102.DSK@back")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(bridge.get_active_view_mode().as_str(), "query_view");
        assert_eq!(
            bridge.get_breadcrumb_trail().as_str(),
            "Personal Vault / Tasks"
        );
        assert_eq!(bridge.get_active_object().id.as_str(), "");
        assert_eq!(stack.accessible_value().as_deref(), Some("noback|forward"));

        click(&window, "SHL.TOP.110.102.DSK@forward")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(bridge.get_active_view_mode().as_str(), "object_editor");
        assert_eq!(
            bridge.get_breadcrumb_trail().as_str(),
            "Personal Vault / Tasks / Note"
        );
        assert_eq!(bridge.get_active_object().id.as_str(), "obj-note");
        assert_eq!(stack.accessible_value().as_deref(), Some("back|noforward"));

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}

include!("support/dewey_select.rs");
