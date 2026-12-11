//! Dewey: `MKT.TPL.110.101.DSK` — Plugins tab category chips (Tools folds in as a chip).

mod common;

use common::plugins::HELLO;

pub fn mkt_tpl_110_101_category_chips() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = common::open_marketplace();
        let (_dir, _runtime) = common::plugins::wire(
            &window,
            common::plugins::with_hello(vec![common::plugins::later()]),
        );
        common::click_label(&window, "MKT.TPL.210.201.DSK@tab").await;
        let hello = format!("MKT.TPL.310.101.DSK@{HELLO};*");
        let later = "MKT.TPL.310.101.DSK@central-plugin-later;*";
        assert_eq!(
            common::label_count(&window, "MKT.TPL.110.101.DSK@selected:"),
            1
        );
        assert_eq!(common::label_count(&window, &hello), 1);

        common::click_label(&window, "MKT.TPL.110.101.DSK@chip:tools").await;
        assert_eq!(
            common::label_count(&window, "MKT.TPL.110.101.DSK@selected:tools"),
            1
        );
        assert_eq!(common::label_count(&window, &hello), 0);
        assert_eq!(common::label_count(&window, later), 1);

        common::click_label(&window, "MKT.TPL.110.101.DSK@chip:misc").await;
        assert_eq!(common::label_count(&window, &hello), 1);
        assert_eq!(common::label_count(&window, later), 0);

        common::click_label(&window, "MKT.TPL.110.101.DSK@chip:").await;
        assert_eq!(common::label_count(&window, &hello), 1);
        assert_eq!(common::label_count(&window, later), 1);

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
