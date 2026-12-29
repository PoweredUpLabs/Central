//! Dewey: `SHL.RAL.320.205.DSK` (proposed, #198) — the type editor's Description
//! switch, and `CVS.BLK.120.103.DSK` (proposed, #198) — a note's Header
//! properties (Up, X, Library) beside the type in the featured row.

#![allow(dead_code, unused_imports)]
include!("support/cvs_blk_harness.rs");

use std::sync::Arc;

use central_shell::{bind_snapshot_to_slint, wire_schema_ui, CentralShell};
use db_core::{ObjectType, PropertyValue, VaultManager};
use ui_bridge::{UiIntent, UiViewportSnapshot};

const SPACE: &str = "space-personal-vault";

/// A Map note and an Alpha note filed under it, with a library code and a description.
fn fixture(vault: &VaultManager) -> String {
    let library = vault
        .property_object_by_key(SPACE, "library")
        .expect("lookup")
        .expect("library property");
    vault
        .create_option_object(&library.id, "100.1", "blue")
        .expect("option");
    let map = vault
        .create_object(SPACE, ObjectType::Note, "Map", None)
        .expect("map");
    let alpha = vault
        .create_object(SPACE, ObjectType::Note, "Alpha", None)
        .expect("alpha");
    vault
        .set_property_value(
            &alpha.id,
            "parent",
            PropertyValue::Objects(vec![map.id.clone()]),
            true,
        )
        .expect("parent");
    vault
        .set_property_value(
            &alpha.id,
            "library",
            PropertyValue::Select("100.1".into()),
            true,
        )
        .expect("library");
    vault
        .set_property_value(
            &alpha.id,
            "description",
            PropertyValue::Text("A first thought".into()),
            true,
        )
        .expect("description");
    alpha.id
}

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

/// Opens the editing type sidebar for the open object's type.
fn open_type_editor(window: &CentralShell) {
    let shell = window.global::<central_shell::CentralUiBridge>();
    let schema = window.global::<central_shell::SchemaUiBridge>();
    schema.set_space_settings_open(true);
    schema.invoke_edit_type(shell.get_active_object_type_id());
    slint::platform::update_timers_and_animations();
}

fn close_type_editor(window: &CentralShell) {
    let schema = window.global::<central_shell::SchemaUiBridge>();
    schema.set_type_editor_open(false);
    schema.set_space_settings_open(false);
    slint::platform::update_timers_and_animations();
}

/// Opens the Description menu in the type editor.
async fn open_description_menu(window: &CentralShell) -> Result<(), String> {
    let row = by_label(window, "SHL.RAL.320.205.DSK@menu:*");
    if row.len() != 1 {
        return Err(format!("expected 1 Description row, found {}", row.len()));
    }
    row[0].single_click(PointerEventButton::Left).await;
    slint::platform::update_timers_and_animations();
    Ok(())
}

/// Dewey: `SHL.RAL.320.205.DSK` — a note shows Up, X and Library after its
/// type; hiding Description on the Note type hides the line on an open note
/// and keeps its text, and Show brings it back.
pub fn shl_ral_320_205_description_switch_and_note_header() {
    let _guard = lock_slint();
    let dir = tempfile::tempdir().expect("temp vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let object_id = fixture(&vault);
    let vault = Arc::new(Mutex::new(vault));
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();

    slint::spawn_local(async move {
        let result: Result<(), String> = async {
            let window = CentralShell::new().map_err(|e| e.to_string())?;
            wire_schema_ui(&window, vault.clone());
            window.show().map_err(|e| e.to_string())?;
            window
                .window()
                .set_size(slint::LogicalSize::new(1500.0, 900.0));
            open(&window, &vault, &object_id);
            let shell = window.global::<central_shell::CentralUiBridge>();

            // Featured row: Up, X and Library follow the type.
            let chips = by_label(&window, "CVS.BLK.120.103.DSK");
            let values: Vec<String> = chips
                .iter()
                .map(|c| c.accessible_value().unwrap_or_default().to_string())
                .collect();
            if values.len() != 3 {
                return Err(format!("expected 3 header chips, found {values:?}"));
            }
            for prefix in ["parent=", "across=", "library="] {
                if !values.iter().any(|v| v.starts_with(prefix)) {
                    return Err(format!("no {prefix} chip in {values:?}"));
                }
            }
            if !values.iter().any(|v| v == "library=100.1") {
                return Err(format!("library chip should show 100.1: {values:?}"));
            }
            if values.iter().any(|v| v == "parent=") {
                return Err(format!("Up chip should show its note: {values:?}"));
            }

            // A chip without a link opens the Properties sidebar.
            shell.set_object_properties_open(false);
            let library = by_label(&window, "CVS.BLK.120.103.DSK@library=100.1");
            library[0].single_click(PointerEventButton::Left).await;
            if !shell.get_object_properties_open() {
                return Err("the library chip did not open the Properties sidebar".into());
            }

            if by_label(&window, "CVS.BLK.110.205.DSK").len() != 1 {
                return Err("a note should show its description".into());
            }

            // Edit the note's type (from space settings, where the editing type
            // sidebar opens today) → Description: Hide.
            open_type_editor(&window);
            open_description_menu(&window).await?;
            if by_label(&window, "SHL.RAL.320.205.DSK@show|selected").len() != 1 {
                return Err("Description should start on Show".into());
            }
            let hide = by_label(&window, "SHL.RAL.320.205.DSK@hide");
            if hide.len() != 1 {
                return Err(format!("expected 1 Hide choice, found {}", hide.len()));
            }
            hide[0].single_click(PointerEventButton::Left).await;
            slint::platform::update_timers_and_animations();
            if by_label(&window, "SHL.RAL.320.205.DSK@menu:hide").len() != 1 {
                return Err("Hide did not stay selected".into());
            }
            if !by_label(&window, "CVS.BLK.110.205.DSK").is_empty() {
                return Err("the open note still shows its description".into());
            }
            {
                let vault = vault.lock().expect("vault");
                if vault.type_description_visible_for_key(SPACE, "note") {
                    return Err("the Note type did not save Hide".into());
                }
                let doc = vault
                    .get_object(&object_id)
                    .map_err(|e| e.to_string())?
                    .ok_or("note gone")?;
                if doc.public_properties.get("description")
                    != Some(&PropertyValue::Text("A first thought".into()))
                {
                    return Err("hiding Description lost the note's text".into());
                }
            }

            // Reopening keeps it hidden; Show brings the text back.
            close_type_editor(&window);
            open(&window, &vault, &object_id);
            if !by_label(&window, "CVS.BLK.110.205.DSK").is_empty() {
                return Err("description came back after reopening".into());
            }
            open_type_editor(&window);
            open_description_menu(&window).await?;
            let show = by_label(&window, "SHL.RAL.320.205.DSK@show");
            if show.len() != 1 {
                return Err(format!("expected 1 Show choice, found {}", show.len()));
            }
            show[0].single_click(PointerEventButton::Left).await;
            slint::platform::update_timers_and_animations();
            let shown = by_label(&window, "CVS.BLK.110.205.DSK");
            if shown.len() != 1 {
                return Err("Show did not bring the description back".into());
            }
            let value = shown[0].accessible_value().unwrap_or_default().to_string();
            if !value.contains("A first thought") {
                return Err(format!("description text after Show: {value}"));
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
