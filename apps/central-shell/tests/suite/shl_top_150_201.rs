//! Dewey: `SHL.TOP.150.201.DSK` — Ask Pepper top bar control (plugin slot).

use central_plugin_sdk::SettingValue;
use i_slint_backend_testing::ElementHandle;
use slint::platform::{Key, PointerEventButton, WindowEvent};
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

pub fn shl_top_150_201_copilot_drawer_toggle() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralShell::new().expect("shell window");
        window.show().unwrap();
        let (_dir, runtime) = plugins::wire(
            &window,
            vec![central_plugin_ai::central_plugin()],
        );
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

        let toggle: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.TOP.150.201.DSK").collect();
        assert_eq!(toggle.len(), 1);
        assert_eq!(toggle[0].accessible_value().as_deref(), Some("closed"));

        toggle[0].single_click(PointerEventButton::Left).await;
        assert_eq!(toggle[0].accessible_value().as_deref(), Some("open"));

        window.invoke_focus_topbar();
        let control: SharedString = Key::Control.into();
        press(&window, control.clone(), false);
        press(&window, SharedString::from("j"), true);
        press(&window, control, true);
        assert_eq!(toggle[0].accessible_value().as_deref(), Some("closed"));

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}