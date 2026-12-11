//! Dewey: `SHL.RSB.210.202.DSK` — Local section of the properties sidebar (#202):
//! collapsed when the sidebar opens, a property added here lands on this object
//! only, and "Add to type" moves it into the type's Properties panel.

#![allow(dead_code, unused_imports)]
include!("support/cvs_blk_harness.rs");

use std::sync::Arc;

use central_shell::{bind_snapshot_to_slint, CentralShell};
use db_core::{ObjectType, VaultManager};
use ui_bridge::{UiIntent, UiViewportSnapshot};

const SPACE: &str = "space-personal-vault";

fn open(window: &CentralShell, vault: &Arc<Mutex<VaultManager>>, object_id: &str) {
    let mut vault = vault.lock().expect("vault");
    let mut snapshot = UiViewportSnapshot::from_vault(&vault, SPACE);
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::OpenObject {
            object_id: object_id.to_string(),
        },
    );
    bind_snapshot_to_slint(window, &snapshot);
    window
        .global::<central_shell::CentralUiBridge>()
        .set_active_view_mode(SharedString::from("object_editor"));
}

fn apply(vault: &Arc<Mutex<VaultManager>>, intents: &Rc<RefCell<Vec<UiIntent>>>) {
    let mut vault = vault.lock().expect("vault");
    let mut snapshot = UiViewportSnapshot::from_vault(&vault, SPACE);
    for intent in intents.borrow_mut().drain(..) {
        snapshot.apply_intent_with_vault(&mut vault, &intent);
    }
}

fn local(window: &CentralShell) -> Result<String, String> {
    let found = by_label(window, "SHL.RSB.210.202.DSK#groupbox");
    if found.len() != 1 {
        return Err(format!("expected 1 Local section, found {}", found.len()));
    }
    Ok(found[0].accessible_value().unwrap_or_default().to_string())
}

fn note_panel(vault: &Arc<Mutex<VaultManager>>) -> Vec<String> {
    vault
        .lock()
        .expect("vault")
        .get_type_layout_config(SPACE, &ObjectType::Note)
        .expect("layout")
        .expect("note layout")
        .panel_properties
}

async fn click(window: &CentralShell, key: &str) -> Result<(), String> {
    let found = by_label(window, key);
    if found.len() != 1 {
        return Err(format!("expected 1 {key}, found {}", found.len()));
    }
    found[0].single_click(PointerEventButton::Left).await;
    Ok(())
}

pub fn shl_rsb_210_202_local_properties() {
    let _guard = lock_slint();
    let dir = tempfile::tempdir().expect("temp vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let a = vault
        .create_object(SPACE, ObjectType::Note, "Note A", None)
        .expect("a")
        .id;
    let b = vault
        .create_object(SPACE, ObjectType::Note, "Note B", None)
        .expect("b")
        .id;
    let vault = Arc::new(Mutex::new(vault));
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();

    slint::spawn_local(async move {
        let result: Result<(), String> = async {
            let window = CentralShell::new().map_err(|e| e.to_string())?;
            let bridge = window.global::<central_shell::CentralUiBridge>();
            let intents = Rc::new(RefCell::new(Vec::new()));
            let q = intents.clone();
            bridge.on_add_property_to_object(move |id, name, ty, value, public, save| {
                q.borrow_mut().push(UiIntent::AddPropertyToObject {
                    object_id: id.to_string(),
                    prop_name: name.to_string(),
                    prop_type: ty.to_string(),
                    initial_value: value.to_string(),
                    is_public: public,
                    save_to_type_schema: save,
                });
            });
            let q = intents.clone();
            bridge.on_move_property_to_type(move |id, key| {
                q.borrow_mut().push(UiIntent::MovePropertyToType {
                    object_id: id.to_string(),
                    prop_key: key.to_string(),
                });
            });
            window.show().map_err(|e| e.to_string())?;
            window
                .window()
                .set_size(slint::LogicalSize::new(1500.0, 900.0));
            open(&window, &vault, &a);
            let panel_before = note_panel(&vault);

            if by_label(&window, "SHL.RSB.210.202.DSK@collapsed").len() != 1 {
                return Err("Local should start collapsed".into());
            }
            click(&window, "SHL.RSB.210.202.DSK@hint").await?;
            if by_label(
                &window,
                "Properties added to this object only. They aren't part of its type.",
            )
            .is_empty()
            {
                return Err("Local hint missing".into());
            }

            // Add "Mood" on A only.
            click(&window, "SHL.RSB.210.202.DSK@add").await?;
            bridge.set_new_prop_name(SharedString::from("Mood"));
            click(&window, "CVS.BLK.120.202.DSK@add").await?;
            apply(&vault, &intents);
            open(&window, &vault, &a);
            if local(&window)? != "local:mood" {
                return Err(format!("A local after add {:?}", local(&window)?));
            }
            if note_panel(&vault) != panel_before {
                return Err("adding under Local changed the type".into());
            }
            open(&window, &vault, &b);
            if local(&window)? != "local:" {
                return Err(format!("B local {:?}", local(&window)?));
            }

            // Move it into the type from A.
            open(&window, &vault, &a);
            // Still expanded from the plus; reopen it if not.
            if !by_label(&window, "SHL.RSB.210.202.DSK@collapsed").is_empty() {
                click(&window, "SHL.RSB.210.202.DSK@collapsed").await?;
            }
            click(&window, "SHL.RSB.210.202.DSK@to-type:mood").await?;
            apply(&vault, &intents);
            if note_panel(&vault).last().map(String::as_str) != Some("mood") {
                return Err(format!("Note panel {:?}", note_panel(&vault)));
            }
            open(&window, &vault, &a);
            if local(&window)? != "local:" {
                return Err(format!("A local after move {:?}", local(&window)?));
            }
            open(&window, &vault, &b);
            let rows = by_label(&window, "SHL.RSB.210.101.DSK#groupbox")
                .first()
                .and_then(|p| p.accessible_value())
                .unwrap_or_default()
                .to_string();
            if !rows.split(',').any(|key| key == "mood") {
                return Err(format!("B rows missing mood: {rows}"));
            }
            Ok(())
        }
        .await;
        if let Err(err) = result {
            *slot.borrow_mut() = err;
        }
        let _ = slint::quit_event_loop();
    })
    .expect("spawn");
    slint::run_event_loop().expect("event loop");
    let message = failure.borrow().clone();
    if !message.is_empty() {
        panic!("{message}");
    }
}
