//! Dewey: `TOL.LDG.010.201.DSK` — Ledger-Finance manifest and Space activation.

use db_core::types::{SpaceConfig, Visibility};
use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;
use tool_ledger_finance::activate_ledger_in_space;

pub fn tol_ldg_010_201_ledger_finance_manifest_space_activation() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    slint::spawn_local(async move {
        let mut space = SpaceConfig {
            space_id: "space-personal-vault".into(),
            name: "Personal Vault".into(),
            visibility: Visibility::Private,
            owner_pubkey: "ed25519:local".into(),
            ucan_root_cid: "bafy-local".into(),
            relay_url: None,
            installed_packs: Vec::new(),
        };
        let activation = activate_ledger_in_space(&mut space);
        let window = central_shell::TolLedgerTools::new().expect("ledger window");
        window
            .window()
            .set_size(slint::LogicalSize::new(1040.0, 960.0));
        let state = window.global::<central_shell::TolLedgerState>();
        state.set_extension_id(activation.manifest.extension_id.as_str().into());
        state.set_space_name(activation.space_name.as_str().into());
        state.set_manifest_name(activation.manifest.name.as_str().into());
        window.show().unwrap();

        let control: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "TOL.LDG.010.201.DSK").collect();
        assert_eq!(control.len(), 1);
        assert_eq!(
            control[0].accessible_description().as_deref(),
            Some("Actual-Style Double-Entry Ledger")
        );
        assert_eq!(
            control[0].accessible_value().as_deref(),
            Some("tool-ledger-finance|Personal Vault|inactive")
        );
        control[0].single_click(PointerEventButton::Left).await;
        assert!(state.get_ledger_active());
        assert_eq!(
            control[0].accessible_value().as_deref(),
            Some(activation.accessible_value().as_str())
        );
        assert_eq!(
            activation.accessible_value(),
            "tool-ledger-finance|Personal Vault|active"
        );
        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}
