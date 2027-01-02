#![allow(dead_code, unused_imports)]
include!("support/cvs_blk_harness.rs");

/// Dewey: `SHL.RAL.040.001.DSK` — Zone 5, the right sidebar frame beside the
/// object page: 320px wide, one frame, one panel at a time, chosen by its mode.
pub fn shl_ral_040_001_right_sidebar_frame() {
    let _guard = lock_slint();
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();
    slint::spawn_local(async move {
        let result: Result<(), String> = async {
            let window = open_editor(
                vec![text_prop("alpha", true)],
                vec![block("b0", 0, "First")],
            );
            let bridge = window.global::<central_shell::CentralUiBridge>();
            let frame = || -> Result<ElementHandle, String> {
                let found = by_label(&window, "SHL.RAL.040.001.DSK");
                if found.len() != 1 {
                    return Err(format!(
                        "expected 1 right sidebar frame, found {}",
                        found.len()
                    ));
                }
                Ok(found.into_iter().next().unwrap())
            };

            let f = frame()?;
            if (f.size().width - 320.0).abs() > 0.5 {
                return Err(format!("frame width {}", f.size().width));
            }
            if f.accessible_value().as_deref() != Some("mode:properties") {
                return Err(format!("frame value {:?}", f.accessible_value()));
            }
            if by_label(&window, "SHL.RAL.270.001.DSK#groupbox").len() != 1
                || !by_label(&window, "CVS.BLK.160.101.DSK#groupbox").is_empty()
            {
                return Err("properties mode should show the properties panel only".into());
            }

            // Version history takes the properties panel's place in the same frame.
            bridge.set_version_history_open(true);
            let f = frame()?;
            if f.accessible_value().as_deref() != Some("mode:history") {
                return Err(format!(
                    "frame value with history {:?}",
                    f.accessible_value()
                ));
            }
            if (f.size().width - 320.0).abs() > 0.5 {
                return Err(format!("frame width with history {}", f.size().width));
            }
            if by_label(&window, "CVS.BLK.160.101.DSK#groupbox").len() != 1
                || !by_label(&window, "SHL.RAL.270.001.DSK#groupbox").is_empty()
            {
                return Err("history mode should show the history panel only".into());
            }

            // Closing history brings the properties panel back.
            bridge.set_version_history_open(false);
            if frame()?.accessible_value().as_deref() != Some("mode:properties") {
                return Err("closing history did not return to properties".into());
            }

            // SHL.CFL.410.501.DSK — Conflict card in the Space rail (Figma 1322:8374).
            let sidebar = window.global::<central_shell::SidebarUiBridge>();
            if !by_label(&window, "SHL.CFL.410.501.DSK").is_empty() {
                return Err("conflict card should be hidden when conflict_open is false".into());
            }
            let picked = Rc::new(RefCell::new(Vec::<i32>::new()));
            let picked_c = picked.clone();
            sidebar.on_conflict_pick(move |idx| {
                picked_c.borrow_mut().push(idx);
            });
            let deferred = Rc::new(RefCell::new(false));
            let deferred_c = deferred.clone();
            sidebar.on_conflict_defer(move || {
                *deferred_c.borrow_mut() = true;
            });
            let applied = Rc::new(RefCell::new(false));
            let applied_c = applied.clone();
            sidebar.on_conflict_apply(move || {
                *applied_c.borrow_mut() = true;
            });

            sidebar.set_conflict_title("Central roadmap has two Due dates".into());
            sidebar.set_conflict_detail(
                "This laptop changed it at 2:14 PM, Deandra at 2:16 PM.".into(),
            );
            sidebar.set_conflict_branch_0("This laptop: Jan 15".into());
            sidebar.set_conflict_branch_1("Deandra: Jan 19".into());
            sidebar.set_conflict_selected_branch(0);
            sidebar.set_conflict_open(true);

            let card = by_label(&window, "SHL.CFL.410.501.DSK#groupbox");
            if card.len() != 1 {
                return Err(format!("expected 1 conflict card, found {}", card.len()));
            }
            if card[0].accessible_value().as_deref() != Some("branch:0") {
                return Err(format!(
                    "expected conflict branch:0, got {:?}",
                    card[0].accessible_value()
                ));
            }
            let radios = by_label(&window, "SHL.ENT.011.032.DSK");
            if radios.len() != 2 {
                return Err(format!("expected 2 radio buttons, found {}", radios.len()));
            }
            radios[1].invoke_accessible_default_action();
            if *picked.borrow() != vec![1] {
                return Err(format!("expected pick [1], got {:?}", *picked.borrow()));
            }
            let buttons = by_label(&window, "SHL.CFL.410.501.DSK#button");
            let later = buttons
                .iter()
                .find(|b| b.accessible_value().as_deref() == Some("later"))
                .ok_or_else(|| "missing Later button on ConflictCard".to_string())?;
            let apply = buttons
                .iter()
                .find(|b| b.accessible_value().as_deref() == Some("apply"))
                .ok_or_else(|| "missing Use selected button on ConflictCard".to_string())?;
            apply.invoke_accessible_default_action();
            if !*applied.borrow() {
                return Err("Use selected did not fire conflict-apply".into());
            }
            later.invoke_accessible_default_action();
            if !*deferred.borrow() {
                return Err("Later did not fire conflict-defer".into());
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
