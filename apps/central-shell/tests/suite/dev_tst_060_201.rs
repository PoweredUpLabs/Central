// Dewey: `DEV.TST.060.201.BLD` — strict Figma layer boxes within 1px (gated, CNTRL-T-030).
// Enabled only when `CENTRAL_VISUAL_LAYOUT_CHECK=1` and fixture boxes exist.

include!("support/visual_harness.rs");

use std::fs;

#[derive(serde::Deserialize)]
struct BoxFixture {
    code: String,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
}

fn layout_allowed() -> bool {
    std::env::var("CENTRAL_VISUAL_LAYOUT_CHECK").is_ok_and(|v| v == "1")
}

fn check_layout(screen: VisualScreen, profile: VisualProfile) {
    if !layout_allowed() {
        eprintln!(
            "skip DEV.TST.060.201 {}/{} (set CENTRAL_VISUAL_LAYOUT_CHECK=1 when Figma frames align)",
            screen.slug(),
            profile.slug()
        );
        return;
    }
    let boxes_path = figma_boxes_path(screen, profile);
    if !boxes_path.is_file() {
        panic!(
            "CENTRAL_VISUAL_LAYOUT_CHECK=1 but missing {}",
            boxes_path.display()
        );
    }
    let raw = fs::read_to_string(&boxes_path).expect("read figma boxes");
    let expected: Vec<BoxFixture> = serde_json::from_str(&raw).expect("parse figma boxes");

    run_visual(screen, profile, |window, _, profile| async move {
        let _capture = capture_screen(&window, profile).await;
        let codes: Vec<&str> = expected.iter().map(|b| b.code.as_str()).collect();
        let actual = dewey_boxes_for_codes(&window, &codes);
        for want in &expected {
            let Some(have) = actual.iter().find(|b| b.code == want.code) else {
                panic!("missing Dewey element {}", want.code);
            };
            let dx = (have.x - want.x).abs();
            let dy = (have.y - want.y).abs();
            let dw = (have.width - want.width).abs();
            let dh = (have.height - want.height).abs();
            if dx > 1.0 || dy > 1.0 || dw > 1.0 || dh > 1.0 {
                panic!(
                    "{}: expected ({}, {}, {}, {}), got ({}, {}, {}, {})",
                    want.code,
                    want.x,
                    want.y,
                    want.width,
                    want.height,
                    have.x,
                    have.y,
                    have.width,
                    have.height
                );
            }
        }
    });
}

/// Dewey: `DEV.TST.060.201.BLD` (gated)
pub fn dev_tst_060_201_main_shell_desktop_layout() {
    check_layout(VisualScreen::MainShell, VisualProfile::Desktop2560x1440);
}
