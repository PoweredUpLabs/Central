//! Dewey: `MKT.TPL.210.201.DSK` — Tab 4: install Plugins and connectors.

mod common;

pub fn mkt_tpl_210_201_install_plugins() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = common::open_marketplace();
        common::click_label(&window, "MKT.TPL.210.201.DSK@tab").await;

        let before = common::label_value(&window, "MKT.TPL.210.201.DSK#text");
        assert!(
            before.contains("visible:Banking Sync|Gmail|Google Calendar|Solana NFC|Media Automation|Anytype MCP|"),
            "{before}"
        );
        assert!(!before.contains("conn-banking-sync|"), "{before}");

        common::click_label(&window, "MKT.TPL.210.201.DSK@install:conn-banking-sync").await;
        let installed = common::label_value(&window, "MKT.TPL.210.201.DSK#text");
        assert!(
            installed.contains("installed:conn-banking-sync|"),
            "{installed}"
        );
        assert!(!installed.contains("conn-gmail|"), "{installed}");

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
