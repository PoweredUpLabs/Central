// Shared fixture for the Pepper HQ schedule tests (#145). Included after `harness.rs`.

#[allow(dead_code)]
fn fixture_view() -> central_plugin_ai::schedule_ui::ScheduleView {
    use central_plugin_ai::agent::schedule::{DeviceInfo, Schedule};
    let now = chrono::NaiveDate::from_ymd_opt(2026, 12, 11)
        .unwrap()
        .and_hms_opt(12, 0, 0)
        .unwrap();
    let schedule = |id: &str, title: &str, device: &str, enabled: bool| Schedule {
        id: id.into(),
        space_id: "space-personal".into(),
        title: title.into(),
        agent_id: "agent-pepper".into(),
        prompt: "Sort my mail".into(),
        repeat: "weekdays 08:00".into(),
        run_on_device: device.into(),
        next_run: None,
        last_run: String::new(),
        enabled,
    };
    central_plugin_ai::schedule_ui::ScheduleView {
        schedules: vec![
            schedule("sched-mail", "Sort mail", "", true),
            schedule("sched-digest", "Weekly digest", "laptop", false),
        ],
        agent_names: [("agent-pepper".to_string(), "Pepper".to_string())].into(),
        devices: vec![
            DeviceInfo {
                id: "deandra".into(),
                name: "deandra (this device)".into(),
                last_seen: Some(now),
            },
            DeviceInfo {
                id: "laptop".into(),
                name: "laptop".into(),
                last_seen: Some(now - chrono::Duration::hours(3)),
            },
        ],
        now: Some(now),
    }
}

#[allow(dead_code)]
fn with_label(window: &AgtWorkspaceHost, label: &str) -> Vec<ElementHandle> {
    ElementHandle::find_by_accessible_label(window, label).collect()
}

#[allow(dead_code)]
fn has_value(window: &AgtWorkspaceHost, label: &str, value: &str) -> bool {
    with_label(window, label)
        .iter()
        .any(|e| e.accessible_value().as_deref() == Some(value))
}

/// The one value under `label` that starts with `prefix`.
#[allow(dead_code)]
fn value_of(window: &AgtWorkspaceHost, label: &str, prefix: &str) -> String {
    let found: Vec<String> = with_label(window, label)
        .iter()
        .filter_map(|e| e.accessible_value().map(|v| v.to_string()))
        .filter(|v| v.starts_with(prefix))
        .collect();
    assert_eq!(found.len(), 1, "{label} {prefix}: {found:?}");
    found[0].clone()
}

#[allow(dead_code)]
async fn click_value(window: &AgtWorkspaceHost, label: &str, value: &str) {
    let found: Vec<_> = with_label(window, label)
        .into_iter()
        .filter(|e| e.accessible_value().as_deref() == Some(value))
        .collect();
    assert_eq!(found.len(), 1, "{label} {value} matched {}", found.len());
    found[0].single_click(PointerEventButton::Left).await;
}
