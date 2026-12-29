//! Dewey: `SHL.RAL.210.207.DSK` — Shared data link opens Privacy & sharing filtered to the Space.

#![allow(dead_code, unused_imports)]
include!("support/cvs_blk_harness.rs");

use central_shell::{bind_snapshot_to_slint, wire_settings_privacy_shell, CentralShell};
use db_core::VaultManager;
use ui_bridge::UiViewportSnapshot;

const SPACE: &str = "space-personal-vault";

/// Settings › Shared data opens Privacy & sharing with a Space filter.
pub fn shl_ral_210_207_shared_data_opens_privacy() {
    let _guard = lock_slint();
    let dir = tempfile::tempdir().expect("tmpdir");
    let vault = std::sync::Arc::new(std::sync::Mutex::new(
        VaultManager::init_or_load(dir.path()).expect("vault"),
    ));

    slint::spawn_local(async move {
        let window = CentralShell::new().expect("shell");
        wire_settings_privacy_shell(&window, vault.clone());
        window.show().unwrap();
        let snapshot = UiViewportSnapshot::from_vault(&vault.lock().expect("vault"), SPACE);
        bind_snapshot_to_slint(&window, &snapshot);

        window
            .global::<central_shell::CentralUiBridge>()
            .set_settings_modal_open(true);
        slint::platform::update_timers_and_animations();
        ElementHandle::find_by_accessible_label(&window, "SHL.RAL.210.207.DSK")
            .next()
            .expect("SHL.RAL.210.207.DSK")
            .single_click(PointerEventButton::Left)
            .await;

        let bridge = window.global::<central_shell::SettingsPrivacyBridge>();
        assert_eq!(
            bridge.get_space_filter().to_string(),
            "Personal Space",
            "space filter chip shows the Space display name"
        );
        assert!(window
            .global::<central_shell::CentralUiBridge>()
            .get_settings_modal_open());
        let titles: Vec<String> =
            ElementHandle::find_by_accessible_label(&window, "SHL.SET.070.012.DSK")
                .filter_map(|el| el.accessible_value().map(|v| v.to_string()))
                .collect();
        assert!(
            titles.iter().any(|t| t == "Privacy & sharing"),
            "privacy page visible: {titles:?}"
        );
        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}
