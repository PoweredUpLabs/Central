//! Dewey: `MKT.TOL.210.101.DSK` — Tools tab list order: tier, then name.

mod common;

pub fn mkt_tol_210_101_tool_order() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = common::open_marketplace();
        let (_dir, _runtime) = common::plugins::wire(
            &window,
            vec![
                common::plugins::later(),
                central_plugin_hello::central_plugin(),
            ],
        );
        common::click_label(&window, "MKT.TOL.210.201.DSK@tab").await;
        assert_eq!(
            common::label_value(&window, "MKT.TOL.210.101.DSK"),
            "order:central-plugin-later"
        );

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
