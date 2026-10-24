//! Dewey test `agt_obj_210_502_agent_to_agent_query_hooks`.

include!("agt/harness.rs");

#[test]
fn agt_obj_210_502_agent_to_agent_query_hooks() {
    run(|window| async move {
        assert_value(&window, "AGT.OBJ.210.502.DSK", "idle");
        click_id(&window, "AgtObjectView::ask-peer").await;
        assert_value(
            &window,
            "AGT.OBJ.210.502.DSK",
            "asked:Ledger Clerk|Routed to Ledger Clerk: check open invoices",
        );
    });
}
