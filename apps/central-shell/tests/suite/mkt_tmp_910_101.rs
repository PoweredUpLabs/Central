//! Dewey: `MKT.TMP.910.101.DSK` — Plugins tab empty and incompatible states.

mod common;

pub fn mkt_tmp_910_101_empty_and_incompatible() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let empty = common::open_marketplace();
        let (_dir, _runtime) = common::plugins::wire(&empty, vec![]);
        common::click_label(&empty, "MKT.TMP.210.201.DSK@tab").await;
        assert_eq!(common::label_value(&empty, "MKT.TMP.910.101.DSK"), "empty");
        slint::ComponentHandle::hide(&empty).unwrap();

        let window = common::open_marketplace();
        let (_dir2, _runtime2) = common::plugins::wire(
            &window,
            common::plugins::with_hello(vec![common::plugins::later()]),
        );
        common::click_label(&window, "MKT.TMP.210.201.DSK@tab").await;
        assert_eq!(common::label_count(&window, "MKT.TMP.910.101.DSK@empty"), 0);
        let reason = common::label_value(
            &window,
            "MKT.TMP.910.101.DSK@incompatible:central-plugin-later:*",
        );
        assert!(reason.contains("Needs plugin SDK 9"), "{reason}");
        assert_eq!(
            common::label_count(&window, "MKT.TMP.210.201.DSK@install:central-plugin-later"),
            0
        );
        assert_eq!(
            common::label_count(
                &window,
                "MKT.TMP.910.101.DSK@incompatible:central-plugin-hello:*"
            ),
            0
        );

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
