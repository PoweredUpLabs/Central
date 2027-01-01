//! Dewey: `ENG.NET.110.202.COR` — Central Network registry bridge.

use db_core::{PropertyValue, VaultManager};
use ui_bridge::{
    CentralNetworkBridge, CentralNetworkError, CentralNetworkStatus, MockCentralNetworkRegistry,
    CENTRAL_NETWORK_USERNAME_KEY,
};

fn open_vault() -> (tempfile::TempDir, VaultManager) {
    let dir = tempfile::tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    (dir, vault)
}

#[test]
fn eng_net_110_202_join_registers_username_and_persists() {
    let (_dir, vault) = open_vault();
    let bridge = CentralNetworkBridge::new(MockCentralNetworkRegistry::new());
    assert_eq!(
        CentralNetworkBridge::<MockCentralNetworkRegistry>::status(&vault).unwrap(),
        CentralNetworkStatus::NotJoined
    );
    let vault_id = CentralNetworkBridge::<MockCentralNetworkRegistry>::vault_id(&vault).unwrap();
    assert_eq!(vault.central_network_vault_id().unwrap(), vault_id);

    let joined = bridge
        .join(&vault, "Publisher_One", 1_767_200_000_000)
        .unwrap();
    assert_eq!(
        joined,
        CentralNetworkStatus::Joined {
            username: "publisher_one".to_string()
        }
    );
    assert_eq!(
        CentralNetworkBridge::<MockCentralNetworkRegistry>::status(&vault).unwrap(),
        CentralNetworkStatus::Joined {
            username: "publisher_one".to_string()
        }
    );
    let doc = vault.get_object("account-settings").unwrap().unwrap();
    assert_eq!(
        doc.public_properties
            .get(CENTRAL_NETWORK_USERNAME_KEY)
            .and_then(PropertyValue::as_text),
        Some("publisher_one")
    );
}

#[test]
fn eng_net_110_202_username_taken_returns_error() {
    let (_dir, vault) = open_vault();
    let bridge = CentralNetworkBridge::new(MockCentralNetworkRegistry::new());
    bridge.join(&vault, "taken-name", 0).unwrap();
    let (_dir2, other_vault) = open_vault();
    let err = bridge.join(&other_vault, "taken-name", 0).unwrap_err();
    assert!(matches!(err, CentralNetworkError::UsernameTaken));
}

#[test]
fn eng_net_110_202_invalid_username_rejected() {
    let (_dir, vault) = open_vault();
    let bridge = CentralNetworkBridge::new(MockCentralNetworkRegistry::new());
    let err = bridge.join(&vault, "a", 0).unwrap_err();
    assert!(matches!(err, CentralNetworkError::InvalidUsername(_)));
}
