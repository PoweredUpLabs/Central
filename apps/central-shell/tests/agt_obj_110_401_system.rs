//! Dewey test `agt_obj_110_401_system_prompt_editor`.

include!("agt/harness.rs");

#[test]
fn agt_obj_110_401_system_prompt_editor() {
    run(|window| async move {
        let initial = labeled(&window, "AGT.OBJ.110.401.DSK")
            .accessible_value()
            .unwrap_or_default()
            .to_string();
        assert!(initial.contains("local-first"), "{initial}");
        click_id(&window, "AgtObjectView::prompt-input").await;
        select_all(&window);
        press(&window, "P");
        press(&window, "x");
        assert_value(&window, "AGT.OBJ.110.401.DSK", "Px");
        click_id(&window, "AgtCommandCenter::agent-row-1").await;
        let ledger = labeled(&window, "AGT.OBJ.110.401.DSK")
            .accessible_value()
            .unwrap_or_default()
            .to_string();
        assert!(ledger.contains("Ledger Clerk"), "{ledger}");
        click_id(&window, "AgtCommandCenter::agent-row-0").await;
        assert_value(&window, "AGT.OBJ.110.401.DSK", "Px");
    });
}
