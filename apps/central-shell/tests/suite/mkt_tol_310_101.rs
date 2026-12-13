//! Dewey: `MKT.TOL.310.101.DSK` — Tool card: tier badge and category.

mod common;

pub fn mkt_tol_310_101_tool_card() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = common::open_marketplace();
        let (_dir, _runtime) = common::plugins::wire(&window, vec![common::plugins::later()]);
        common::click_label(&window, "MKT.TOL.210.201.DSK@tab").await;
        assert_eq!(
            common::label_value(&window, "MKT.TOL.310.101.DSK@central-plugin-later;*"),
            "central-plugin-later;tier:central-verified;category:tools;connects:"
        );

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
