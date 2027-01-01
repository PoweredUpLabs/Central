//! Dewey: `SHL.TOP.150.201.DSK` — Ask Central Agent `Ctrl+J` opens and closes the chat. The top bar
//! itself has no button for it since it was rebuilt from the library.

use central_plugin_sdk::SettingValue;
use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, SharedString};

#[path = "common/plugins.rs"]
mod plugins;

const AI: &str = "central-plugin-ai";

fn press(window: &central_shell::CentralShell, text: SharedString, release: bool) {
    window
        .window()
        .dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    if release {
        window
            .window()
            .dispatch_event(WindowEvent::KeyReleased { text });
    }
}

pub fn shl_top_150_201_central_talk_drawer_toggle() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralShell::new().expect("shell window");
        window.show().unwrap();
        let (_dir, runtime) = plugins::wire(&window, vec![central_plugin_ai::central_plugin()]);
        central_shell::plugin_ui::wire_plugin_ui(&window, runtime);
        runtime.install(AI).expect("install");
        runtime
            .set_setting(
                AI,
                central_plugin_ai::chrome::SETTINGS_AI,
                "ai_enabled",
                SettingValue::Bool(true),
            )
            .expect("ai on");
        central_shell::plugin_ui::sync_all(&window, runtime.host());

        let bridge = window.global::<central_shell::PluginUiBridge>();
        assert!(!bridge.get_central_talk_open());
        for open in [true, false, true] {
            window.invoke_focus_topbar();
            let control: SharedString = Key::Control.into();
            press(&window, control.clone(), false);
            press(&window, SharedString::from("j"), true);
            press(&window, control, true);
            assert!(
                plugins::wait_until(|| bridge.get_central_talk_open() == open).await,
                "Ctrl+J should leave the chat open: {open}"
            );
        }

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
