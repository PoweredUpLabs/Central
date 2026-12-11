//! Dewey: `AGT.CMD.210.207.DSK` — AI surfaces stay hidden until AI is on.

use central_plugin_sdk::SettingValue;
use slint::ComponentHandle;

#[path = "common/plugins.rs"]
mod plugins;

const AI: &str = "central-plugin-ai";

pub fn agt_cmd_210_207_ai_surfaces_absent_until_turned_on() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralShell::new().expect("shell");
        window.show().unwrap();
        let (_dir, runtime) = plugins::wire(
            &window,
            vec![central_plugin_ai::central_plugin()],
        );
        runtime.install(AI).expect("install ai");
        central_shell::plugin_ui::sync_all(&window, runtime.host());

        assert!(
            i_slint_backend_testing::ElementHandle::find_by_accessible_label(
                &window,
                "SHL.TOP.150.201.DSK"
            )
            .next()
            .is_none()
        );

        runtime
            .set_setting(
                AI,
                central_plugin_ai::chrome::SETTINGS_AI,
                "ai_enabled",
                SettingValue::Bool(true),
            )
            .expect("ai on");
        central_shell::plugin_ui::sync_all(&window, runtime.host());
        assert_eq!(
            i_slint_backend_testing::ElementHandle::find_by_accessible_label(
                &window,
                "SHL.CHN.120.201.DSK"
            )
            .count(),
            1
        );
        let _ = slint::quit_event_loop();
    })
    .expect("spawn");
    slint::run_event_loop().expect("loop");
}