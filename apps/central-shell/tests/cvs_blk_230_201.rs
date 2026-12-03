#![allow(dead_code, unused_imports)]
include!("support/sprint18_harness.rs");

use slint::platform::PointerEventButton;
use ui_bridge::{BlockKind, BlockNode};

/// Dewey: `CVS.BLK.230.201.DSK`
#[test]
fn cvs_blk_230_201() {
    let _guard = lock_slint();
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();
    slint::spawn_local(async move {
        let mut editor = BlockTreeStateMachine::new();
        editor
            .append_block(BlockNode::with_id(
                "grid",
                BlockKind::Table {
                    headers: vec!["Name".to_string(), "Role".to_string()],
                    rows: vec![vec!["Ada".to_string(), "Owner".to_string()]],
                },
            ))
            .unwrap();
        let editor = Rc::new(RefCell::new(persisted(&mut editor)));
        let window = show(&editor.borrow());
        let digest = match label_value(&window, "CVS.BLK.230.201.DSK#list") {
            Ok(value) => value,
            Err(err) => {
                *slot.borrow_mut() = err;
                let _ = slint::quit_event_loop();
                return;
            }
        };
        let header = label_value(&window, "CVS.BLK.230.201.DSK@header:*").unwrap_or_default();
        let body = label_value(&window, "CVS.BLK.230.201.DSK@body:*").unwrap_or_default();
        if header != "header:Name\tRole" || body != "body:Ada\tOwner" || !digest.contains("table|closed|Ada\tOwner|Name\tRole")
        {
            *slot.borrow_mut() = format!("table header {header} body {body} digest {digest}");
            let _ = slint::quit_event_loop();
            return;
        }

        window
            .global::<central_shell::CentralUiBridge>()
            .set_sprint18_cell_value("Builder".into());
        let editor_cb = editor.clone();
        let weak = window.as_weak();
        window
            .global::<central_shell::CentralUiBridge>()
            .on_sprint18_edit_cell(move |id, row, col, text| {
                let nodes = {
                    let mut editor = editor_cb.borrow_mut();
                    editor
                        .set_table_cell(id.as_str(), row as usize, col as usize, text.as_str())
                        .expect("edit cell");
                    editor.blocks().expect("blocks")
                };
                if let Some(win) = weak.upgrade() {
                    publish(&win, &Sprint18Surface::from_nodes(&nodes));
                }
            });

        let button = by_label(&window, "CVS.BLK.230.201.DSK@edit");
        if button.len() != 1 {
            *slot.borrow_mut() = format!("expected one cell edit, found {}", button.len());
        } else {
            button[0].single_click(PointerEventButton::Left).await;
            let body = label_value(&window, "CVS.BLK.230.201.DSK@body:*").unwrap_or_default();
            let header = label_value(&window, "CVS.BLK.230.201.DSK@header:*").unwrap_or_default();
            let digest = label_value(&window, "CVS.BLK.230.201.DSK#list").unwrap_or_default();
            if header != "header:Name\tRole" || body != "body:Ada\tBuilder" || !digest.contains("Ada\tBuilder") {
                *slot.borrow_mut() = format!("edited header {header} body {body} digest {digest}");
            }
        }
        let _ = slint::quit_event_loop();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
    finish(failure);
}
