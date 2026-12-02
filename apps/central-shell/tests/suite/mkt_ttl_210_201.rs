//! Dewey: `MKT.TTL.210.201.DSK` — Tab 3: install and uninstall in-shell Tools.

mod common;

pub fn mkt_ttl_210_201_install_uninstall_tools() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = common::open_marketplace();
        common::click_label(&window, "Show Tools").await;

        let before = common::label_value(&window, "MKT.TTL.210.201.DSK");
        assert!(
            before.contains("visible:Ledger|Billbot|Time Engine|Community Voting|Tax Calculators|"),
            "{before}"
        );
        assert!(before.contains("installed:"), "{before}");
        assert!(!before.contains("tool-ledger-finance|"), "{before}");

        common::click_label(&window, "Install tool-ledger-finance").await;
        let installed = common::label_value(&window, "MKT.TTL.210.201.DSK");
        assert!(
            installed.contains("installed:tool-ledger-finance|"),
            "{installed}"
        );

        common::click_label(&window, "Uninstall tool-ledger-finance").await;
        let removed = common::label_value(&window, "MKT.TTL.210.201.DSK");
        assert!(!removed.contains("tool-ledger-finance|"), "{removed}");

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
