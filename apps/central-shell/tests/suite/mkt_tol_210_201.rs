//! Dewey: `MKT.TOL.210.201.DSK` — Tools tab: install and uninstall a tool listing.

mod common;

use common::plugins::wait_until;

const TOOL_ID: &str = "test-tool-install";

pub fn mkt_tol_210_201_install_tools() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = common::open_marketplace();
        let tool = common::plugins::stub(
            "[plugin]\nid = \"test-tool-install\"\nname = \"Test tool\"\nversion = \"0.1.0\"\nsdk = \"0.1\"\n\
             tier = \"community\"\ncategory = \"tools\"\nsummary = \"Installable tool.\"\n",
        );
        let (dir, runtime) = common::plugins::wire(&window, vec![tool]);
        common::click_label(&window, "MKT.TOL.210.201.DSK@tab").await;
        assert_eq!(
            common::label_value(&window, "MKT.STR.010.001.DSK#text"),
            "Central Marketplace|tools"
        );

        common::click_label(&window, &format!("MKT.TOL.210.201.DSK@install:{TOOL_ID}")).await;
        let uninstall = format!("MKT.TOL.210.201.DSK@uninstall:{TOOL_ID}");
        assert!(wait_until(|| common::label_count(&window, &uninstall) == 1).await);
        assert!(runtime.prefs().is_installed(TOOL_ID));
        let saved = std::fs::read_to_string(dir.path().join("plugins.toml")).unwrap();
        assert!(saved.contains(TOOL_ID), "{saved}");

        common::click_label(&window, &uninstall).await;
        let install = format!("MKT.TOL.210.201.DSK@install:{TOOL_ID}");
        assert!(wait_until(|| common::label_count(&window, &install) == 1).await);
        assert!(!runtime.prefs().is_installed(TOOL_ID));

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
