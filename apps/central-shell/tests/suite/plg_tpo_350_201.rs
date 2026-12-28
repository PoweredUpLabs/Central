mod common;

use common::label;
use i_slint_backend_testing::ElementHandle;
use slint::ComponentHandle;

/// Dewey: `PLG.TPO.350.201.DSK`
pub fn plg_tpo_350_201_compact_timer_pill() {
    let timer = tool_time_engine::BillableTimer::new();
    assert_eq!(timer.pill_label(0), "0:00");

    common::with_shell(|window| async move {
        // The pill left the top bar; the timer state it showed is kept.
        assert!(label(&window, "PLG.TPO.350.201.DSK").is_empty());
        assert_eq!(
            window
                .global::<central_shell::TolTimState>()
                .get_timer_label()
                .as_str(),
            "0:00"
        );
    });
}
