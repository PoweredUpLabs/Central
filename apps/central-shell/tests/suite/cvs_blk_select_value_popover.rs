//! Dewey: `CVS.BLK.120.201.DSK` (select-value popover) and `CVS.SCM.230.209.DSK`
//! (Edit options), in Anytype's layout (Team Library "select-value-popover",
//! 260px): a select's value opens a popover under the row with "Find or create an
//! option", the property's own options as coloured pills, "Create option" for a
//! new name, and "Edit options", which opens the property's option list.

mod common;

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use central_shell::bind_snapshot_to_slint;
use common::{label, SPACE};
use db_core::{ObjectType, VaultManager};
use slint::platform::PointerEventButton;
use slint::ComponentHandle;
use ui_bridge::{UiIntent, UiViewportSnapshot};

fn open(vault: &mut VaultManager, object_id: &str) -> UiViewportSnapshot {
    common::apply(
        vault,
        &UiIntent::OpenObject {
            object_id: object_id.to_string(),
        },
    )
}

fn one(window: &central_shell::CentralShell, key: &str) -> i_slint_backend_testing::ElementHandle {
    let found = label(window, key);
    assert_eq!(found.len(), 1, "{key}: expected 1, found {}", found.len());
    found.into_iter().next().unwrap()
}

fn status(snapshot: &UiViewportSnapshot) -> ui_bridge::UiProperty {
    snapshot
        .active_object_properties
        .iter()
        .find(|p| p.key == "status")
        .expect("status property")
        .clone()
}

/// The bridge gives a select its property object, its options in saved order with
/// their colours, and an exact-match key; a new option gets the next colour, and
/// creating a name that exists (any case) reuses that option.
fn options_on_the_bridge(vault: &mut VaultManager, task_id: &str) {
    let snapshot = open(vault, task_id);
    let prop = status(&snapshot);
    assert_eq!(prop.prop_type, "select");
    assert_eq!(prop.value, "Backlog");
    assert_eq!(prop.property_id, format!("{SPACE}-prop-status"));
    let names: Vec<_> = prop.options.iter().map(|o| o.name.as_str()).collect();
    assert_eq!(names.len(), 5, "{names:?}");
    for name in ["Backlog", "Design", "To do", "In progress", "Done"] {
        assert!(names.contains(&name), "{names:?}");
    }
    let backlog = prop.options.iter().find(|o| o.name == "Backlog").unwrap();
    assert_eq!(prop.value_color, backlog.color);
    assert!(prop.option_names_key.contains("|in progress|"));
    assert!(prop.option_names_key.starts_with('|') && prop.option_names_key.ends_with('|'));

    let mut snapshot = open(vault, task_id);
    snapshot.apply_intent_with_vault(
        vault,
        &UiIntent::CreateSelectOption {
            object_id: task_id.to_string(),
            prop_key: "status".into(),
            name: "  done ".into(),
            is_public: true,
        },
    );
    let prop = status(&open(vault, task_id));
    assert_eq!(prop.value, "Done");
    assert_eq!(prop.options.len(), 5);

    snapshot.apply_intent_with_vault(
        vault,
        &UiIntent::CreateSelectOption {
            object_id: task_id.to_string(),
            prop_key: "status".into(),
            name: "Waiting".into(),
            is_public: true,
        },
    );
    let prop = status(&open(vault, task_id));
    assert_eq!(prop.value, "Waiting");
    assert_eq!(prop.options.len(), 6);
    assert_eq!(prop.value_color, "teal");
    assert!(prop.option_names_key.contains("|waiting|"));

    // Back to Backlog for the UI half.
    snapshot.apply_intent_with_vault(
        vault,
        &UiIntent::UpdateObjectProperty {
            object_id: task_id.to_string(),
            prop_key: "status".into(),
            prop_type: "select".into(),
            value: "Backlog".into(),
            is_public: true,
        },
    );
}

pub fn select_value_popover_anytype_layout() {
    let dir = tempfile::tempdir().expect("vault dir");
    let mut vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let task = vault
        .create_object(SPACE, ObjectType::Task, "Ship it", None)
        .expect("task");
    options_on_the_bridge(&mut vault, &task.id);
    let snapshot = open(&mut vault, &task.id);
    let task_id = task.id.clone();
    let vault = Arc::new(Mutex::new(vault));

    common::run_shell(move |window| async move {
        central_shell::wire_schema_ui(&window, vault.clone());
        bind_snapshot_to_slint(&window, &snapshot);
        let bridge = window.global::<central_shell::CentralUiBridge>();
        let calls: Rc<RefCell<Vec<String>>> = Rc::default();
        let log = calls.clone();
        bridge.on_update_object_property(move |obj, key, kind, value, public| {
            log.borrow_mut()
                .push(format!("set:{obj}:{key}:{kind}:{value}:{public}"));
        });
        let log = calls.clone();
        bridge.on_create_select_option(move |obj, key, name, public| {
            log.borrow_mut()
                .push(format!("create:{obj}:{key}:{name}:{public}"));
        });
        let log = calls.clone();
        bridge.on_open_object(move |obj| log.borrow_mut().push(format!("open:{obj}")));

        // Closed until the value is clicked; then it opens under the row, 260px wide.
        assert!(label(&window, "CVS.BLK.120.201.DSK@status:popover").is_empty());
        let cell = one(&window, "CVS.BLK.120.201.DSK@status=Backlog");
        // Long values (the creator's id) elide: every value stays inside the panel.
        let panel = one(&window, "SHL.RSB.210.101.DSK#groupbox");
        let panel_right = panel.absolute_position().x + panel.size().width;
        for value in label(&window, "CVS.BLK.120.201.DSK@created_by=*") {
            assert!(value.absolute_position().x + value.size().width <= panel_right + 0.5);
        }
        assert!(cell.absolute_position().x + cell.size().width <= panel_right + 0.5);
        cell.single_click(PointerEventButton::Left).await;
        let popover = one(&window, "CVS.BLK.120.201.DSK@status:popover");
        assert!(
            (popover.size().width - 260.0).abs() < 0.5,
            "{:?}",
            popover.size()
        );
        assert!(
            popover.absolute_position().y >= cell.absolute_position().y + cell.size().height - 1.0
        );

        // Search field first, then the seeded options plus Waiting as 27px rows, then Edit options.
        let search = one(&window, "CVS.BLK.120.201.DSK@status:search");
        let options = label(&window, "CVS.BLK.120.201.DSK@status:option=*");
        assert_eq!(options.len(), 6);
        for row in &options {
            assert!((row.size().height - 27.0).abs() < 0.5, "{:?}", row.size());
            assert!(row.absolute_position().y > search.absolute_position().y);
        }
        let edit = one(&window, "CVS.SCM.230.209.DSK@edit-options:status");
        assert!(edit.absolute_position().y > options.last().unwrap().absolute_position().y);
        assert!(label(&window, "CVS.BLK.120.201.DSK@status:create=*").is_empty());

        // Typing filters by any part of the name and offers to create a new one.
        search.set_accessible_value("prog");
        let options = label(&window, "CVS.BLK.120.201.DSK@status:option=*");
        assert_eq!(options.len(), 1);
        one(&window, "CVS.BLK.120.201.DSK@status:option=In progress");
        one(&window, "CVS.BLK.120.201.DSK@status:create=prog");

        // An exact name (any case) is not offered again.
        search.set_accessible_value("DONE");
        one(&window, "CVS.BLK.120.201.DSK@status:option=Done");
        assert!(label(&window, "CVS.BLK.120.201.DSK@status:create=*").is_empty());

        // Create option sends the new name and closes the popover.
        search.set_accessible_value("Blocked");
        assert!(label(&window, "CVS.BLK.120.201.DSK@status:option=*").is_empty());
        one(&window, "CVS.BLK.120.201.DSK@status:create=Blocked")
            .single_click(PointerEventButton::Left)
            .await;
        assert!(label(&window, "CVS.BLK.120.201.DSK@status:popover").is_empty());

        // Picking an option sets it and closes; the search starts empty again.
        one(&window, "CVS.BLK.120.201.DSK@status=Backlog")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(
            label(&window, "CVS.BLK.120.201.DSK@status:option=*").len(),
            6
        );
        one(&window, "CVS.BLK.120.201.DSK@status:option=Done")
            .single_click(PointerEventButton::Left)
            .await;
        assert!(label(&window, "CVS.BLK.120.201.DSK@status:popover").is_empty());
        assert_eq!(
            calls.borrow().as_slice(),
            [
                format!("create:{task_id}:status:Blocked:true"),
                format!("set:{task_id}:status:select:Done:true"),
            ]
        );

        // Edit options opens the property's option list; closing it reloads the object.
        one(&window, "CVS.BLK.120.201.DSK@status=Backlog")
            .single_click(PointerEventButton::Left)
            .await;
        one(&window, "CVS.SCM.230.209.DSK@edit-options:status")
            .single_click(PointerEventButton::Left)
            .await;
        assert!(label(&window, "CVS.BLK.120.201.DSK@status:popover").is_empty());
        let schema = window.global::<central_shell::SchemaUiBridge>();
        assert!(schema.get_option_editor_open());
        assert_eq!(
            schema.get_option_property_id().as_str(),
            format!("{SPACE}-prop-status")
        );
        assert!(schema.get_options_summary().contains("Waiting"));
        schema.invoke_close_option_editor();
        slint::platform::update_timers_and_animations();
        assert!(!schema.get_option_editor_open());
        assert_eq!(
            calls.borrow().last().cloned(),
            Some(format!("open:{task_id}"))
        );
    });
}
