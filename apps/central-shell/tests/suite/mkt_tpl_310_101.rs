//! Dewey: `MKT.TPL.310.101.DSK` — Plugin card: tier badge, category and network domains.

mod common;

pub fn mkt_tpl_310_101_plugin_card() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = common::open_marketplace();
        let (_dir, _runtime) = common::plugins::wire(
            &window,
            common::plugins::with_hello(vec![common::plugins::aardvark()]),
        );
        common::click_label(&window, "MKT.TPL.210.201.DSK@tab").await;
        assert_eq!(
            common::label_value(&window, "MKT.TPL.310.101.DSK@central-plugin-hello;*"),
            "central-plugin-hello;tier:central-verified;category:misc;connects:"
        );
        assert_eq!(
            common::label_value(&window, "MKT.TPL.310.101.DSK@aardvark-notes;*"),
            "aardvark-notes;tier:community;category:productivity;connects:api.example.com"
        );

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
