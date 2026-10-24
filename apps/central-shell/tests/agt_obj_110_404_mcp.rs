//! Dewey test `agt_obj_110_404_mcp_tool_grant_checkboxes`.

include!("agt/harness.rs");

#[test]
fn agt_obj_110_404_mcp_tool_grant_checkboxes() {
    run(|window| async move {
        assert_value(
            &window,
            "AGT.OBJ.110.404.DSK",
            "query_view,create_task,mediate_crdt_conflict",
        );
        click_id(&window, "AgtObjectView::grant-mediate").await;
        assert_value(&window, "AGT.OBJ.110.404.DSK", "query_view,create_task");
    });
}
