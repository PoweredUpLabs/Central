//! Dewey: `SHL.DOK.220.101.DSK` — joined public community hubs, none seeded. The Dock
//! has no hubs list; the data is still read from the vault.

use central_shell::{bind_snapshot_to_slint, CentralShell};
use db_core::{JoinedCommunityHub, VaultManager};
use slint::{ComponentHandle, Model};
use ui_bridge::UiViewportSnapshot;

pub fn shl_chn_220_101_joined_community_hubs_list() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    let dir = tempfile::tempdir().expect("temp vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    assert!(
        vault.list_joined_community_hubs().unwrap().is_empty(),
        "third-party hubs are not seeded"
    );
    let snapshot = UiViewportSnapshot::from_vault(&vault, "space-personal-vault");

    slint::spawn_local(async move {
        let window = CentralShell::new().expect("shell window");
        bind_snapshot_to_slint(&window, &snapshot);
        window.show().unwrap();

        assert!(
            dewey_select(&window, "SHL.DOK.220.101.DSK").is_empty(),
            "no hubs list in the Dock"
        );
        assert_eq!(
            window
                .global::<central_shell::CentralUiBridge>()
                .get_community_hubs()
                .row_count(),
            0
        );

        vault
            .join_community_hub(JoinedCommunityHub {
                hub_id: "hub-north".into(),
                display_name: "North Relay".into(),
                relay_url: "https://north.example".into(),
            })
            .unwrap();
        vault
            .join_community_hub(JoinedCommunityHub {
                hub_id: "hub-south".into(),
                display_name: "South Relay".into(),
                relay_url: "https://south.example".into(),
            })
            .unwrap();
        let joined = UiViewportSnapshot::from_vault(&vault, "space-personal-vault");
        assert_eq!(
            joined.channels_rail.as_ref().unwrap().community_hubs.len(),
            2
        );
        bind_snapshot_to_slint(&window, &joined);

        let hubs = window
            .global::<central_shell::CentralUiBridge>()
            .get_community_hubs();
        let shown: Vec<String> = hubs
            .iter()
            .map(|hub| hub.display_name.to_string())
            .collect();
        assert_eq!(
            shown,
            vec!["North Relay".to_string(), "South Relay".to_string()]
        );
        assert_eq!(hubs.row_data(0).unwrap().hub_id.as_str(), "hub-north");

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}

include!("support/dewey_select.rs");
