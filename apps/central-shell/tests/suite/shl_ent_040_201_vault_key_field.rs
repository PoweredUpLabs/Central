//! Dewey: `SHL.ENT.040.201.DSK` (proposed) — VaultKeyField blur is default; eye toggles reveal.

use slint::platform::PointerEventButton;
use slint::ComponentHandle;

use central_shell::{CentralShell, OnboardingUiBridge};

fn one(window: &CentralShell, code: &str) -> i_slint_backend_testing::ElementHandle {
    let all: Vec<_> =
        i_slint_backend_testing::ElementHandle::find_by_accessible_label(window, code).collect();
    assert_eq!(all.len(), 1, "expected one element labelled {code}");
    all.into_iter().next().unwrap()
}

fn run<Fut>(f: impl FnOnce(CentralShell) -> Fut + 'static)
where
    Fut: std::future::Future<Output = ()> + 'static,
{
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    slint::spawn_local(async move {
        let window = CentralShell::new().expect("shell window");
        window
            .window()
            .set_size(slint::LogicalSize::new(1280.0, 900.0));
        window.show().unwrap();
        f(window).await;
        let _ = slint::quit_event_loop();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}

/// Dewey: `SHL.ENT.040.201.DSK`
pub fn shl_ent_040_201_vault_key_field_blur_default_and_eye() {
    let dir = tempfile::tempdir().unwrap();
    let data_dir = dir.path().join("vault");
    let folder = dir.path().join("picked");
    run(move |window| async move {
        central_shell::wire_onboarding(
            &window,
            data_dir,
            std::sync::Arc::new(std::sync::Mutex::new(None)),
        );
        let bridge = window.global::<OnboardingUiBridge>();
        for label in [
            "SHL.ONB.010.201.DSK",
            "Just me",
            "Continue",
            "Not now",
            "Continue",
            "Continue",
        ] {
            one(&window, label)
                .single_click(PointerEventButton::Left)
                .await;
        }
        assert_eq!(bridge.get_step(), "name-vault");
        bridge.set_vault_name("Home".into());
        one(&window, "Continue")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(bridge.get_step(), "choose-location");
        bridge.set_folder_path(folder.display().to_string().into());
        one(&window, "Continue")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(bridge.get_step(), "your-key");

        let field = one(&window, "SHL.ONB.010.201.DSK-phrase");
        assert_eq!(
            field.accessible_value().as_deref(),
            Some("hidden"),
            "key starts blurred for accessibility"
        );
        assert!(!bridge.get_phrase_key_revealed());

        one(&window, "SHL.ONB.010.201.DSK-phrase-eye")
            .single_click(PointerEventButton::Left)
            .await;
        assert!(bridge.get_phrase_key_revealed());
        assert_eq!(
            one(&window, "SHL.ONB.010.201.DSK-phrase")
                .accessible_value()
                .as_deref(),
            Some("visible")
        );

        one(&window, "SHL.ONB.010.201.DSK-phrase-eye")
            .single_click(PointerEventButton::Left)
            .await;
        assert!(!bridge.get_phrase_key_revealed());
    });
}
