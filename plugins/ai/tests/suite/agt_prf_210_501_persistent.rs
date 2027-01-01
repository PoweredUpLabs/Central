//! Dewey test `agt_prf_210_501_persistent_conversation_thread`.

include!("../harness.rs");

pub fn agt_prf_210_501_persistent_conversation_thread() {
    run(|window| async move {
        assert_value(
            &window,
            "AGT.PRF.210.501.DSK",
            "1|Central agent is ready in this Space.",
        );
        click_id(&window, "AgtProfileView::send-thread").await;
        assert_value(&window, "AGT.PRF.210.501.DSK", "2|What should we do next?");
    });
}
