// Dewey: `DEV.TST.060.202.BLD` — pixel regression against approved PNGs (CNTRL-T-030).

include!("support/visual_harness.rs");
include!("support/visual_pixel.rs");

fn pixel_test(screen: VisualScreen, profile: VisualProfile) {
    run_visual(screen, profile, |window, screen, profile| async move {
        let capture = capture_screen(&window, profile).await;
        let reference = reference_png_path(screen, profile);
        if let Err(err) =
            compare_rgba_to_reference(&reference, capture.width, capture.height, &capture.rgba)
        {
            panic!("{err}");
        }
        if let Some(score) = figma_similarity_score(
            &figma_png_path(screen, profile),
            capture.width,
            capture.height,
            &capture.rgba,
        ) {
            eprintln!(
                "figma similarity {}/{}: {:.1}%",
                screen.slug(),
                profile.slug(),
                score * 100.0
            );
        }
    });
}

macro_rules! pixel_case {
    ($name:ident, $screen:expr, $profile:expr) => {
        #[doc = "Dewey: `DEV.TST.060.202.BLD`"]
        pub fn $name() {
            pixel_test($screen, $profile);
        }
    };
}

pixel_case!(
    dev_tst_060_202_main_shell_desktop,
    VisualScreen::MainShell,
    VisualProfile::Desktop2560x1440
);
pixel_case!(
    dev_tst_060_202_main_shell_ultrawide,
    VisualScreen::MainShell,
    VisualProfile::Ultrawide3440x1440
);
pixel_case!(
    dev_tst_060_202_main_shell_phone,
    VisualScreen::MainShell,
    VisualProfile::Phone390x844At3x
);
pixel_case!(
    dev_tst_060_202_object_editor_desktop,
    VisualScreen::ObjectEditorRightSideRail,
    VisualProfile::Desktop2560x1440
);
pixel_case!(
    dev_tst_060_202_object_editor_ultrawide,
    VisualScreen::ObjectEditorRightSideRail,
    VisualProfile::Ultrawide3440x1440
);
pixel_case!(
    dev_tst_060_202_object_editor_phone,
    VisualScreen::ObjectEditorRightSideRail,
    VisualProfile::Phone390x844At3x
);
