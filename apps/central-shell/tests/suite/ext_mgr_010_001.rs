//! Dewey: `EXT.MGR.010.001.DSK` — the extension hub screen, with `.110.101` (search),
//! `.120.201` (item header), `.220.101` (list in the side rail), `.410.101` (remove dialog)
//! and `.910.101` (nothing installed).

mod common;

use central_shell::{CentralUiBridge, ExtensionHubBridge};
use common::plugins::{wait_until, HELLO};
use slint::ComponentHandle;

const SPACE: &str = "space-personal-vault";

pub fn ext_mgr_010_001_hub_lists_and_removes_what_is_installed() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    let dir = tempfile::tempdir().expect("temp vault");
    let vault = db_core::VaultManager::init_or_load(dir.path()).expect("vault");
    let vault = std::sync::Arc::new(std::sync::Mutex::new(vault));

    slint::spawn_local(async move {
        let window = central_shell::CentralShell::new().expect("shell window");
        window.show().expect("show shell");
        window
            .window()
            .set_size(slint::LogicalSize::new(1680.0, 2200.0));
        central_shell::wire_marketplace_packs(&window, vault.clone());
        let (_cfg, runtime) = common::plugins::wire(&window, common::plugins::with_hello(vec![]));
        runtime.connect_vault(vault.clone());
        central_shell::extension_hub::wire_extension_hub(&window, runtime);
        let hub = window.global::<ExtensionHubBridge>();
        let shell = window.global::<CentralUiBridge>();
        let count = |label: &str| common::label_count(&window, label);

        // Nothing installed: the empty state, whose Get new opens the Marketplace.
        hub.set_open(true);
        assert!(wait_until(|| count("EXT.MGR.910.101.DSK#groupbox") == 1).await);
        common::click_label(&window, "EXT.MGR.910.101.DSK@get-new").await;
        assert!(shell.get_extension_library_open());

        // What the Marketplace installs shows once it closes: tools, plugins, then packs.
        runtime.install(HELLO).expect("install hello");
        {
            let v = vault.lock().expect("vault");
            let pack = installed_surfaces::media_library_pack();
            installed_surfaces::install_type_pack(&v, SPACE, &pack).expect("pack");
        }
        shell.set_extension_library_open(false);
        let hello = format!("plugin:{HELLO}");
        let hello_row = format!("EXT.MGR.220.101.DSK@{hello}");
        let pack_row = "EXT.MGR.220.101.DSK@pack:pack-media-library";
        assert!(wait_until(|| count(&hello_row) == 1 && count(pack_row) == 1).await);
        assert_eq!(count("EXT.MGR.910.101.DSK"), 0);
        assert_eq!(
            common::label_value(&window, "EXT.MGR.120.201.DSK#groupbox"),
            "Hello"
        );

        // Search installed keeps only the matching rows.
        hub.invoke_search("media".into());
        assert!(wait_until(|| count(&hello_row) == 0 && count(pack_row) == 1).await);
        assert_eq!(
            common::label_value(&window, "EXT.MGR.110.101.DSK#groupbox"),
            "media"
        );
        hub.invoke_search("".into());
        assert!(wait_until(|| count(&hello_row) == 1).await);

        // A plugin's own settings save.
        common::click_label(&window, "EXT.MGR.010.001.DSK@field:loud").await;
        assert!(
            wait_until(|| matches!(
                runtime.prefs().setting(HELLO, "loud"),
                Some(central_plugin_sdk::SettingValue::Bool(true))
            ))
            .await
        );

        // A pack lists what is in it.
        common::click_label(&window, pack_row).await;
        assert!(wait_until(|| count("EXT.MGR.010.001.DSK@open-type:book") == 1).await);

        // Remove asks first; Cancel keeps it.
        common::click_label(&window, "EXT.MGR.120.201.DSK@remove").await;
        assert_eq!(
            common::label_value(&window, "EXT.MGR.410.101.DSK#groupbox"),
            "Remove Media library?"
        );
        common::click_label(&window, "EXT.MGR.410.101.DSK@cancel").await;
        assert_eq!(count("EXT.MGR.410.101.DSK"), 0);
        assert_eq!(count(pack_row), 1);
        common::click_label(&window, "EXT.MGR.120.201.DSK@remove").await;
        common::click_label(&window, "EXT.MGR.410.101.DSK@confirm").await;
        assert!(wait_until(|| count(pack_row) == 0 && count(&hello_row) == 1).await);

        common::click_label(&window, &hello_row).await;
        common::click_label(&window, "EXT.MGR.120.201.DSK@remove").await;
        common::click_label(&window, "EXT.MGR.410.101.DSK@confirm").await;
        assert!(wait_until(|| !runtime.prefs().is_installed(HELLO)).await);
        assert!(wait_until(|| count("EXT.MGR.910.101.DSK#groupbox") == 1).await);

        // Going somewhere else closes the hub.
        shell.set_settings_modal_open(true);
        assert!(wait_until(|| !hub.get_open()).await);

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
