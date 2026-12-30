#![allow(dead_code, unused_imports)]
include!("support/cvs_blk_harness.rs");

/// The object page in the Anytype layout: one centred column (title, description,
/// featured type row, blocks) with the properties panel beside it, and no
/// per-row buttons. Dewey: `SHL.RAL.270.001.DSK`, `CVS.BLK.410.001.DSK`; the panel toggle is
/// the top bar's `SHL.ENT.011.203.DSK` (the canvas button was removed on
/// Powerline's instruction).
pub fn cvs_blk_object_page_anytype_layout() {
    let _guard = lock_slint();
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();
    slint::spawn_local(async move {
        let result: Result<(), String> = async {
            let window = open_editor(
                vec![text_prop("alpha", true)],
                vec![block("b0", 0, "First"), block("b1", 1, "Second")],
            );
            let bridge = window.global::<central_shell::CentralUiBridge>();
            let one = |key: &str| -> Result<ElementHandle, String> {
                let found = by_label(&window, key);
                if found.len() != 1 {
                    return Err(format!("{key}: expected 1, found {}", found.len()));
                }
                Ok(found.into_iter().next().unwrap())
            };

            // Title and text column: text at most 680px wide, centred in the canvas.
            let title = one("CVS.BLK.110.201.DSK")?;
            if title.size().width > 681.0 {
                return Err(format!("title column {}px wide", title.size().width));
            }
            let body = one("CVS.BLK.210.301.DSK")?;
            // In Figma the header row (type icon, then the title) starts at the body's left
            // edge, so the title text sits to the right of the body text by the icon's width.
            let shift = title.absolute_position().x - body.absolute_position().x;
            if !(0.0..=64.0).contains(&shift) {
                return Err(format!("title text is {shift}px from the body's left edge"));
            }

            // Properties panel to the right of the page, 320px wide.
            let panel = by_label(&window, "SHL.RAL.270.001.DSK#groupbox");
            if panel.len() != 1 {
                return Err(format!(
                    "expected 1 properties panel, found {}",
                    panel.len()
                ));
            }
            if (panel[0].size().width - 320.0).abs() > 0.5 {
                return Err(format!("panel width {}", panel[0].size().width));
            }
            if panel[0].absolute_position().x <= title.absolute_position().x + title.size().width {
                return Err("properties panel is not beside the page".into());
            }

            // The old per-row controls are gone: no type chips, Up/Down/× or delete banner.
            for gone in [
                "CVS.BLK.210.304.DSK",
                "CVS.BLK.210.305.DSK",
                "CVS.BLK.210.312.DSK",
                "SHL.RAL.240.203.DSK",
            ] {
                if !by_label(&window, gone).is_empty() {
                    return Err(format!("{gone} shows on the page without a menu open"));
                }
            }
            // Every block has its drag handle, coded with its block id.
            if by_label(&window, "CVS.BLK.180.203.DSK#button").len() != 2 {
                return Err("expected a drag handle on each of the two blocks".into());
            }
            if by_label(&window, "CVS.BLK.180.203.DSK@b1#button").len() != 1 {
                return Err("expected the second block's handle to report b1".into());
            }

            // The header toggle hides and shows the properties panel.
            one("SHL.ENT.011.203.DSK@panel:open")?
                .single_click(PointerEventButton::Left)
                .await;
            if bridge.get_object_properties_open() {
                return Err("panel toggle did not close the panel".into());
            }
            if !by_label(&window, "SHL.RAL.270.001.DSK#groupbox").is_empty() {
                return Err("panel still shows after closing".into());
            }
            one("SHL.ENT.011.203.DSK@panel:closed")?
                .single_click(PointerEventButton::Left)
                .await;
            if !bridge.get_object_properties_open() {
                return Err("panel toggle did not reopen the panel".into());
            }

            // The ⋯ object menu holds favorites, history, find, undo, contents, links,
            // share and delete.
            one("CVS.BLK.410.001.DSK@closed")?
                .single_click(PointerEventButton::Left)
                .await;
            one("CVS.BLK.410.001.DSK@open")?;
            for item in [
                "SHL.RAL.210.003.DSK@favorite:obj-1",
                "CVS.BLK.160.101.DSK@menu",
                "CVS.BLK.170.101.DSK@open",
                "CVS.BLK.210.311.DSK@undo",
                "CVS.BLK.220.301.DSK@menu",
                "CVS.BLK.150.101.DSK",
                "SHL.TOP.140.401.DSK@object:space-shared",
                "SHL.RAL.240.203.DSK@object:ask",
            ] {
                one(item)?;
            }
            // Version history opens its own panel in the properties panel's place
            // (CVS.BLK.160.101, tested in cvs_blk_160_101_version_history).
            one("CVS.BLK.160.101.DSK@menu")?
                .single_click(PointerEventButton::Left)
                .await;
            if !bridge.get_version_history_open() {
                return Err("version history did not open".into());
            }
            bridge.set_version_history_open(false);
            one("CVS.BLK.410.001.DSK@closed")?
                .single_click(PointerEventButton::Left)
                .await;
            // Delete asks first; Cancel keeps the object.
            let deleted = Rc::new(RefCell::new(String::new()));
            let deleted_cb = deleted.clone();
            bridge.on_delete_object(move |id| *deleted_cb.borrow_mut() = id.to_string());
            one("SHL.RAL.240.203.DSK@object:ask")?
                .single_click(PointerEventButton::Left)
                .await;
            one("SHL.RAL.240.203.DSK@object:cancel")?
                .single_click(PointerEventButton::Left)
                .await;
            if !deleted.borrow().is_empty() {
                return Err("cancel deleted the object".into());
            }
            one("SHL.RAL.240.203.DSK@object:ask")?
                .single_click(PointerEventButton::Left)
                .await;
            one("SHL.RAL.240.203.DSK@object:confirm")?
                .single_click(PointerEventButton::Left)
                .await;
            if deleted.borrow().as_str() != "obj-1" {
                return Err(format!("delete callback {:?}", deleted.borrow()));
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
    finish(failure);
}
