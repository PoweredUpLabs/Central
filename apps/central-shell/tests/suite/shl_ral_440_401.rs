//! Dewey: `SHL.RAL.440.401.DSK` — "Who can see this" popover.

#![allow(dead_code, unused_imports)]
include!("support/cvs_blk_harness.rs");

use std::sync::Arc;

use central_shell::{bind_snapshot_to_slint, CentralShell};
use db_core::{LocalApiKeyAccess, ObjectType, VaultManager};
use ui_bridge::{UiIntent, UiViewportSnapshot};

const SPACE: &str = "space-personal-vault";

fn seed(vault: &VaultManager) -> String {
    let note = vault
        .create_object(SPACE, ObjectType::Note, "Trip plans", None)
        .expect("note");
    vault
        .create_local_api_key_with_grant(
            &[SPACE.to_string()],
            LocalApiKeyAccess::ReadWrite,
            &db_core::LocalApiKeyGrant {
                label: Some("Claude".into()),
                ..db_core::LocalApiKeyGrant::default()
            },
        )
        .expect("key");
    note.id
}

/// Clicking Shared with opens a popover listing grantees with switches.
pub fn shl_ral_440_401_shared_with_popover() {
    let _guard = lock_slint();
    let dir = tempfile::tempdir().expect("tmpdir");
    let vault = Arc::new(std::sync::Mutex::new(
        VaultManager::init_or_load(dir.path()).expect("vault"),
    ));
    let object_id = seed(&vault.lock().expect("vault"));

    slint::spawn_local(async move {
        let window = CentralShell::new().expect("shell");
        window.show().unwrap();
        let mut snapshot = UiViewportSnapshot::from_vault(&vault.lock().expect("vault"), SPACE);
        snapshot.apply_intent_with_vault(
            &mut vault.lock().expect("vault"),
            &UiIntent::OpenObject {
                object_id: object_id.clone(),
            },
        );
        bind_snapshot_to_slint(&window, &snapshot);
        window
            .global::<central_shell::CentralUiBridge>()
            .set_object_properties_open(true);

        let row = ElementHandle::find_by_accessible_label(&window, "SHL.RAL.270.401.DSK")
            .next()
            .expect("shared with row");
        row.single_click(PointerEventButton::Left).await;

        let popover_rows: Vec<String> =
            ElementHandle::find_by_accessible_label(&window, "SHL.RAL.440.401.DSK")
                .filter_map(|el| el.accessible_value().map(|v| v.to_string()))
                .filter(|v| v.starts_with("row:"))
                .collect();
        assert!(
            popover_rows.iter().any(|v| v.contains("Claude")),
            "popover lists Claude: {popover_rows:?}"
        );

        // It opens beside the rail, over the page, not on top of the rows.
        let find = |start: &str| {
            ElementHandle::find_by_accessible_label(&window, "SHL.RAL.440.401.DSK").find(|el| {
                el.accessible_value()
                    .is_some_and(|value| value.starts_with(start))
            })
        };
        let last = find("open-privacy").expect("open in Privacy & sharing");
        assert!(
            last.absolute_position().x + last.size().width <= row.absolute_position().x,
            "the popover covers the rail"
        );

        // Its switch leaves it open, and Escape closes it.
        let toggled = std::rc::Rc::new(std::cell::RefCell::new(0));
        let count = toggled.clone();
        window
            .global::<central_shell::CentralUiBridge>()
            .on_toggle_shared_with_row(move |_| *count.borrow_mut() += 1);
        let switch = find("switch:").expect("Claude's switch");
        switch.single_click(PointerEventButton::Left).await;
        assert_eq!(*toggled.borrow(), 1);
        bind_snapshot_to_slint(&window, &snapshot);
        assert!(find("open-privacy").is_some(), "the switch closed it");
        let key: slint::SharedString = slint::platform::Key::Escape.into();
        window
            .window()
            .dispatch_event(slint::platform::WindowEvent::KeyPressed { text: key.clone() });
        window
            .window()
            .dispatch_event(slint::platform::WindowEvent::KeyReleased { text: key });
        assert!(find("open-privacy").is_none(), "Escape leaves it open");
        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}
