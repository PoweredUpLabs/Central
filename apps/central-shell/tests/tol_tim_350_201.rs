mod common;

use common::{inside, label};
use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;

/// Dewey: `TOL.TIM.350.201.DSK`
#[test]
fn tol_tim_350_201_compact_timer_pill() {
    let timer = tool_time_engine::BillableTimer::new();
    assert_eq!(timer.pill_label(0), "0:00");

    common::with_shell(|window| async move {
        let topbar: Vec<_> =
            ElementHandle::find_by_element_id(&window, "CentralWin11Shell::zone-topbar").collect();
        let pill = label(&window, "TOL.TIM.350.201.DSK");
        assert_eq!(topbar.len(), 1);
        assert_eq!(pill.len(), 1);
        assert!(
            inside(&topbar[0], &pill[0]),
            "timer pill should sit inside the topbar"
        );
        assert_eq!(
            window
                .global::<central_shell::TolTimState>()
                .get_timer_label()
                .as_str(),
            "0:00"
        );
        assert_eq!(pill[0].accessible_value().as_deref(), Some("stopped"));
        pill[0].single_click(PointerEventButton::Left).await;
        let pill = label(&window, "TOL.TIM.350.201.DSK");
        assert_eq!(pill[0].accessible_value().as_deref(), Some("running"));
        assert_eq!(
            pill[0].accessible_label().as_deref(),
            Some("TOL.TIM.350.201.DSK")
        );
    });
}
