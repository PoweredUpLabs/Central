//! Dewey: `MKT.TPL.210.101.DSK` — Plugins tab list order: tier, then name.

mod common;

pub fn mkt_tpl_210_101_plugin_order() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = common::open_marketplace();
        let (_dir, _runtime) = common::plugins::wire(
            &window,
            vec![
                common::plugins::aardvark(),
                common::plugins::later(),
                central_plugin_hello::central_plugin(),
            ],
        );
        common::click_label(&window, "MKT.TPL.210.201.DSK@tab").await;
        assert_eq!(
            common::label_value(&window, "MKT.TPL.210.101.DSK"),
            "order:central-plugin-hello|central-plugin-later|aardvark-notes"
        );

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
