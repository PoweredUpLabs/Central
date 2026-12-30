//! Dewey: `SHL.DOK.410.201.DSK` — the new space dialog in Anytype's layout
//! (Team Library "new-space-dialog", 400px): the space's letter tile beside the
//! name field, "Private to this vault", Cancel / Create space; and the UCAN root
//! the new space gets.

use std::cell::RefCell;
use std::rc::Rc;

use central_shell::{bind_snapshot_to_slint, CentralShell};
use db_core::{derive_ucan_root_cid, VaultManager, Visibility};
use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;
use ui_bridge::{UiIntent, UiViewportSnapshot};

fn is_blake3_hex(value: &str) -> bool {
    value.len() == 64 && value.chars().all(|ch| ch.is_ascii_hexdigit())
}

pub fn shl_dok_410_201_new_space_modal_initializes_ucan_root() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    let dir = tempfile::tempdir().expect("temp vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let owner = vault.public_key_hex().to_string();
    let snapshot = Rc::new(RefCell::new(UiViewportSnapshot::from_vault(
        &vault,
        "space-personal-vault",
    )));
    let vault = Rc::new(RefCell::new(vault));

    slint::spawn_local(async move {
        let window = CentralShell::new().expect("shell window");
        bind_snapshot_to_slint(&window, &snapshot.borrow());
        let weak = window.as_weak();
        let bridge = window.global::<central_shell::CentralUiBridge>();
        bridge.on_space_initial(|name| central_shell::space_initial(name.as_str()).into());
        bridge.on_create_space({
            let vault = vault.clone();
            let snapshot = snapshot.clone();
            move |name, is_private| {
                let Some(window) = weak.upgrade() else {
                    return;
                };
                {
                    let mut vault = vault.borrow_mut();
                    let mut snapshot = snapshot.borrow_mut();
                    snapshot.apply_intent_with_vault(
                        &mut vault,
                        &UiIntent::CreateSpace {
                            name: name.to_string(),
                            is_private,
                        },
                    );
                }
                bind_snapshot_to_slint(&window, &snapshot.borrow());
            }
        });
        window.show().unwrap();

        // New space opens from the left rail's space switcher.
        let pick = |key: &str| {
            dewey_select(&window, key)
                .into_iter()
                .next()
                .unwrap_or_else(|| panic!("{key}"))
        };
        assert!(!bridge.get_new_space_modal_open());
        // The dock's "+" tile (no value) opens it too.
        pick("SHL.DOK.410.201.DSK@#button")
            .single_click(PointerEventButton::Left)
            .await;
        assert!(bridge.get_new_space_modal_open(), "dock + opens the dialog");
        bridge.set_new_space_modal_open(false);
        pick("SHL.RAL.020.001.DSK@switch")
            .single_click(PointerEventButton::Left)
            .await;
        pick("SHL.DOK.410.201.DSK@switcher:new")
            .single_click(PointerEventButton::Left)
            .await;
        assert!(bridge.get_new_space_modal_open());

        let one = |key: &str| {
            let found = dewey_select(&window, key);
            assert_eq!(found.len(), 1, "{key}: expected 1, found {}", found.len());
            found.into_iter().next().unwrap()
        };
        // A 400px card: close, the letter tile beside the name field, the
        // private switch (on), then Cancel and Create space.
        let card = one("SHL.DOK.410.201.DSK@dialog");
        assert!((card.size().width - 400.0).abs() < 0.5, "{:?}", card.size());
        let close = one("SHL.DOK.410.201.DSK@close");
        let tile = one("SHL.DOK.410.201.DSK@tile:");
        let name = one("SHL.DOK.410.201.DSK@name");
        assert!((tile.size().width - 48.0).abs() < 0.5, "{:?}", tile.size());
        assert!(name.absolute_position().x > tile.absolute_position().x + 47.0);
        assert!(tile.absolute_position().y > close.absolute_position().y);
        let private = one("SHL.DOK.410.201.DSK@private");
        assert_eq!(private.accessible_checked(), Some(true));
        assert!(private.absolute_position().y > tile.absolute_position().y + 47.0);
        let cancel = one("SHL.DOK.410.201.DSK@cancel");
        let create = one("SHL.DOK.410.201.DSK@create");
        assert!(cancel.absolute_position().y > private.absolute_position().y);
        assert!(create.absolute_position().x > cancel.absolute_position().x);

        // The switch flips; Create space waits for a name; Cancel closes.
        private.single_click(PointerEventButton::Left).await;
        assert!(!bridge.get_new_space_private());
        private.single_click(PointerEventButton::Left).await;
        assert!(bridge.get_new_space_private());
        create.single_click(PointerEventButton::Left).await;
        assert!(bridge.get_new_space_modal_open());
        cancel.single_click(PointerEventButton::Left).await;
        assert!(!bridge.get_new_space_modal_open());
        pick("SHL.RAL.020.001.DSK@switch")
            .single_click(PointerEventButton::Left)
            .await;
        pick("SHL.DOK.410.201.DSK@switcher:new")
            .single_click(PointerEventButton::Left)
            .await;
        assert!(bridge.get_new_space_modal_open());

        // The tile shows the name's first letter.
        // (The dialog was closed and opened again: look the field up anew.)
        one("SHL.DOK.410.201.DSK@name").set_accessible_value("field notes");
        one("SHL.DOK.410.201.DSK@tile:F");
        bridge.set_new_space_name("Field Notes".into());
        let confirm: Vec<_> =
            ElementHandle::find_by_element_id(&window, "CentralShell::create-space-confirm")
                .collect();
        assert_eq!(confirm.len(), 1);
        confirm[0].single_click(PointerEventButton::Left).await;
        assert!(!bridge.get_new_space_modal_open());

        let created = vault
            .borrow()
            .list_spaces()
            .unwrap()
            .into_iter()
            .find(|space| space.name == "Field Notes")
            .expect("created space");
        assert_eq!(created.visibility, Visibility::Private);
        assert!(is_blake3_hex(&created.ucan_root_cid));
        assert_eq!(
            created.ucan_root_cid,
            derive_ucan_root_cid(&owner, &created.space_id)
        );
        let personal = vault
            .borrow()
            .list_spaces()
            .unwrap()
            .into_iter()
            .find(|space| space.space_id == "space-personal-vault")
            .expect("personal vault");
        assert_ne!(personal.ucan_root_cid, created.ucan_root_cid);
        assert_eq!(
            personal.ucan_root_cid,
            derive_ucan_root_cid(&owner, "space-personal-vault")
        );
        assert_eq!(bridge.get_active_space_id().as_str(), created.space_id);
        assert_eq!(snapshot.borrow().sidebar.active_space_id, created.space_id);

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}

include!("../support/dewey_select.rs");
