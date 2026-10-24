mod common;

use common::label;
use slint::platform::PointerEventButton;

/// Dewey: `TOL.TIM.310.101.DSK`
#[test]
fn tol_tim_310_101_active_billable_timer() {
    let mut timer = tool_time_engine::BillableTimer::new();
    assert!(!timer.is_running());
    assert_eq!(timer.pill_label(0), "0:00");
    timer.start(1_000);
    assert!(timer.is_running());
    assert_eq!(timer.elapsed_seconds(1_000 + 90_000), 90);
    assert_eq!(timer.billable_minutes(1_000 + 90_000), 1);
    assert_eq!(timer.pill_label(1_000 + 90_000), "1:30");
    timer.stop(1_000 + 90_000);
    assert!(!timer.is_running());
    assert_eq!(timer.pill_label(1_000 + 200_000), "1:30");
    timer.start(5_000);
    assert_eq!(timer.elapsed_seconds(5_000 + 30_000), 120);

    common::with_shell(|window| async move {
        let bento = label(&window, "TOL.TIM.310.101.DSK");
        let pill = label(&window, "TOL.TIM.350.201.DSK");
        assert_eq!(bento.len(), 1);
        assert_eq!(pill.len(), 1);
        assert_eq!(
            bento[0].accessible_value().as_deref(),
            Some("billable:stopped")
        );
        bento[0].single_click(PointerEventButton::Left).await;
        let bento = label(&window, "TOL.TIM.310.101.DSK");
        let pill = label(&window, "TOL.TIM.350.201.DSK");
        assert_eq!(
            bento[0].accessible_value().as_deref(),
            Some("billable:running")
        );
        assert_eq!(pill[0].accessible_value().as_deref(), Some("running"));
    });
}
