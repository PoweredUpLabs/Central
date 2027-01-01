//! Dewey: `AGT.CMD.110.202.DSK` — front-desk agent picker.

include!("../harness.rs");

pub fn agt_cmd_110_202_front_desk_picker() {
    run(|window| async move {
        assert_value(
            &window,
            "AGT.CMD.110.202.DSK",
            "agent-central|Central agent",
        );
    });
}
