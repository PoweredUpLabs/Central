//! Dewey: `SHL.SHR.410.101.DSK` — Share menu B (Home).

use slint::platform::{PointerEventButton, WindowEvent};
use slint::ComponentHandle;

pub fn shl_shr_410_101_marketplace_hidden_when_disabled() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralShell::new().expect("shell window");
        window.show().unwrap();
        window
            .window()
            .set_size(slint::LogicalSize::new(1280.0, 800.0));
        let bridge = window.global::<central_shell::CentralUiBridge>();
        assert_eq!(
            bridge.get_marketplace_enabled(),
            ui_bridge::MARKETPLACE_ENABLED
        );
        assert!(!bridge.get_marketplace_enabled());

        bridge.set_selected_template_id("tmpl-demo".into());

        let share: Vec<_> = dewey_select(&window, "SHL.TOP.140.401.DSK@!grant");
        assert_eq!(share.len(), 1);
        share[0].single_click(PointerEventButton::Left).await;

        assert_eq!(
            dewey_select(&window, "SHL.SHR.410.101.DSK@publish-marketplace").len(),
            0,
            "marketplace publish stays hidden while marketplace_enabled is false"
        );
        assert_eq!(
            dewey_select(&window, "SHL.SHR.410.101.DSK@publish-web").len(),
            1
        );
        assert_eq!(
            dewey_select(&window, "SHL.SHR.410.101.DSK@open-permissions").len(),
            1
        );

        dewey_select(&window, "SHL.SHR.410.101.DSK@open-permissions")[0]
            .single_click(PointerEventButton::Left)
            .await;

        // No active object: the grant button is inert.
        assert_eq!(
            dewey_select(&window, "SHL.TOP.140.401.DSK@grant")[0].accessible_enabled(),
            Some(false)
        );

        // Matrix cells are not wired: toggling one says so and keeps the value.
        let panel = dewey_select(&window, "SHL.SHR.410.101.DSK@permissions").remove(0);
        let cell = dewey_select(&window, "SHL.ENT.011.006.DSK")
            .into_iter()
            .find(|c| {
                let (at, from) = (c.absolute_position(), panel.absolute_position());
                c.accessible_enabled() == Some(true) && at.x >= from.x && at.y >= from.y
            })
            .expect("editable permission cell");
        let before = cell.accessible_checked();
        // The bare shell has no Rust wiring, so count the callback itself.
        let asked = std::rc::Rc::new(std::cell::Cell::new(0));
        let seen = asked.clone();
        bridge.on_share_permission_matrix_change(move || seen.set(seen.get() + 1));
        cell.invoke_accessible_default_action();
        assert_eq!(asked.get(), 1);
        assert_eq!(cell.accessible_checked(), before);

        // A click on the dialog's own padding must not close it.
        let origin = panel.absolute_position();
        let position = slint::LogicalPosition::new(origin.x + 8.0, origin.y + 8.0);
        window.window().dispatch_event(WindowEvent::PointerPressed {
            position,
            button: PointerEventButton::Left,
        });
        window
            .window()
            .dispatch_event(WindowEvent::PointerReleased {
                position,
                button: PointerEventButton::Left,
            });
        assert_eq!(bridge.get_share_overlay().as_str(), "permissions");

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}

include!("support/dewey_select.rs");
