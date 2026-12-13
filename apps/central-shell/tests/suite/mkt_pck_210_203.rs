//! Dewey: `MKT.PCK.210.203.DSK` — installing a plugin offers the type packs it needs first.

mod common;

use central_shell::MarketplaceState;
use common::plugins::{wait_until, HELLO};
use slint::ComponentHandle;

const SPACE: &str = "space-personal-vault";
const BILLBOT: &str = "test-billbot";
const LEDGER: &str = "test-ledger";

fn needs_freelance(id: &str, name: &str) -> Box<dyn central_plugin_sdk::Plugin> {
    common::plugins::stub(&format!(
        "[plugin]\nid = \"{id}\"\nname = \"{name}\"\nversion = \"0.1.0\"\nsdk = \"0.1\"\n\
         tier = \"central-verified\"\ncategory = \"tools\"\nsummary = \"Test tool.\"\n\
         [requires]\npacks = [\"pack-freelance-ops\"]\n"
    ))
}

fn packs(vault: &std::sync::Mutex<db_core::VaultManager>) -> Vec<String> {
    let v = vault.lock().expect("vault");
    installed_surfaces::installed_type_packs(&v, SPACE).expect("packs")
}

pub fn mkt_pck_210_203_plugin_install_offers_packs() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    let dir = tempfile::tempdir().expect("temp vault");
    let vault = db_core::VaultManager::init_or_load(dir.path()).expect("vault");
    let vault = std::sync::Arc::new(std::sync::Mutex::new(vault));

    slint::spawn_local(async move {
        let window = common::open_marketplace();
        central_shell::wire_marketplace_packs(&window, vault.clone());
        let (_cfg, runtime) = common::plugins::wire(
            &window,
            common::plugins::with_hello(vec![
                needs_freelance(BILLBOT, "Billbot"),
                needs_freelance(LEDGER, "Ledger"),
            ]),
        );
        runtime.connect_vault(vault.clone());
        common::click_label(&window, "MKT.TOL.210.201.DSK@tab").await;

        // Hello needs no packs: it installs with no offer.
        common::click_label(&window, "MKT.PLG.210.201.DSK@tab").await;
        common::click_label(&window, &format!("MKT.PLG.210.201.DSK@install:{HELLO}")).await;
        assert_eq!(
            common::label_count(&window, "MKT.PCK.210.203.DSK@offer:*"),
            0
        );
        assert!(wait_until(|| runtime.prefs().is_installed(HELLO)).await);
        let listed_tool = |id: &str| format!("MKT.TOL.210.201.DSK@uninstall:{id}");
        let listed_hello = format!("MKT.PLG.210.201.DSK@uninstall:{HELLO}");
        assert!(wait_until(|| common::label_count(&window, &listed_hello) == 1).await);

        // Billbot needs Freelance & 1099 Financial Ops: the offer lists it and its types.
        common::click_label(&window, "MKT.TOL.210.201.DSK@tab").await;
        common::click_label(&window, &format!("MKT.TOL.210.201.DSK@install:{BILLBOT}")).await;
        let offer = common::label(&window, &format!("MKT.PCK.210.203.DSK@offer:{BILLBOT}"));
        assert_eq!(offer.len(), 1);
        assert_eq!(
            offer[0]
                .accessible_description()
                .unwrap_or_default()
                .as_str(),
            "Freelance & 1099 Financial Ops: Time block, Invoice, Transaction, Receipt"
        );
        assert!(!runtime.prefs().is_installed(BILLBOT));

        // Cancel installs nothing.
        common::click_label(&window, &format!("MKT.PCK.210.203.DSK@cancel:{BILLBOT}")).await;
        assert_eq!(
            common::label_count(&window, "MKT.PCK.210.203.DSK@offer:*"),
            0
        );
        assert!(packs(&vault).is_empty());
        assert!(!runtime.prefs().is_installed(BILLBOT));

        // Confirm installs the pack, then the plugin.
        common::click_label(&window, "MKT.TOL.210.201.DSK@tab").await;
        common::click_label(&window, &format!("MKT.TOL.210.201.DSK@install:{BILLBOT}")).await;
        common::click_label(&window, &format!("MKT.PCK.210.203.DSK@confirm:{BILLBOT}")).await;
        assert!(wait_until(|| runtime.prefs().is_installed(BILLBOT)).await);
        assert!(wait_until(|| common::label_count(&window, &listed_tool(BILLBOT)) == 1).await);
        assert_eq!(packs(&vault), vec!["pack-freelance-ops".to_string()]);
        let state = window.global::<MarketplaceState>();
        assert!(
            wait_until(|| state
                .get_tool_status()
                .contains("added packs pack-freelance-ops"))
            .await,
            "{}",
            state.get_tool_status()
        );

        // Ledger shares the pack: it installs with no offer.
        common::click_label(&window, &format!("MKT.TOL.210.201.DSK@install:{LEDGER}")).await;
        assert_eq!(
            common::label_count(&window, "MKT.PCK.210.203.DSK@offer:*"),
            0
        );
        assert!(wait_until(|| runtime.prefs().is_installed(LEDGER)).await);
        assert!(wait_until(|| common::label_count(&window, &listed_tool(LEDGER)) == 1).await);

        // Uninstalling Billbot keeps the pack and its objects.
        let block_id = {
            let v = vault.lock().expect("vault");
            v.create_object(SPACE, db_core::ObjectType::TimeBlock, "Gig prep", None)
                .expect("time block")
                .id
        };
        common::click_label(&window, &format!("MKT.TOL.210.201.DSK@uninstall:{BILLBOT}")).await;
        assert!(wait_until(|| !runtime.prefs().is_installed(BILLBOT)).await);
        let install_billbot = format!("MKT.TOL.210.201.DSK@install:{BILLBOT}");
        assert!(wait_until(|| common::label_count(&window, &install_billbot) == 1).await);
        assert_eq!(packs(&vault), vec!["pack-freelance-ops".to_string()]);
        assert!(vault
            .lock()
            .expect("vault")
            .get_object(&block_id)
            .expect("object")
            .is_some());

        common::click_label(&window, "MKT.PCK.210.201.DSK@tab").await;
        let packs_tab = common::label_value(&window, "MKT.PCK.210.201.DSK#text");
        assert!(
            packs_tab.contains("injected:pack-freelance-ops|"),
            "{packs_tab}"
        );

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
