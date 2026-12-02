//! Dewey: `SHL.TOP.150.201.DSK` — Ask Pepper Co-Pilot drawer toggle (Ctrl/Cmd+J).

use i_slint_backend_testing::ElementHandle;
use slint::platform::{Key, PointerEventButton, WindowEvent};
use slint::{ComponentHandle, SharedString};

fn press(window: &central_shell::CentralWin11Shell, text: SharedString, release: bool) {
    window
        .window()
        .dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    if release {
        window
            .window()
            .dispatch_event(WindowEvent::KeyReleased { text });
    }
}

pub fn shl_top_150_201_copilot_drawer_toggle() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralWin11Shell::new().expect("shell window");
        window.show().unwrap();
        window
            .window()
            .set_size(slint::LogicalSize::new(1680.0, 920.0));
        let bridge = window.global::<central_shell::CentralUiBridge>();

        let hidden: Vec<_> =
            ElementHandle::find_by_element_id(&window, "CentralWin11Shell::copilot-drawer")
                .collect();
        assert!(hidden.is_empty());

        // Ask Pepper is absent until Sprint 33 AI opt-in (`AGT.CMD.210.207.DSK`).
        assert!(
            ElementHandle::find_by_accessible_label(&window, "SHL.TOP.150.201.DSK")
                .next()
                .is_none()
        );
        window
            .global::<central_shell::Sprint33Bridge>()
            .set_ai_enabled(true);

        let toggle: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.TOP.150.201.DSK").collect();
        assert_eq!(toggle.len(), 1);
        assert_eq!(toggle[0].accessible_value().as_deref(), Some("closed"));

        toggle[0].single_click(PointerEventButton::Left).await;
        assert!(bridge.get_copilot_drawer_open());
        assert_eq!(toggle[0].accessible_value().as_deref(), Some("open"));
        let drawer: Vec<_> =
            ElementHandle::find_by_element_id(&window, "CentralWin11Shell::copilot-drawer")
                .collect();
        assert_eq!(drawer.len(), 1);
        assert!(
            (drawer[0].size().width - 320.0).abs() < 2.0,
            "drawer width {}",
            drawer[0].size().width
        );

        window.invoke_focus_topbar();
        let control: SharedString = Key::Control.into();
        press(&window, control.clone(), false);
        press(&window, SharedString::from("j"), true);
        press(&window, control, true);
        assert!(!bridge.get_copilot_drawer_open());
        assert_eq!(toggle[0].accessible_value().as_deref(), Some("closed"));
        let closed: Vec<_> =
            ElementHandle::find_by_element_id(&window, "CentralWin11Shell::copilot-drawer")
                .collect();
        assert!(closed.is_empty());

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
