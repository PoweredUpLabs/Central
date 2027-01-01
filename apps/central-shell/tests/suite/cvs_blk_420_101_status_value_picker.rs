#![allow(dead_code, unused_imports)]
include!("support/cvs_blk_harness.rs");

/// Dewey: `CVS.BLK.420.101.DSK` — status property opens the status value picker.
pub fn cvs_blk_420_101_status_value_picker_opens() {
    let _guard = lock_slint();
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();
    slint::spawn_local(async move {
        let status = central_shell::UiProperty {
            key: "status".into(),
            name: "Status".into(),
            prop_type: "select".into(),
            value: "Backlog".into(),
            is_public: true,
            options: ModelRc::from(Rc::new(VecModel::from(vec![
                central_shell::UiPropertyOption {
                    name: "Backlog".into(),
                    color: "gray".into(),
                },
                central_shell::UiPropertyOption {
                    name: "Done".into(),
                    color: "green".into(),
                },
            ]))),
            ..Default::default()
        };
        let window = open_editor(vec![status], vec![block("b0", 0, "Body")]);
        let cell = by_label(&window, "CVS.BLK.120.201.DSK@status=Backlog");
        if cell.len() != 1 {
            *slot.borrow_mut() = format!("expected 1 status value cell, found {}", cell.len());
        } else {
            cell[0]
                .single_click(PointerEventButton::Left)
                .await;
            let picker = by_label(&window, "CVS.BLK.420.101.DSK");
            if picker.len() != 1 {
                *slot.borrow_mut() = format!(
                    "expected status value picker, found {}",
                    picker.len()
                );
            } else if picker[0].accessible_value().as_deref() != Some("status:popover") {
                *slot.borrow_mut() = format!(
                    "picker value {:?}",
                    picker[0].accessible_value()
                );
            }
        }
        let _ = slint::quit_event_loop();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
    finish(failure);
}