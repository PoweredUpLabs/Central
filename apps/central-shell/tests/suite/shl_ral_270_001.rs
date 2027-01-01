//! Dewey: `SHL.RAL.270.001.DSK` — Properties sidebar (#201): rows in the type's
//! Header then Properties panel order, Hidden never shows, empty rows show the
//! prompt for their format, and Edit type opens the type's editor.

#![allow(dead_code, unused_imports)]
include!("support/cvs_blk_harness.rs");

use std::sync::Arc;

use central_shell::{bind_snapshot_to_slint, wire_schema_ui, CentralShell};
use db_core::{
    ObjectLayout, ObjectType, PropertyFormat, PropertySection, PropertyValue, VaultManager,
};
use ui_bridge::{UiIntent, UiViewportSnapshot};

const SPACE: &str = "space-personal-vault";

fn fixture(vault: &VaultManager) -> (String, String) {
    let ty = vault
        .create_type_object(SPACE, "fixture", "Fixture", "", ObjectLayout::Basic)
        .expect("fixture type");
    let sections = [
        (
            "tag",
            "Tag",
            PropertyFormat::MultiSelect,
            PropertySection::Header,
        ),
        (
            "status",
            "Status",
            PropertyFormat::Select,
            PropertySection::Header,
        ),
        (
            "assignee",
            "Assignee",
            PropertyFormat::Objects,
            PropertySection::Panel,
        ),
        ("url", "URL", PropertyFormat::Url, PropertySection::Panel),
        (
            "due_date",
            "Due date",
            PropertyFormat::Date,
            PropertySection::Panel,
        ),
        (
            "done",
            "Done",
            PropertyFormat::Checkbox,
            PropertySection::Hidden,
        ),
    ];
    for (key, name, format, section) in sections {
        let id = match vault.property_object_by_key(SPACE, key).expect("lookup") {
            Some(doc) => doc.id,
            None => {
                vault
                    .create_property_object(SPACE, key, name, format)
                    .expect("property")
                    .id
            }
        };
        vault
            .attach_property_to_type_section(&ty.id, &id, section, None)
            .expect("attach");
    }
    let obj = vault
        .create_object(
            SPACE,
            ObjectType::Custom("fixture".into()),
            "Fixture one",
            None,
        )
        .expect("object");
    vault
        .set_property_value(
            &obj.id,
            "tag",
            PropertyValue::MultiSelect(vec!["Home".into()]),
            true,
        )
        .expect("tag");
    vault
        .set_property_value(&obj.id, "done", PropertyValue::Boolean(true), true)
        .expect("done");
    (ty.id, obj.id)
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

pub fn shl_ral_270_001_properties_sidebar() {
    let _guard = lock_slint();
    let dir = tempfile::tempdir().expect("temp vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let (type_id, object_id) = fixture(&vault);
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

            let panel = by_label(&window, "SHL.RAL.270.001.DSK#groupbox");
            if panel.len() != 1 {
                return Err(format!(
                    "expected 1 properties sidebar, found {}",
                    panel.len()
                ));
            }
            let rows = panel[0].accessible_value().unwrap_or_default().to_string();
            if rows != "rows:type,tag,status,assignee,url,due_date,shared_with" {
                return Err(format!("rows {rows}"));
            }
            for prompt in ["Add URL", "Select date", "Select object"] {
                if by_label(&window, prompt).is_empty() {
                    return Err(format!("no empty prompt {prompt:?}"));
                }
            }
            if !by_label(&window, "CVS.BLK.120.201.DSK@done=true").is_empty() {
                return Err("a Hidden property shows".into());
            }
            // SHL.RAL.270.003 — the Hidden caret row shows them, and closes again.
            let caret = by_label(&window, "SHL.RAL.270.003.DSK@collapsed");
            if caret.len() != 1 {
                return Err(format!("expected 1 Hidden row, found {}", caret.len()));
            }
            caret[0].single_click(PointerEventButton::Left).await;
            if by_label(&window, "CVS.BLK.120.201.DSK@done=true").len() != 1 {
                return Err("Hidden open does not show the Hidden property".into());
            }
            let caret = by_label(&window, "SHL.RAL.270.003.DSK@expanded");
            if caret.len() != 1 {
                return Err("Hidden row did not report open".into());
            }
            caret[0].single_click(PointerEventButton::Left).await;
            if !by_label(&window, "CVS.BLK.120.201.DSK@done=true").is_empty() {
                return Err("Hidden closed still shows the property".into());
            }
            if !by_label(&window, "Empty").is_empty() {
                return Err("a row still says Empty".into());
            }

            // A value set on the object shows when it opens again.
            vault
                .lock()
                .expect("vault")
                .set_property_value(
                    &object_id,
                    "status",
                    PropertyValue::Select("Doing".into()),
                    true,
                )
                .map_err(|e| e.to_string())?;
            open(&window, &vault, &object_id);
            if by_label(&window, "CVS.BLK.120.201.DSK@status=Doing").len() != 1 {
                return Err("status value did not show after reopening".into());
            }

            // Edit type opens this object's type.
            let edit = by_label(&window, "SHL.RAL.270.001.DSK@edit-type");
            if edit.len() != 1 {
                return Err(format!("expected 1 Edit type button, found {}", edit.len()));
            }
            edit[0].single_click(PointerEventButton::Left).await;
            let selected = window
                .global::<central_shell::SchemaUiBridge>()
                .get_selected_type_id()
                .to_string();
            if selected != type_id {
                return Err(format!("edit type selected {selected:?}, want {type_id:?}"));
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
