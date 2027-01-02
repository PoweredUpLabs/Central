//! Test fixtures for Agents Central hub UI (`AGT.CMD.*`).

use crate::agt_ui::AgtBridge;

/// Three-agent demo matching legacy UI tests until vault wiring lands.
pub fn apply_three_agent_demo(bridge: &AgtBridge) {
    bridge.set_agent_count(3);
    bridge.set_selected_index(0);
    bridge.set_hub_agents_summary(
        "3|agent-central|Central agent|Ready|agent-ledger|Ledger Clerk|Idle|agent-research|Research|Running"
            .into(),
    );
    bridge.set_hub_usage_summary("Ollama (Local)|120|840".into());
    bridge.set_hub_board_summary("todo:1|running:1|done:1".into());
    bridge.set_front_desk_agent_id("agent-central".into());
    bridge.set_front_desk_agent_name("Central agent".into());
}
