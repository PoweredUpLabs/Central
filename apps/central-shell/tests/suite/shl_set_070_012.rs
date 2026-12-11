//! Dewey: `SHL.SET.070.012.DSK` — Settings › Privacy & sharing (title by value).

use i_slint_backend_testing::ElementHandle;
use slint::ComponentHandle;

use central_shell::{wire_settings_privacy_host, SettingsPrivacyHost};

/// The Privacy & sharing page shows its title; view tabs share the page Dewey code.
pub fn shl_set_070_012_privacy_sharing_page() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    slint::spawn_local(async move {
        let window = SettingsPrivacyHost::new().expect("privacy host");
        wire_settings_privacy_host(&window).expect("wire");
        window.show().unwrap();
        window
            .window()
            .set_size(slint::LogicalSize::new(1000.0, 1400.0));
        let titles: Vec<String> =
            ElementHandle::find_by_accessible_label(&window, "SHL.SET.070.012.DSK")
                .filter_map(|el| el.accessible_value().map(|v| v.to_string()))
                .collect();
        assert!(
            titles.iter().any(|t| t == "Privacy & sharing"),
            "page title by value: {titles:?}"
        );
        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}
