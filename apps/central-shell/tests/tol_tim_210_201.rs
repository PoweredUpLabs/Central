mod common;

use common::label;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;

/// Dewey: `TOL.TIM.210.201.DSK`
#[test]
fn tol_tim_210_201_mount_auto_scheduler() {
    let placed = tool_time_engine::auto_schedule(
        &tool_time_engine::sample_timeline_blocks(),
        &tool_time_engine::sample_unscheduled_tasks(),
    );
    assert_eq!(placed.len(), 1);
    assert_eq!(placed[0].task_id, "client-call");
    assert_eq!(placed[0].start_minute_24h, 600);
    assert_eq!(placed[0].duration_minutes, 45);
    assert!(placed[0].billable);

    let packed = tool_time_engine::auto_schedule(
        &[],
        &[
            tool_time_engine::UnscheduledTask {
                id: "a".into(),
                label: "A".into(),
                duration_minutes: 30,
                billable: false,
            },
            tool_time_engine::UnscheduledTask {
                id: "b".into(),
                label: "B".into(),
                duration_minutes: 30,
                billable: true,
            },
        ],
    );
    assert_eq!(packed[0].start_minute_24h, 0);
    assert_eq!(packed[1].start_minute_24h, 30);

    let merged = tool_time_engine::auto_schedule(
        &[
            tool_time_engine::TimelineBlock {
                id: "early".into(),
                label: "Early".into(),
                start_minute_24h: 0,
                duration_minutes: 100,
            },
            tool_time_engine::TimelineBlock {
                id: "overlap".into(),
                label: "Overlap".into(),
                start_minute_24h: 50,
                duration_minutes: 70,
            },
        ],
        &[tool_time_engine::UnscheduledTask {
            id: "after".into(),
            label: "After".into(),
            duration_minutes: 30,
            billable: false,
        }],
    );
    assert_eq!(merged[0].start_minute_24h, 120);

    let overflow = tool_time_engine::auto_schedule(
        &[tool_time_engine::TimelineBlock {
            id: "full".into(),
            label: "Full".into(),
            start_minute_24h: 0,
            duration_minutes: 1400,
        }],
        &[tool_time_engine::UnscheduledTask {
            id: "too-big".into(),
            label: "Too big".into(),
            duration_minutes: 120,
            billable: false,
        }],
    );
    assert!(overflow.is_empty());

    common::with_shell(|window| async move {
        assert!(label(&window, "TOL.TIM.210.201.DSK").is_empty());
        window
            .global::<central_shell::CentralUiBridge>()
            .set_active_view_tab("timeline".into());
        let control = label(&window, "TOL.TIM.210.201.DSK");
        assert_eq!(control.len(), 1);
        assert_eq!(control[0].accessible_value().as_deref(), Some("idle"));
        assert!(control[0].size().height > 20.0);
        control[0].single_click(PointerEventButton::Left).await;
        let control = label(&window, "TOL.TIM.210.201.DSK");
        assert_eq!(
            control[0].accessible_value().as_deref(),
            Some("mounted:600")
        );
    });
}
