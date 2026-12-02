//! Dewey: `MKT.TPK.210.201.DSK` — Tab 2: preview and inject .pack templates.

mod common;

pub fn mkt_tpk_210_201_preview_inject_pack_templates() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = common::open_marketplace();
        common::click_label(&window, "Show Packs").await;

        let before = common::label_value(&window, "MKT.TPK.210.201.DSK");
        assert!(
            before.contains("visible:Sovereign CRM|Second-Brain Journal|"),
            "{before}"
        );
        assert!(before.contains("preview:;"), "{before}");
        assert!(!before.contains("Freelance"), "{before}");

        common::click_label(&window, "Preview pack-second-brain-journal").await;
        let preview = common::label_value(&window, "MKT.TPK.210.201.DSK");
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

        common::click_label(&window, "Inject pack-second-brain-journal").await;
        let injected = common::label_value(&window, "MKT.TPK.210.201.DSK");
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
