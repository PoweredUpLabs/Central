//! Dewey: `SHL.RAL.260.001.DSK` — Property options. In the right side rail a
//! property's name opens them.

#![allow(dead_code, unused_imports)]
include!("support/cvs_blk_harness.rs");

pub fn shl_ral_260_001_name_opens_property_options() {
    let _guard = lock_slint();
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();
    slint::spawn_local(async move {
        let result: Result<(), String> = async {
            let mut prop = text_prop("alpha", true);
            prop.property_id = "prop-alpha".into();
            let window = open_editor(vec![prop], vec![block("b0", 0, "First")]);
            let opened = Rc::new(RefCell::new(Vec::<String>::new()));
            let seen = opened.clone();
            window
                .global::<central_shell::SchemaUiBridge>()
                .on_property_options(move |id| seen.borrow_mut().push(id.to_string()));
            let name = by_label(&window, "SHL.RAL.260.001.DSK")
                .into_iter()
                .find(|e| {
                    e.accessible_value()
                        .is_some_and(|v| v.as_str() == "open:Notes")
                })
                .ok_or("no name button for Notes")?;
            name.single_click(PointerEventButton::Left).await;
            if *opened.borrow() != ["prop-alpha"] {
                return Err(format!("opened {:?}", opened.borrow()));
            }
            Ok(())
        }
        .await;
        if let Err(e) = result {
            *slot.borrow_mut() = e;
        }
        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
    let failure = failure.borrow();
    assert!(failure.is_empty(), "{failure}");
}
