//! Dewey: `SHL.CHN.120.201.DSK` — Pepper HQ channel pin (plugin slot).

use central_plugin_sdk::SettingValue;
use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;

#[path = "common/plugins.rs"]
mod plugins;

const AI: &str = "central-plugin-ai";

pub fn shl_chn_120_201_pepper_hq_pin() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralShell::new().expect("shell");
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

        let pin: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.CHN.120.201.DSK").collect();
        assert_eq!(pin.len(), 1);
        pin[0].single_click(PointerEventButton::Left).await;
        assert_eq!(
            window
                .global::<central_shell::CentralUiBridge>()
                .get_channels_active_pin()
                .as_str(),
            "pepper_hq"
        );
        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}