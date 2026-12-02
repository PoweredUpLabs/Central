//! Dewey: `SHL.SET.210.301.DSK` — Appearance settings include Omarchy theme-follow toggle.

use central_shell::{
    apply_mapped_theme, load_appearance_prefs, resolve_startup_theme, set_omarchy_theme_follow,
    AppDirs, MappedTheme,
};
use slint::ComponentHandle;
use std::fs;
use std::path::Path;

/// Appearance preference + design-token hook for the Omarchy theme-follow toggle.
///
/// Slint ownership for sprint 58 is `design-tokens.slint` only; the toggle defaults off (D12)
/// on `CentralTokens.omarchy-theme-follow` and is persisted under the Central config directory.
pub fn shl_set_210_301_theme_toggle() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    let tokens_src =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("ui/design-tokens.slint"))
            .expect("design-tokens.slint");
    assert!(
        tokens_src.contains("omarchy-theme-follow: false"),
        "appearance token hook must default off (D12)"
    );
    assert!(
        tokens_src.contains("in-out property <bool> omarchy-theme-follow"),
        "appearance settings bind the omarchy-theme-follow token hook"
    );

    let tmp = tempfile::tempdir().unwrap();
    let dirs = AppDirs {
        data: tmp.path().join("data"),
        config: tmp.path().join("config"),
        state: tmp.path().join("state"),
        cache: tmp.path().join("cache"),
        runtime: None,
    };
    fs::create_dir_all(&dirs.config).unwrap();

    let prefs = load_appearance_prefs(&dirs);
    assert!(
        !prefs.omarchy_theme_follow,
        "D12: Omarchy theme following must default off"
    );

    set_omarchy_theme_follow(&dirs, true).unwrap();
    assert!(load_appearance_prefs(&dirs).omarchy_theme_follow);
    set_omarchy_theme_follow(&dirs, false).unwrap();
    assert!(!load_appearance_prefs(&dirs).omarchy_theme_follow);

    slint::spawn_local(async move {
        let window = central_shell::CentralShell::new().expect("shell window");
        window.show().unwrap();
        let dark = MappedTheme::material_dark();
        apply_mapped_theme(&window, &dark, false);
        let bridge = window.global::<central_shell::CentralUiBridge>();
        assert_eq!(bridge.get_accent_theme().as_str(), "blue");
        assert_eq!(
            bridge.get_accent_hex().as_str(),
            central_shell::MATERIAL_DARK_ACCENT
        );

        let resolved = resolve_startup_theme(&dirs, &|_| None);
        assert!(resolved.used_fallback);

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
