//! Dewey: `SHL.CHN.410.201.DSK` — new space modal and UCAN root initialization.

use std::cell::RefCell;
use std::rc::Rc;

use central_shell::{bind_snapshot_to_slint, CentralWin11Shell};
use db_core::{derive_ucan_root_cid, VaultManager, Visibility};
use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;
use ui_bridge::{UiIntent, UiViewportSnapshot};

fn is_blake3_hex(value: &str) -> bool {
    value.len() == 64 && value.chars().all(|ch| ch.is_ascii_hexdigit())
}

pub fn shl_chn_410_201_new_space_modal_initializes_ucan_root() {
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
        let window = CentralWin11Shell::new().expect("shell window");
        bind_snapshot_to_slint(&window, &snapshot.borrow());
        let weak = window.as_weak();
        let bridge = window.global::<central_shell::CentralUiBridge>();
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

        let opener: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.CHN.410.201.DSK").collect();
        assert_eq!(opener.len(), 1);
        assert_eq!(
            opener[0].accessible_label().as_deref(),
            Some("SHL.CHN.410.201.DSK")
        );
        assert!(!bridge.get_new_space_modal_open());
        opener[0].single_click(PointerEventButton::Left).await;
        assert!(bridge.get_new_space_modal_open());

        bridge.set_new_space_name("Field Notes".into());
        let confirm: Vec<_> =
            ElementHandle::find_by_element_id(&window, "CentralWin11Shell::create-space-confirm")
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
