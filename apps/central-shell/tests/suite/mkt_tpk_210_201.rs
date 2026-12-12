//! Dewey: `MKT.TPK.210.201.DSK` — Tab 2: preview and inject .pack templates.

mod common;

pub fn mkt_tpk_210_201_preview_inject_pack_templates() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = common::open_marketplace();
        common::click_label(&window, "MKT.TPK.210.201.DSK@tab").await;

        let before = common::label_value(&window, "MKT.TPK.210.201.DSK#text");
        assert!(
            before.contains("visible:Sovereign CRM|Second-Brain Journal|"),
            "{before}"
        );
        assert!(before.contains("preview:;"), "{before}");
        // The fourth pack (MKT.TPK.210.203.DSK) and Time blocking (CNTRL-F-061) are
        // listed but not installed.
        assert!(
            before.contains("Media library|Freelance & 1099 Financial Ops|Time blocking|"),
            "{before}"
        );
        assert!(!before.contains("injected:pack-freelance-ops"), "{before}");
        assert!(!before.contains("injected:pack-time-blocking"), "{before}");

        common::click_label(
            &window,
            "MKT.TPK.210.201.DSK@preview:pack-second-brain-journal",
        )
        .await;
        let preview = common::label_value(&window, "MKT.TPK.210.201.DSK#text");
        assert!(
            preview.contains("preview:pack-second-brain-journal;"),
            "{preview}"
        );
        assert!(
            preview.contains("types:Journal entry, Source note;"),
            "{preview}"
        );
        assert!(preview.contains("views:Daily journal;"), "{preview}");
        assert!(preview.contains("templates:Morning page;"), "{preview}");

        common::click_label(
            &window,
            "MKT.TPK.210.201.DSK@inject:pack-second-brain-journal",
        )
        .await;
        let injected = common::label_value(&window, "MKT.TPK.210.201.DSK#text");
        assert!(
            injected.contains("injected:pack-second-brain-journal|"),
            "{injected}"
        );
        assert!(!injected.contains("pack-sovereign-crm|"), "{injected}");

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
