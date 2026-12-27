//! Dewey: `CVS.GPH.410.101.DSK` — graph settings menu.

use i_slint_backend_testing::ElementHandle;
use slint::ComponentHandle;

/// Dewey: `CVS.GPH.410.101.DSK`
pub fn cvs_gph_410_101_graph_local_toggle_defaults_off() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let window = central_shell::CentralShell::new().expect("shell window");
    let bridge = window.global::<central_shell::ViewsUiBridge>();
    assert!(
        !bridge.get_graph_local(),
        "the whole graph shows by default"
    );
    // The menu lives inside the graph view, so nothing is there on a fresh window.
    assert!(
        ElementHandle::find_by_accessible_label(&window, "CVS.GPH.410.101.DSK")
            .next()
            .is_none()
    );
}
