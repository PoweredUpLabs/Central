//! Editor layout parts from the Figma "Powered Up Labs – Editor App UI" map:
//! ObjectInspector (properties panel), PropertyRow, ObjectRow and BlockView,
//! driven through the `EditorLayoutPreview` host and its sample data.

use std::cell::RefCell;
use std::rc::Rc;

use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;

fn one(window: &central_shell::EditorLayoutPreview, label: &str) -> Result<ElementHandle, String> {
    let found: Vec<_> = ElementHandle::find_by_accessible_label(window, label).collect();
    match found.len() {
        1 => Ok(found.into_iter().next().unwrap()),
        n => Err(format!("expected 1 `{label}`, found {n}")),
    }
}

fn with_value(
    window: &central_shell::EditorLayoutPreview,
    label: &str,
    value: &str,
) -> Result<ElementHandle, String> {
    ElementHandle::find_by_accessible_label(window, label)
        .find(|e| e.accessible_value().as_deref() == Some(value))
        .ok_or_else(|| format!("no `{label}` with value {value:?}"))
}

#[test]
fn editor_layout_preview_inspector_and_blocks() {
    i_slint_backend_testing::init_integration_test_with_system_time();
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();

    slint::spawn_local(async move {
        let result: Result<(), String> = async {
            let window = central_shell::EditorLayoutPreview::new().map_err(|e| e.to_string())?;
            window
                .window()
                .set_size(slint::LogicalSize::new(1136.0, 856.0));
            window.show().map_err(|e| e.to_string())?;

            let calls: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
            let log = calls.clone();
            window.on_update_property(move |obj, key, kind, value, public| {
                log.borrow_mut()
                    .push(format!("update:{obj}:{key}:{kind}:{value}:{public}"));
            });
            let log = calls.clone();
            window.on_open_object(move |id| log.borrow_mut().push(format!("open:{id}")));
            let log = calls.clone();
            window.on_add_property(move |obj, name, kind, _value, _public, _schema| {
                log.borrow_mut().push(format!("add:{obj}:{name}:{kind}"));
            });
            let log = calls.clone();
            window.on_toggle_todo(move |id| log.borrow_mut().push(format!("todo:{id}")));

            // Panel: 320px wide (layout-inspector-width), four sample properties.
            let inspector = one(&window, "object-inspector")?;
            if inspector.accessible_value().as_deref() != Some("properties:4") {
                return Err(format!("inspector value {:?}", inspector.accessible_value()));
            }
            if (inspector.size().width - 320.0).abs() > 0.5 {
                return Err(format!("inspector width {}", inspector.size().width));
            }

            // Select cycles In Progress -> Done.
            one(&window, "property-value:status")?
                .single_click(PointerEventButton::Left)
                .await;
            // Checkbox toggles false -> true.
            one(&window, "property-value:reviewed")?
                .single_click(PointerEventButton::Left)
                .await;
            // Relation opens its target.
            one(&window, "property-value:spec")?
                .single_click(PointerEventButton::Left)
                .await;

            // Backlinks render as ObjectRows and open their object.
            let rows: Vec<_> = ElementHandle::find_by_accessible_label(&window, "object-row").collect();
            if rows.len() != 2 {
                return Err(format!("expected 2 backlink rows, found {}", rows.len()));
            }
            with_value(&window, "object-row", "Stream schedule")?
                .single_click(PointerEventButton::Left)
                .await;

            // Add property: open, name it, add.
            one(&window, "inspector-add-property")?
                .single_click(PointerEventButton::Left)
                .await;
            one(&window, "inspector-new-property-name")?.set_accessible_value("Budget");
            one(&window, "inspector-new-property-add")?
                .single_click(PointerEventButton::Left)
                .await;

            // Todo block checkbox.
            let checks: Vec<_> =
                ElementHandle::find_by_accessible_label(&window, "block-todo-check").collect();
            if checks.len() != 2 {
                return Err(format!("expected 2 todo blocks, found {}", checks.len()));
            }
            checks[1].single_click(PointerEventButton::Left).await;

            // Every block kind in the sample renders with a non-zero height.
            for block in ElementHandle::find_by_accessible_label(&window, "block") {
                if block.size().height < 1.0 {
                    return Err(format!("block {:?} has no height", block.accessible_value()));
                }
            }

            // Tabs switch.
            with_value(&window, "inspector-tab", "History")?
                .single_click(PointerEventButton::Left)
                .await;
            if window.get_inspector_tab() != 2 {
                return Err(format!("tab {}", window.get_inspector_tab()));
            }

            let expected = vec![
                "update:obj-roadmap:status:select:Done:true",
                "update:obj-roadmap:reviewed:checkbox:true:true",
                "open:obj-kit",
                "open:obj-stream",
                "add:obj-roadmap:Budget:text",
                "todo:b3",
            ];
            let got = calls.borrow().clone();
            if got != expected {
                return Err(format!("callbacks {got:?}"));
            }
            Ok(())
        }
        .await;
        if let Err(message) = result {
            *slot.borrow_mut() = message;
        }
        let _ = slint::quit_event_loop();
    })
    .unwrap();
    slint::run_event_loop().unwrap();

    let message = failure.borrow().clone();
    assert!(message.is_empty(), "{message}");
}
