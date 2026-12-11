//! Dewey: `CVS.SCM.230.207.DSK` — object picker limited to allowed types.

#[path = "support/schema_ui.rs"]
mod schema_ui;

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use central_shell::{bind_snapshot_to_slint, CentralShell};
use db_core::{LibraryPropertyDraft, ObjectType, PropertyFormat, VaultManager};
use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use schema_ui::{wait_ms, SPACE};
use slint::platform::PointerEventButton;
use slint::ComponentHandle;
use ui_bridge::{UiIntent, UiViewportSnapshot};

/// Dewey: `CVS.SCM.230.207.DSK`
pub fn cvs_scm_230_207_link_picker_types_and_condition() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("temp vault");
    let mut vault = VaultManager::init_or_load(dir.path()).expect("vault");
    vault
        .define_library_property(
            SPACE,
            LibraryPropertyDraft {
                name: "Linked task".to_string(),
                format: PropertyFormat::Objects,
                options: Vec::new(),
                date_includes_time: false,
                allowed_type_keys: vec!["task".to_string()],
                display_format: None,
                type_keys: vec!["note".to_string()],
            },
        )
        .expect("linked task");
    let note = vault
        .create_object(SPACE, ObjectType::Note, "Journal", None)
        .expect("note");
    let task = vault
        .create_object(SPACE, ObjectType::Task, "Ship it", None)
        .expect("task");
    let project = vault
        .create_object(SPACE, ObjectType::Project, "Roadmap", None)
        .expect("project");
    let zebra = vault
        .create_object(SPACE, ObjectType::Task, "Zebra late title", None)
        .expect("zebra");
    for i in 0..81 {
        vault
            .create_object(SPACE, ObjectType::Task, &format!("Aaa {i:03}"), None)
            .expect("pad");
    }

    let prop = vault
        .library_property(SPACE, "linked_task")
        .expect("read")
        .expect("linked_task");
    assert_eq!(prop.allowed_type_keys, vec!["task".to_string()]);

    let mut snapshot = UiViewportSnapshot::from_vault(&vault, SPACE);
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::OpenObject {
            object_id: note.id.clone(),
        },
    );
    let linked = snapshot
        .active_object_properties
        .iter()
        .find(|p| p.key == "linked_task")
        .expect("linked_task property");
    assert_eq!(linked.allowed_types_csv, "task");
    assert!(linked
        .picker_candidates
        .iter()
        .any(|chip| chip.id == task.id));
    assert!(
        linked
            .picker_candidates
            .iter()
            .any(|chip| chip.id == zebra.id),
        "titles past the 80th by name must stay in the picker: {:?}",
        linked.picker_candidates
    );
    assert!(
        !linked
            .picker_candidates
            .iter()
            .any(|chip| chip.id == project.id),
        "project leaked into task-only picker: {:?}",
        linked.picker_candidates
    );

    let project_id = project.id.clone();
    let vault = Arc::new(Mutex::new(vault));
    let snapshot = Rc::new(RefCell::new(snapshot));
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();
    slint::spawn_local(async move {
        let outcome: Result<(), String> = async {
            let window = CentralShell::new().map_err(|err| err.to_string())?;
            window
                .window()
                .set_size(slint::LogicalSize::new(1500.0, 1300.0));
            bind_snapshot_to_slint(&window, &snapshot.borrow());
            window
                .global::<central_shell::CentralUiBridge>()
                .set_object_properties_open(true);
            window.show().map_err(|err| err.to_string())?;
            wait_ms(Duration::from_millis(80)).await;

            let add = ElementHandle::find_by_accessible_label(&window, "CVS.SCM.230.201.DSK")
                .find(|el| el.accessible_value().unwrap_or_default() == "add:linked_task")
                .ok_or("missing add")?;
            add.single_click(PointerEventButton::Left).await;
            wait_ms(Duration::from_millis(40)).await;

            // The picker list itself; its search field and rows share the code.
            let picker: Vec<_> =
                ElementHandle::find_by_accessible_label(&window, "CVS.SCM.230.207.DSK")
                    .filter(|el| el.accessible_role() == Some(AccessibleRole::List))
                    .collect();
            if picker.len() != 1 {
                return Err(format!("picker count {}", picker.len()));
            }
            let value = picker[0].accessible_value().unwrap_or_default();
            if !value.contains("format:objects") || !value.contains("types:task") {
                return Err(format!("link picker was {value}"));
            }
            if ElementHandle::find_by_accessible_label(&window, "CVS.SCM.230.207.DSK")
                .any(|el| el.accessible_value().unwrap_or_default() == format!("pick:{project_id}"))
            {
                return Err("project offered in task-only picker".into());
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
}
