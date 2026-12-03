//! Dewey: `SHL.CHN.230.201.DSK` — account favorites tree, synced across devices, separate from Space pins.

#[path = "support/sprint19.rs"]
mod sprint19;

use db_core::{FavoriteNode, ObjectType, VaultManager};
use sprint19::{accessible_value, boot_vault, drive_shell, SPACE};

pub fn shl_chn_230_201_account_favorites_tree_synced_apart_from_space_pins() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_vault(|device_b| {
        let dir_a = tempfile::tempdir().expect("device a");
        let device_a = VaultManager::init_or_load(dir_a.path()).expect("vault a");
        device_a
            .upsert_account_favorite(&FavoriteNode {
                id: "fav-reading".into(),
                title: "Reading".into(),
                parent_id: String::new(),
                order: 0,
                is_folder: true,
                target_object_id: String::new(),
            })
            .expect("folder");
        device_a
            .upsert_account_favorite(&FavoriteNode {
                id: "fav-essay".into(),
                title: "Essay".into(),
                parent_id: "fav-reading".into(),
                order: 0,
                is_folder: false,
                target_object_id: "page-essay".into(),
            })
            .expect("link");
        let pinned = device_a
            .create_object(SPACE, ObjectType::Note, "Pinned page", None)
            .expect("device a pin");
        device_a
            .set_object_property(&pinned.id, "favorite", "checkbox", "true", true)
            .expect("pin a");
        let local = device_b
            .create_object(SPACE, ObjectType::Note, "Local pin", None)
            .expect("device b pin");
        device_b
            .set_object_property(&local.id, "favorite", "checkbox", "true", true)
            .expect("pin b");
        let copied = device_a
            .sync_account_favorites_to(device_b)
            .expect("sync favorites");
        assert_eq!(copied, 2);
        let tree = device_b.list_account_favorites().expect("tree");
        assert_eq!(tree.len(), 2);
        assert!(tree
            .iter()
            .any(|node| node.is_folder && node.title == "Reading"));
        assert!(tree
            .iter()
            .any(|node| !node.is_folder && node.title == "Essay"));
    });
    drive_shell(boot, |window| async move {
        let value = accessible_value(&window, "SHL.CHN.230.201.DSK")?;
        let expected = "folder:Reading|link:Essay:Reading|space-pins:Local pin";
        if value != expected {
            return Err(format!("favorites tree was {value}"));
        }
        if value.contains("Pinned page") {
            return Err("device A space pin was synced into account favorites".into());
        }
        let pins = accessible_value(&window, "SHL.SPC.230.101.DSK#text")?;
        if pins != "1:Local pin" {
            return Err(format!("space pin list was {pins}"));
        }
        if pins.contains("Reading") || pins.contains("Essay") {
            return Err("account favorites appeared in the space pin list".into());
        }
        Ok(())
    });
}
