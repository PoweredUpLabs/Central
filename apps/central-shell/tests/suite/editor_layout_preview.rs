//! Editor layout parts from the Figma "Powered Up Labs – Editor App UI" map:
//! RightSideRailProperties (the rail's properties panel), PropertyRow, ObjectRow and BlockView,
//! driven through the `EditorLayoutPreview` host and its sample data.
//! Controls are found by their Dewey v4 accessible-label (docs/testing/test-tags.md).

use std::cell::RefCell;
use std::rc::Rc;

use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;

fn with_prefix(
    window: &central_shell::EditorLayoutPreview,
    label: &str,
    prefix: &str,
) -> Result<ElementHandle, String> {
    ElementHandle::find_by_accessible_label(window, label)
        .find(|e| e.accessible_value().is_some_and(|v| v.starts_with(prefix)))
        .ok_or_else(|| format!("no `{label}` with value starting {prefix:?}"))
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

pub fn editor_layout_preview_inspector_and_blocks() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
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
            let inspector = with_value(&window, "SHL.RAL.270.001.DSK", "rows:type")?;
            with_value(&window, "CVS.BLK.120.101.DSK", "properties:4")?;
            if (inspector.size().width - 320.0).abs() > 0.5 {
                return Err(format!("inspector width {}", inspector.size().width));
            }

            // A select opens its options under the row (Anytype), then a pick sets it.
            with_prefix(&window, "CVS.BLK.120.201.DSK", "status=")?
                .single_click(PointerEventButton::Left)
                .await;
            with_value(&window, "CVS.BLK.420.101.DSK", "status:option=Done")?
                .single_click(PointerEventButton::Left)
                .await;
            // Checkbox toggles false -> true.
            with_prefix(&window, "CVS.BLK.120.201.DSK", "reviewed=")?
                .single_click(PointerEventButton::Left)
                .await;
            // An object-property chip opens its target (CVS.SCM.230.201.DSK).
            with_value(&window, "CVS.SCM.230.201.DSK", "Slint UI kit")?
                .single_click(PointerEventButton::Left)
                .await;

            // The rail has no Backlinks or Local sections for now (#377).
            for gone in ["CVS.BLK.150.101.DSK", "CVS.BLK.120.202.DSK"] {
                if ElementHandle::find_by_accessible_label(&window, gone)
                    .next()
                    .is_some()
                {
                    return Err(format!("{gone} is still in the rail"));
                }
            }

            // Add a property from the plus under Local: open, name it, add.
            with_value(&window, "SHL.RAL.270.002.DSK", "collapsed")?
                .single_click(PointerEventButton::Left)
                .await;
            with_value(&window, "SHL.RAL.270.002.DSK", "add")?
                .single_click(PointerEventButton::Left)
                .await;
            ElementHandle::find_by_accessible_label(&window, "CVS.BLK.120.202.DSK")
                .find(|e| {
                    e.accessible_role() == Some(i_slint_backend_testing::AccessibleRole::TextInput)
                })
                .ok_or("no new-property name input")?
                .set_accessible_value("Budget");
            with_value(&window, "CVS.BLK.120.202.DSK", "add")?
                .single_click(PointerEventButton::Left)
                .await;

            // Todo block checkbox.
            let checks: Vec<_> =
                ElementHandle::find_by_accessible_label(&window, "CVS.BLK.210.201.DSK").collect();
            if checks.len() != 2 {
                return Err(format!("expected 2 todo blocks, found {}", checks.len()));
            }
            checks[1].single_click(PointerEventButton::Left).await;

            // Every block kind in the sample renders with a non-zero height.
            let blocks: Vec<_> =
                ElementHandle::find_by_accessible_label(&window, "CVS.BLK.210.303.DSK")
                    .chain(ElementHandle::find_by_accessible_label(
                        &window,
                        "CVS.BLK.210.306.DSK",
                    ))
                    .collect();
            if blocks.len() != 8 {
                return Err(format!("expected 8 blocks, found {}", blocks.len()));
            }
            for block in blocks {
                if block.size().height < 1.0 {
                    return Err(format!(
                        "block {:?} has no height",
                        block.accessible_value()
                    ));
                }
            }

            // The panel has no History tab; Version history is its own panel.
            if ElementHandle::find_by_accessible_label(&window, "CVS.BLK.160.101.DSK")
                .next()
                .is_some()
            {
                return Err("History tab still on the properties panel".into());
            }

            let expected = vec![
                "update:obj-roadmap:status:select:Done:true",
                "update:obj-roadmap:reviewed:checkbox:true:true",
                "open:obj-kit",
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
