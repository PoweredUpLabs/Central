//! Dewey: `CVS.SCM.230.201.DSK` — object-property chips (icon + name, click opens).

#[path = "support/schema_ui.rs"]
mod schema_ui;

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use central_shell::{bind_snapshot_to_slint, CentralShell};
use db_core::{
    model::property_format_of, LibraryPropertyDraft, ObjectType, PropertyFormat, PropertyValue,
    VaultManager,
};
use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use schema_ui::{wait_ms, SPACE};
use slint::platform::PointerEventButton;
use slint::ComponentHandle;
use ui_bridge::{apply_schema_intent, SchemaIntent, UiIntent, UiViewportSnapshot};

fn draft(
    name: &str,
    format: PropertyFormat,
    allowed: &[&str],
    types: &[&str],
) -> LibraryPropertyDraft {
    LibraryPropertyDraft {
        name: name.to_string(),
        format,
        options: Vec::new(),
        date_includes_time: false,
        allowed_type_keys: allowed.iter().map(|key| (*key).to_string()).collect(),
        display_format: None,
        type_keys: types.iter().map(|key| (*key).to_string()).collect(),
    }
}

fn by_label(window: &CentralShell, label: &str) -> Vec<ElementHandle> {
    ElementHandle::find_by_accessible_label(window, label).collect()
}

fn by_value(window: &CentralShell, label: &str, value: &str) -> Result<ElementHandle, String> {
    let found: Vec<_> = by_label(window, label)
        .into_iter()
        .filter(|el| el.accessible_value().unwrap_or_default() == value)
        .collect();
    if found.len() != 1 {
        return Err(format!(
            "expected one {label} with {value}, found {}",
            found.len()
        ));
    }
    found
        .into_iter()
        .next()
        .ok_or_else(|| format!("missing {label} {value}"))
}

fn open(vault: &mut VaultManager, object_id: &str) -> UiViewportSnapshot {
    let mut snapshot = UiViewportSnapshot::from_vault(vault, SPACE);
    snapshot.apply_intent_with_vault(
        vault,
        &UiIntent::OpenObject {
            object_id: object_id.to_string(),
        },
    );
    snapshot
}

/// Dewey: `CVS.SCM.230.201.DSK`
pub fn cvs_scm_230_201_property_formats() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("temp vault");
    let mut vault = VaultManager::init_or_load(dir.path()).expect("vault");

    for (name, format) in [
        ("Website", PropertyFormat::Url),
        ("Contact email", PropertyFormat::Email),
        ("Contact phone", PropertyFormat::Phone),
        ("Confirmed", PropertyFormat::Checkbox),
        ("Attachments", PropertyFormat::FilesMedia),
        ("Due on", PropertyFormat::Date),
    ] {
        apply_schema_intent(
            &vault,
            &SchemaIntent::CreateProperty {
                space_id: SPACE.into(),
                name: name.into(),
                format,
                allowed_type_ids: Vec::new(),
            },
        )
        .expect(name);
    }

    vault
        .define_library_property(
            SPACE,
            draft("Across", PropertyFormat::Objects, &[], &["note"]),
        )
        .expect("across");

    let note = vault
        .create_object(SPACE, ObjectType::Note, "Journal", None)
        .expect("note");
    let alpha = vault
        .create_object(SPACE, ObjectType::Task, "Alpha", None)
        .expect("alpha");
    let beta = vault
        .create_object(SPACE, ObjectType::Task, "Beta", None)
        .expect("beta");
    let note_doc = vault.get_object(&note.id).expect("load").expect("note doc");
    match note_doc.public_properties.get("across") {
        Some(PropertyValue::Objects(ids)) => assert!(ids.is_empty(), "across={ids:?}"),
        other => panic!("Across placeholder should be Objects([]), got {other:?}"),
    }

    let props = vault.property_objects(SPACE).expect("props");
    assert!(props
        .iter()
        .any(|doc| property_format_of(doc) == PropertyFormat::Url));
    assert!(props
        .iter()
        .any(|doc| property_format_of(doc) == PropertyFormat::Email));
    assert!(props
        .iter()
        .any(|doc| property_format_of(doc) == PropertyFormat::Phone));
    assert!(props
        .iter()
        .any(|doc| property_format_of(doc) == PropertyFormat::Checkbox));
    assert!(props
        .iter()
        .any(|doc| property_format_of(doc) == PropertyFormat::FilesMedia));
    assert!(props
        .iter()
        .any(|doc| property_format_of(doc) == PropertyFormat::Date));
    assert!(props
        .iter()
        .any(|doc| property_format_of(doc) == PropertyFormat::Objects));

    let snapshot = open(&mut vault, &note.id);
    let across = snapshot
        .active_object_properties
        .iter()
        .find(|p| p.key == "across")
        .expect("across property");
    assert_eq!(across.prop_type, "object");
    assert!(across.linked_objects.is_empty());
    assert!(across
        .picker_candidates
        .iter()
        .any(|chip| chip.title == "Alpha"));
    assert!(across
        .picker_candidates
        .iter()
        .any(|chip| chip.title == "Beta"));

    let note_id = note.id.clone();
    let alpha_id = alpha.id.clone();
    let beta_id = beta.id.clone();
    let vault = Arc::new(Mutex::new(vault));
    let snapshot = Rc::new(RefCell::new(snapshot));
    let opened = Rc::new(RefCell::new(Vec::new()));
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();
    let vault_ui = vault.clone();
    let snapshot_ui = snapshot.clone();
    let opened_ui = opened.clone();
    let alpha_pick = alpha_id.clone();
    let beta_pick = beta_id.clone();

    slint::spawn_local(async move {
        let outcome: Result<(), String> = async {
            let window = CentralShell::new().map_err(|err| err.to_string())?;
            window
                .window()
                .set_size(slint::LogicalSize::new(1500.0, 1300.0));
            bind_snapshot_to_slint(&window, &snapshot_ui.borrow());
            window
                .global::<central_shell::CentralUiBridge>()
                .set_object_properties_open(true);
            window.show().map_err(|err| err.to_string())?;
            wait_ms(Duration::from_millis(80)).await;

            let weak = window.as_weak();
            let vault_cb = vault_ui.clone();
            let snapshot_cb = snapshot_ui.clone();
            window
                .global::<central_shell::CentralUiBridge>()
                .on_update_object_property(move |obj, key, kind, value, public| {
                    snapshot_cb.borrow_mut().apply_intent_with_vault(
                        &mut vault_cb.lock().expect("vault"),
                        &UiIntent::UpdateObjectProperty {
                            object_id: obj.to_string(),
                            prop_key: key.to_string(),
                            prop_type: kind.to_string(),
                            value: value.to_string(),
                            is_public: public,
                        },
                    );
                    if let Some(win) = weak.upgrade() {
                        bind_snapshot_to_slint(&win, &snapshot_cb.borrow());
                    }
                });
            let opened_cb = opened_ui.clone();
            window
                .global::<central_shell::CentralUiBridge>()
                .on_open_object(move |id| opened_cb.borrow_mut().push(id.to_string()));

            by_value(&window, "CVS.SCM.230.201.DSK", "add:across")?
                .single_click(PointerEventButton::Left)
                .await;
            wait_ms(Duration::from_millis(40)).await;
            // The picker list itself; its search field and rows share the code.
            let picker: Vec<_> = by_label(&window, "CVS.SCM.230.207.DSK")
                .into_iter()
                .filter(|el| el.accessible_role() == Some(AccessibleRole::List))
                .collect();
            if picker.len() != 1 {
                return Err(format!("picker count {}", picker.len()));
            }
            let picker_value = picker[0].accessible_value().unwrap_or_default();
            if !picker_value.contains("format:objects") || !picker_value.contains("types:any") {
                return Err(format!("picker was {picker_value}"));
            }

            by_label(&window, "CVS.SCM.230.207.DSK")
                .into_iter()
                .find(|el| {
                    el.accessible_value().unwrap_or_default() == format!("pick:{alpha_pick}")
                })
                .ok_or_else(|| format!("missing pick {alpha_pick}"))?
                .single_click(PointerEventButton::Left)
                .await;
            wait_ms(Duration::from_millis(40)).await;
            by_label(&window, "CVS.SCM.230.201.DSK")
                .into_iter()
                .find(|el| el.accessible_value().unwrap_or_default() == "add:across")
                .ok_or_else(|| "missing add after first pick".to_string())?
                .single_click(PointerEventButton::Left)
                .await;
            wait_ms(Duration::from_millis(40)).await;
            by_label(&window, "CVS.SCM.230.207.DSK")
                .into_iter()
                .find(|el| el.accessible_value().unwrap_or_default() == format!("pick:{beta_pick}"))
                .ok_or_else(|| format!("missing pick {beta_pick}"))?
                .single_click(PointerEventButton::Left)
                .await;
            wait_ms(Duration::from_millis(40)).await;

            by_value(&window, "CVS.SCM.230.201.DSK", "Alpha")?
                .single_click(PointerEventButton::Left)
                .await;
            by_value(&window, "CVS.SCM.230.201.DSK", "Beta")?
                .single_click(PointerEventButton::Left)
                .await;
            if opened_ui.borrow().as_slice() != [alpha_pick.as_str(), beta_pick.as_str()] {
                return Err(format!("opens were {:?}", opened_ui.borrow()));
            }
            Ok(())
        }
        .await;
        if let Err(err) = outcome {
            *slot.borrow_mut() = err;
        }
        slint::quit_event_loop().expect("quit");
    })
    .expect("spawn");
    slint::run_event_loop().expect("loop");
    let message = failure.borrow().clone();
    assert!(message.is_empty(), "{message}");

    let vault = vault.lock().expect("vault");
    let links = vault.links_of(&note_id).expect("links");
    assert!(links.contains(&alpha_id), "links={links:?}");
    assert!(links.contains(&beta_id), "links={links:?}");
    let back_alpha = vault.backlinks_of(&alpha_id).expect("back alpha");
    let back_beta = vault.backlinks_of(&beta_id).expect("back beta");
    assert!(back_alpha.contains(&note_id), "back={back_alpha:?}");
    assert!(back_beta.contains(&note_id), "back={back_beta:?}");
}
