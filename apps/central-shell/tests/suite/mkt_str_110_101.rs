//! Dewey: `MKT.STR.110.101.DSK` — Marketplace search field.

mod common;

pub fn mkt_str_110_101_marketplace_search_field() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = common::open_marketplace();
        common::click_label(&window, "MKT.PCK.210.201.DSK@tab").await;
        assert_eq!(
            common::label_value(&window, "MKT.STR.010.001.DSK#text"),
            "Central Marketplace|packs"
        );

        let search = common::label_value(&window, "MKT.STR.110.101.DSK");
        assert_eq!(search, "");
        common::click_label(&window, "MKT.STR.110.101.DSK").await;
        for character in ["j", "o", "u", "r"] {
            common::press(&window, character);
        }

        assert_eq!(common::label_value(&window, "MKT.STR.110.101.DSK"), "jour");
        let packs = common::label_value(&window, "MKT.PCK.210.201.DSK#text");
        assert!(
            packs.contains("visible:Second-Brain Journal|;"),
            "filtered packs were {packs}"
        );
        assert!(
            !packs.contains("Sovereign CRM|"),
            "CRM should be filtered out, saw {packs}"
        );

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
