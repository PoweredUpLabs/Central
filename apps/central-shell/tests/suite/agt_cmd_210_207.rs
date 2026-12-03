//! Dewey: `AGT.CMD.210.207.DSK` — every AI surface stays hidden until AI is on.

use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;

pub fn agt_cmd_210_207_ai_surfaces_absent_until_turned_on() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralShell::new().expect("shell");
        window.show().unwrap();
        window
            .window()
            .set_size(slint::LogicalSize::new(1680.0, 920.0));
        let bridge = window.global::<central_shell::CentralUiBridge>();
        assert!(!bridge.get_ai_enabled());

        // Gate lives in Settings · Editor (SHL.SET.070.004) as the Pepper switch.
        let opener: Vec<_> =
            ElementHandle::find_by_element_id(&window, "CentralShell::open-settings").collect();
        assert!(!opener.is_empty(), "settings opener");
        opener[0].single_click(PointerEventButton::Left).await;
        assert!(bridge.get_settings_modal_open());
        ElementHandle::find_by_accessible_label(&window, "SHL.SET.070.004.DSK-nav")
            .next()
            .expect("settings page Editor")
            .single_click(PointerEventButton::Left)
            .await;

        let gate: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "AGT.CMD.210.207.DSK").collect();
        assert_eq!(gate.len(), 1, "AI gate in settings");
        assert_eq!(gate[0].accessible_checked(), Some(false));

        // Pepper pin stays absent while AI is off.
        let pepper: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.CHN.120.201.DSK").collect();
        assert!(pepper.is_empty());

        gate[0].single_click(PointerEventButton::Left).await;
        assert!(bridge.get_ai_enabled());
        assert_eq!(gate[0].accessible_checked(), Some(true));
        assert_eq!(
            ElementHandle::find_by_accessible_label(&window, "SHL.CHN.120.201.DSK").count(),
            1
        );
        let _ = slint::quit_event_loop();
    })
    .expect("spawn");
    slint::run_event_loop().expect("loop");
}
