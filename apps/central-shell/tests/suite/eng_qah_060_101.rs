// Dewey: `ENG.QAH.060.101.BLD` — headless software-renderer visual harness (CNTRL-T-030).

include!("support/visual_harness.rs");

/// Dewey: `ENG.QAH.060.101.BLD`
pub fn eng_qah_060_101_software_renderer_produces_snapshot() {
    run_visual(
        VisualScreen::MainShell,
        VisualProfile::Desktop2560x1440,
        |window, _, profile| async move {
            let capture = capture_screen(&window, profile).await;
            assert!(
                capture.width > 100 && capture.height > 100,
                "snapshot should have non-trivial dimensions {}x{}",
                capture.width,
                capture.height
            );
            let catalog = central_shell::load_shell_font_catalog();
            let bridge = window.global::<central_shell::CentralUiBridge>();
            assert_eq!(bridge.get_ui_font_family().as_str(), catalog.ui_family);
        },
    );
}
