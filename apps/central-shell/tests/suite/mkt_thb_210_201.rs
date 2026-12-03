//! Dewey: `MKT.THB.210.201.DSK` — Tab 1: browse and join Community Hubs.

mod common;

pub fn mkt_thb_210_201_browse_join_community_hubs() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = common::open_marketplace();
        let before = common::label_value(&window, "MKT.THB.210.201.DSK#text");
        assert!(
            before.contains("visible:Custom user-hosted hub|"),
            "{before}"
        );
        assert!(before.contains("relay:relay.central.local|"), "{before}");
        assert!(before.contains("joined:"), "{before}");
        assert!(!before.contains("hub-custom|"), "{before}");
        assert!(
            !before.contains("SubTerra") && !before.contains("Axiom"),
            "{before}"
        );

        common::click_label(&window, "MKT.THB.210.201.DSK@join:hub-custom").await;

        let after = common::label_value(&window, "MKT.THB.210.201.DSK#text");
        assert!(after.contains("joined:hub-custom|"), "{after}");
        assert!(after.contains("relay:relay.central.local|"), "{after}");

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
