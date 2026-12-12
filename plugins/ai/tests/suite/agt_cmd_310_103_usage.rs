//! Dewey: `AGT.CMD.310.103.DSK` — Usage per provider card.

include!("../harness.rs");

pub fn agt_cmd_310_103_usage_per_provider() {
    run(|window| async move {
        assert_value(&window, "AGT.CMD.310.103.DSK", "Ollama (Local)|120|840");
    });
}
