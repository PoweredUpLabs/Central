//! Dewey: `CVS.PNL.030.001.DSK` — plugin setup modal frame (CNTRL-F-050, #263).
//!
//! A plugin command picked in Ctrl+K opens the plugin's setup panel in the centred modal:
//! step header, body nodes by kind, footer. Esc sends Cancel and closes it.

use i_slint_backend_testing::ElementHandle;
use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, SharedString};

#[path = "common/plugins.rs"]
mod plugins;
#[path = "common/setup_plugin.rs"]
mod setup_plugin;

const FRAME: &str = "CVS.PNL.030.001.DSK";
const FOOTER: &str = "CVS.PNL.030.201.DSK";

fn values(window: &central_shell::CentralShell, label: &str) -> Vec<String> {
    ElementHandle::find_by_accessible_label(window, label)
        .map(|e| e.accessible_value().unwrap_or_default().to_string())
        .collect()
}

pub fn cvs_pnl_030_001_setup_modal_opens_from_ctrl_k() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralShell::new().expect("shell");
        window.show().unwrap();
        let (plugin, state) = setup_plugin::plugin();
        let (_dir, runtime) = plugins::wire(&window, vec![plugin]);
        let _vault = setup_plugin::install(runtime);
        central_shell::plugin_ui::wire_plugin_ui(&window, runtime);
        central_shell::plugin_ui::sync_all(&window, runtime.host());
        assert!(values(&window, FRAME).is_empty(), "closed at start");

        // Ctrl+K command row: `cmd:<plugin>/<command>`.
        window
            .global::<central_shell::PluginUiBridge>()
            .invoke_run_palette_command(
                format!("cmd:{}/{}", setup_plugin::ID, setup_plugin::COMMAND).into(),
            );
        let open = format!("{}/{};step:1", setup_plugin::ID, setup_plugin::PANEL);
        assert!(
            plugins::wait_until(|| values(&window, FRAME) == [open.clone()]).await,
            "modal open on step 1: {:?}",
            values(&window, FRAME)
        );
        let bridge = window.global::<central_shell::PluginUiBridge>();
        assert_eq!(bridge.get_setup_steps(), 2);
        assert_eq!(bridge.get_setup_step_name().as_str(), "Your name");
        // Body: the name field, selected by the code before `@`.
        assert_eq!(values(&window, "field"), ["name"]);
        // Footer: Cancel and Next, not in the body.
        assert_eq!(values(&window, FOOTER), ["cancel", "next"]);

        // Esc sends Cancel and closes the modal.
        window.window().dispatch_event(WindowEvent::KeyPressed {
            text: SharedString::from(Key::Escape),
        });
        window.window().dispatch_event(WindowEvent::KeyReleased {
            text: SharedString::from(Key::Escape),
        });
        assert!(
            plugins::wait_until(|| values(&window, FRAME).is_empty()).await,
            "Esc closes the modal"
        );
        let events = state.lock().unwrap().events.clone();
        assert_eq!(events.len(), 1, "{events:?}");
        assert_eq!(events[0].0, "CVS.PNL.030.201.DSK@cancel");

        let _ = slint::quit_event_loop();
    })
    .expect("spawn");
    slint::run_event_loop().expect("loop");
}
