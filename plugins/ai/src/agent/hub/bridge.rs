//! Refresh [`AgtBridge`] from vault data for Agents Central.

use central_plugin_sdk::{Host, HostError, ObjectQuery, SettingValue};

use super::usage;
use super::SETTING_FRONT_DESK_AGENT;
use crate::agent::schedule::{device_picker_summary, schedules_summary};
use crate::agt_ui::AgtBridge;

const AGENT_TYPE: &str = "system/agent";

pub fn refresh_agent_cc(bridge: &AgtBridge, host: &dyn Host) -> Result<(), HostError> {
    let agents = host.query(&ObjectQuery::of_type(AGENT_TYPE).limit(50))?;
    bridge.set_agent_count(agents.len().min(8) as i32);
    let mut summary = format!("{}|", agents.len());
    for (idx, agent) in agents.iter().take(5).enumerate() {
        if idx > 0 {
            summary.push('|');
        }
        let status = agent
            .properties
            .get("run_status")
            .and_then(|v| v.as_str())
            .unwrap_or("Idle");
        summary.push_str(&format!("{}|{}|{}", agent.id, agent.title, status));
    }
    bridge.set_hub_agents_summary(summary.into());
    if let Ok(rows) = usage::usage_by_provider(host) {
        let usage_line = rows
            .first()
            .map(|r| format!("{}|{}|{}", r.provider, r.tokens_today, r.tokens_week))
            .unwrap_or_default();
        bridge.set_hub_usage_summary(usage_line.into());
    }
    let desk = match host.setting(SETTING_FRONT_DESK_AGENT) {
        Some(SettingValue::Text(id)) if !id.is_empty() => id,
        _ => agents.first().map(|a| a.id.clone()).unwrap_or_default(),
    };
    if !desk.is_empty() {
        bridge.set_front_desk_agent_id(desk.clone().into());
        if let Some(agent) = agents.iter().find(|a| a.id == desk) {
            bridge.set_front_desk_agent_name(agent.title.clone().into());
        }
    }
    bridge.invoke_refresh_safety_line();
    if let Ok(line) = schedules_summary(host) {
        bridge.set_hub_schedules_summary(line.into());
    }
    if let Ok(picker) = device_picker_summary(host, "") {
        bridge.set_schedule_device_picker(picker.into());
    }
    Ok(())
}
