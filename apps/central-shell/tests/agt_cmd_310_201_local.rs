//! Dewey test `agt_cmd_310_201_local_gguf_model_manager`.

include!("agt/harness.rs");

#[test]
fn agt_cmd_310_201_local_gguf_model_manager() {
    run(|window| async move {
        assert_value(
            &window,
            "AGT.CMD.310.201.DSK",
            "installed:1|active:hermes-3-llama-3.1-8b.Q4_K_M.gguf",
        );
        click_id(&window, "AgtCommandCenter::download-model-1").await;
        assert_value(
            &window,
            "AGT.CMD.310.201.DSK",
            "installed:2|active:llama-3.2-3b.Q4_K_M.gguf",
        );
    });
}
