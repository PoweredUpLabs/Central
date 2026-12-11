//! Dewey: `MKT.TPL.210.201.DSK` — Plugins tab: install and uninstall a plugin.

mod common;

use common::plugins::{wait_until, HELLO};

pub fn mkt_tpl_210_201_install_plugins() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = common::open_marketplace();
        let (dir, runtime) = common::plugins::wire(&window, common::plugins::with_hello(vec![]));
        common::click_label(&window, "MKT.TPL.210.201.DSK@tab").await;
        assert_eq!(
            common::label_value(&window, "MKT.STR.010.001.DSK#text"),
            "Central Marketplace|plugins"
        );

        common::click_label(&window, &format!("MKT.TPL.210.201.DSK@install:{HELLO}")).await;
        let uninstall = format!("MKT.TPL.210.201.DSK@uninstall:{HELLO}");
        assert!(wait_until(|| common::label_count(&window, &uninstall) == 1).await);
        assert!(runtime.prefs().is_installed(HELLO));
        let saved = std::fs::read_to_string(dir.path().join("plugins.toml")).unwrap();
        assert!(saved.contains(HELLO), "{saved}");

        common::click_label(&window, &uninstall).await;
        let install = format!("MKT.TPL.210.201.DSK@install:{HELLO}");
        assert!(wait_until(|| common::label_count(&window, &install) == 1).await);
        assert!(!runtime.prefs().is_installed(HELLO));

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
