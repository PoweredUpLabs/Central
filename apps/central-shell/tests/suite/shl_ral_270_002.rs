//! Dewey: `SHL.RAL.270.002.DSK` — object-only properties (#202). The "Local" caret
//! row is closed when the rail opens; the plus under it adds a property to this
//! object only, and the data path that moves it into the type still works.

#![allow(dead_code, unused_imports)]
include!("support/cvs_blk_harness.rs");

use std::sync::Arc;

use central_shell::{bind_snapshot_to_slint, wire_schema_ui, CentralShell};
use db_core::{ObjectType, PropertyFormat, VaultManager};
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

fn local(window: &CentralShell) -> String {
    window
        .global::<central_shell::CentralUiBridge>()
        .get_active_object_local_rows()
        .to_string()
}

fn mood_rows(window: &CentralShell) -> usize {
    ElementHandle::find_by_accessible_label(window, "CVS.BLK.120.201.DSK")
        .filter(|row| {
            row.accessible_value()
                .is_some_and(|value| value.starts_with("mood="))
        })
        .count()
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

/// Add-property “In this space” rows without opening the type editor first.
pub fn shl_ral_270_002_in_space_picker_without_type_editor() {
    let _guard = lock_slint();
    let dir = tempfile::tempdir().expect("temp vault");
    let mut vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let prop = vault
        .create_property_object(
            SPACE,
            "in_space_picker_marker",
            "In-space picker marker",
            PropertyFormat::Date,
        )
        .expect("space property");
    let prop_id = prop.id.clone();
    let note = vault
        .create_object(SPACE, ObjectType::Note, "Note A", None)
        .expect("note")
        .id;
    let vault = Arc::new(Mutex::new(vault));
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();

    slint::spawn_local(async move {
        let result: Result<(), String> = async {
            let window = CentralShell::new().map_err(|e| e.to_string())?;
            window.show().map_err(|e| e.to_string())?;
            wire_schema_ui(&window, vault.clone());
            open(&window, &vault, &note);
            click(&window, "SHL.RAL.270.002.DSK@collapsed").await?;
            click(&window, "SHL.RAL.270.002.DSK@add").await?;
            window
                .global::<central_shell::CentralUiBridge>()
                .set_new_prop_name("In-space".into());
            slint::platform::update_timers_and_animations();
            let needle = format!("CVS.BLK.120.202.DSK@space:{prop_id}");
            match by_label(&window, &needle).len() {
                1 => Ok(()),
                n => Err(format!("expected 1 in-space row {needle}, found {n}")),
            }?;

            // 4160:59067 — a catalog name typed in full.
            window
                .global::<central_shell::CentralUiBridge>()
                .set_new_prop_name("billing date".into());
            slint::platform::update_timers_and_animations();
            slint::platform::update_timers_and_animations();
            if by_label(&window, "CVS.BLK.120.202.DSK@type:date").len() != 1 {
                return Err("the catalog property's type should be picked".into());
            }
            click(&window, "CVS.BLK.120.202.DSK@add-from-catalog").await?;
            let added = vault
                .lock()
                .expect("vault")
                .property_object_by_key(SPACE, "billing_date")
                .map_err(|e| e.to_string())?;
            added
                .map(|_| ())
                .ok_or_else(|| "Add from catalog left it out of the space".into())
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

pub fn shl_ral_270_002_local_properties() {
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

            if by_label(&window, "SHL.RAL.270.002.DSK@collapsed").len() != 1 {
                return Err("Local should start closed".into());
            }
            if !by_label(&window, "SHL.RAL.270.002.DSK@add").is_empty() {
                return Err("the plus shows while Local is closed".into());
            }

            // Add "Mood" on A only.
            click(&window, "SHL.RAL.270.002.DSK@collapsed").await?;
            click(&window, "SHL.RAL.270.002.DSK@add").await?;
            bridge.set_new_prop_name(SharedString::from("Mood"));
            click(&window, "CVS.BLK.120.202.DSK@add").await?;
            apply(&vault, &intents);
            open(&window, &vault, &a);
            if local(&window) != "mood" {
                return Err(format!("A local after add {:?}", local(&window)));
            }
            if mood_rows(&window) != 1 {
                return Err(format!("mood rows on A: {}", mood_rows(&window)));
            }
            if note_panel(&vault) != panel_before {
                return Err("adding to the object changed the type".into());
            }
            click(&window, "SHL.RAL.270.002.DSK@expanded").await?;
            if mood_rows(&window) != 0 {
                return Err("a local property shows while Local is closed".into());
            }
            open(&window, &vault, &b);
            if !local(&window).is_empty() {
                return Err(format!("B local {:?}", local(&window)));
            }

            // Move it into the type from A (no button for now).
            open(&window, &vault, &a);
            bridge.invoke_move_property_to_type(a.as_str().into(), "mood".into());
            apply(&vault, &intents);
            if note_panel(&vault).last().map(String::as_str) != Some("mood") {
                return Err(format!("Note panel {:?}", note_panel(&vault)));
            }
            open(&window, &vault, &a);
            if !local(&window).is_empty() {
                return Err(format!("A local after move {:?}", local(&window)));
            }
            open(&window, &vault, &b);
            let rows = by_label(&window, "SHL.RAL.270.001.DSK#groupbox")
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

fn press(window: &CentralShell, key: impl Into<SharedString>) {
    let text: SharedString = key.into();
    for event in [
        slint::platform::WindowEvent::KeyPressed { text: text.clone() },
        slint::platform::WindowEvent::KeyReleased { text },
    ] {
        window.window().dispatch_event(event);
    }
    slint::platform::update_timers_and_animations();
}

/// Dewey: `SHL.RAL.040.001.DSK` — the Properties panel's own controls work from the
/// keyboard alone: open Hidden and Local, add a Number property, press Edit (#640).
pub fn shl_ral_270_002_keyboard_only() {
    use slint::platform::Key;
    let _guard = lock_slint();
    let dir = tempfile::tempdir().expect("temp vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let note = vault
        .create_object(SPACE, ObjectType::Note, "Note A", None)
        .expect("note")
        .id;
    let vault = Arc::new(Mutex::new(vault));
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();

    slint::spawn_local(async move {
        let result: Result<(), String> = async {
            let window = CentralShell::new().map_err(|e| e.to_string())?;
            let bridge = window.global::<central_shell::CentralUiBridge>();
            let added = Rc::new(RefCell::new(Vec::new()));
            let log = added.clone();
            bridge.on_add_property_to_object(move |_, name, ty, _, _, _| {
                log.borrow_mut().push(format!("{name}:{ty}"));
            });
            window.show().map_err(|e| e.to_string())?;
            window
                .window()
                .set_size(slint::LogicalSize::new(1500.0, 900.0));
            open(&window, &vault, &note);
            let one = |key: &str| match by_label(&window, key).len() {
                1 => Ok(()),
                n => Err(format!("expected 1 {key}, found {n}")),
            };

            // Start on Hidden, as Tab would reach it.
            click(&window, "SHL.RAL.270.003.DSK@collapsed").await?;
            press(&window, " ");
            one("SHL.RAL.270.003.DSK@collapsed")?;
            press(&window, Key::Tab);
            press(&window, Key::Return);
            one("SHL.RAL.270.002.DSK@expanded")?;
            press(&window, Key::Tab);
            press(&window, Key::Return);

            // Escape leaves the add card; Tab reaches its plus again.
            one("CVS.BLK.120.202.DSK@type:text")?;
            press(&window, Key::Escape);
            if !by_label(&window, "CVS.BLK.120.202.DSK@type:text").is_empty() {
                return Err("Escape left the add card open".into());
            }
            click(&window, "SHL.RAL.270.002.DSK@expanded").await?;
            press(&window, Key::Return);
            press(&window, Key::Tab);
            press(&window, Key::Return);

            for letter in ["M", "o", "o", "d"] {
                press(&window, letter);
            }
            press(&window, Key::Tab);
            press(&window, Key::Return);
            // Text, then Number.
            press(&window, Key::Tab);
            press(&window, Key::Tab);
            press(&window, Key::Return);
            one("CVS.BLK.120.202.DSK@type:number")?;
            // Cancel, then Add.
            press(&window, Key::Tab);
            press(&window, Key::Tab);
            press(&window, Key::Return);
            if *added.borrow() != ["Mood:number"] {
                return Err(format!("added {:?}", added.borrow()));
            }

            // Edit is a Tab stop too.
            let edited = Rc::new(RefCell::new(0));
            let count = edited.clone();
            window
                .global::<central_shell::SchemaUiBridge>()
                .on_edit_type_beside(move |_| *count.borrow_mut() += 1);
            click(&window, "SHL.RAL.270.003.DSK@collapsed").await?;
            for _ in 0..40 {
                press(&window, Key::Backtab);
                press(&window, Key::Return);
                if *edited.borrow() > 0 {
                    return Ok(());
                }
            }
            Err("Backtab and Enter never reached Edit".into())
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
