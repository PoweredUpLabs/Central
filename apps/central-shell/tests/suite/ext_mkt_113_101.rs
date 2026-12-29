//! Dewey: `EXT.MKT.113.101.DSK` — Plugins tab category chips (plugins only; tools on EXT.MKT.214).

mod common;

use common::plugins::HELLO;

pub fn ext_mkt_113_101_category_chips() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = common::open_marketplace();
        let (_dir, _runtime) = common::plugins::wire(
            &window,
            common::plugins::with_hello(vec![
                common::plugins::later(),
                common::plugins::aardvark(),
            ]),
        );
        common::click_label(&window, "EXT.MKT.213.201.DSK@tab").await;
        let hello = format!("EXT.MKT.313.101.DSK@{HELLO};*");
        let aardvark = "EXT.MKT.313.101.DSK@aardvark-notes;*";
        let later = "EXT.MKT.313.101.DSK@central-plugin-later;*";
        assert_eq!(
            common::label_count(&window, "EXT.MKT.113.101.DSK@selected:"),
            1
        );
        assert_eq!(common::label_count(&window, &hello), 1);
        assert_eq!(common::label_count(&window, &later), 0);

        common::click_label(&window, "EXT.MKT.113.101.DSK@chip:productivity").await;
        assert_eq!(common::label_count(&window, &hello), 0);
        assert_eq!(common::label_count(&window, aardvark), 1);

        common::click_label(&window, "EXT.MKT.113.101.DSK@chip:misc").await;
        assert_eq!(common::label_count(&window, &hello), 1);
        assert_eq!(common::label_count(&window, aardvark), 0);

        common::click_label(&window, "EXT.MKT.113.101.DSK@chip:").await;
        assert_eq!(common::label_count(&window, &hello), 1);
        assert_eq!(common::label_count(&window, aardvark), 1);

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
