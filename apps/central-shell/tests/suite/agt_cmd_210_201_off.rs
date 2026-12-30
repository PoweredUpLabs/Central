//! Dewey: `AGT.CMD.210.201.DSK` — a shell without AI has no agent page and no agent chat.

use slint::ComponentHandle;

mod common;

pub fn agt_cmd_210_201_off_leaves_the_shell_as_it_was() {
    common::run_shell(|window| async move {
        let ui = window.global::<central_shell::CentralUiBridge>();
        ui.set_active_view_mode("object_editor".into());
        ui.set_object_properties_open(true);
        let agents = window.global::<central_shell::AgentPagesBridge>();
        assert_eq!(agents.get_page(), "");
        assert!(!agents.get_rail_open());
        assert!(common::labeled(&window, "AGT.CMD.210.201.DSK").is_empty());
        assert!(common::labeled(&window, "AGT.CMD.010.001.DSK").is_empty());
        assert_eq!(common::labeled(&window, "SHL.RAL.040.001.DSK").len(), 1);
    });
}
