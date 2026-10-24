//! Dewey test `agt_obj_210_501_persistent_conversation_thread`.

include!("agt/harness.rs");

#[test]
fn agt_obj_210_501_persistent_conversation_thread() {
    run(|window| async move {
        assert_value(
            &window,
            "AGT.OBJ.210.501.DSK",
            "1|Pepper is ready in this Space.",
        );
        click_id(&window, "AgtObjectView::send-thread").await;
        assert_value(&window, "AGT.OBJ.210.501.DSK", "2|What should we do next?");
    });
}
