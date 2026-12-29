//! Dewey: `EXT.MKT.314.101.DSK` — Tool card: tier badge and category.

mod common;

pub fn ext_mkt_314_101_tool_card() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = common::open_marketplace();
        let (_dir, _runtime) = common::plugins::wire(&window, vec![common::plugins::later()]);
        common::click_label(&window, "EXT.MKT.214.201.DSK@tab").await;
        assert_eq!(
            common::label_value(&window, "EXT.MKT.314.101.DSK@central-plugin-later;*"),
            "central-plugin-later;tier:central-verified;category:tools;connects:"
        );

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
