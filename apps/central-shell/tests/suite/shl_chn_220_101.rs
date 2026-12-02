//! Dewey: `SHL.CHN.220.101.DSK` — joined public community hubs, none seeded.

use central_shell::{bind_snapshot_to_slint, CentralWin11Shell};
use db_core::{JoinedCommunityHub, VaultManager};
use i_slint_backend_testing::ElementHandle;
use slint::ComponentHandle;
use ui_bridge::UiViewportSnapshot;

fn hub_names(window: &CentralWin11Shell) -> Vec<String> {
    ["North Relay", "South Relay"]
        .into_iter()
        .filter(|name| {
            ElementHandle::find_by_accessible_label(window, name)
                .next()
                .is_some()
        })
        .map(str::to_string)
        .collect()
}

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
        let window = CentralWin11Shell::new().expect("shell window");
        bind_snapshot_to_slint(&window, &snapshot);
        window.show().unwrap();

        let list: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.CHN.220.101.DSK").collect();
        assert_eq!(list.len(), 1);
        assert_eq!(
            list[0].accessible_label().as_deref(),
            Some("SHL.CHN.220.101.DSK")
        );
        assert_eq!(list[0].accessible_item_count(), Some(0));
        assert!(hub_names(&window).is_empty());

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

        assert_eq!(list[0].accessible_item_count(), Some(2));
        assert_eq!(
            hub_names(&window),
            vec!["North Relay".to_string(), "South Relay".to_string()]
        );
        let north: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "North Relay").collect();
        assert_eq!(
            north[0].accessible_description().as_deref(),
            Some("hub-north")
        );

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
