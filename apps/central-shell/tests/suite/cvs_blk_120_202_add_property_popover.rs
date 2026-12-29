#![allow(dead_code, unused_imports)]
include!("support/cvs_blk_harness.rs");

/// Dewey: `CVS.BLK.120.202.DSK`
pub fn cvs_blk_120_202_add_property_popover() {
    let _guard = lock_slint();
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();
    slint::spawn_local(async move {
        let window = open_editor(vec![text_prop("alpha", true)], vec![block("b0", 0, "")]);
        let bridge = window.global::<central_shell::CentralUiBridge>();
        let added = Rc::new(RefCell::new(String::new()));
        let added_cb = added.clone();
        bridge.on_add_property_to_object(
            move |_id, name, prop_type, value, is_public, save_schema| {
                *added_cb.borrow_mut() =
                    format!("{name}|{prop_type}|{value}|{is_public}|{save_schema}");
            },
        );
        // The plus under Local opens a name field and a format list; Add creates
        // the property on this object only (#202).
        let local = by_label(&window, "SHL.RAL.270.002.DSK@collapsed");
        if local.len() == 1 {
            local[0].single_click(PointerEventButton::Left).await;
        }
        let found = by_label(&window, "SHL.RAL.270.002.DSK@add");
        if found.len() != 1 {
            *slot.borrow_mut() = format!("expected 1 add-property row, found {}", found.len());
        } else {
            found[0].single_click(PointerEventButton::Left).await;
            if !bridge.get_add_property_popover_open() {
                *slot.borrow_mut() = "add property row stayed closed".to_string();
            } else {
                bridge.set_new_prop_name(SharedString::from("Site"));
                let chip = by_label(&window, "CVS.BLK.120.202.DSK@type:text");
                if chip.len() != 1 {
                    *slot.borrow_mut() = format!("expected format chip, found {}", chip.len());
                } else {
                    chip[0].single_click(PointerEventButton::Left).await;
                    let number = by_label(&window, "CVS.BLK.120.202.DSK@type=number");
                    if number.len() != 1 {
                        *slot.borrow_mut() =
                            format!("expected Number in the format list, found {}", number.len());
                    } else {
                        number[0].single_click(PointerEventButton::Left).await;
                        let add = by_label(&window, "CVS.BLK.120.202.DSK@add");
                        if add.len() != 1 {
                            *slot.borrow_mut() = format!("expected Add, found {}", add.len());
                        } else {
                            add[0].single_click(PointerEventButton::Left).await;
                            if added.borrow().as_str() != "Site|number||true|false" {
                                *slot.borrow_mut() =
                                    format!("add property callback {:?}", added.borrow());
                            } else if bridge.get_add_property_popover_open() {
                                *slot.borrow_mut() = "add row stayed open after Add".to_string();
                            }
                        }
                    }
                }
            }
        }
        let _ = slint::quit_event_loop();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
    finish(failure);
}
