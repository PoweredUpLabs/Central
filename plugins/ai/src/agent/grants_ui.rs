//! Tool grants for outside MCP tools (`AGT.OBJ.110.404.DSK`, #142). An outside tool can only
//! ask or never run: [`validate_override`] refuses Allow for `Outside`. A checkbox row shows
//! Ask (checked) or Never (unchecked); the default, with no override, is Ask.

use std::collections::BTreeMap;

use central_plugin_sdk::{EffectClass, Host, HostError, ObjectQuery, ObjectSnapshot};

use crate::agent::mcp_client::OfferedTool;
use crate::agent::policy::{
    allowed_grants, default_grant, AgentScope, PolicyError, ToolGrant, TOOL_GRANTS_KEY,
};
use crate::agent::registration::AGENT_TYPE;

/// Save the agent's Tool grants on its Agent object. A stored Allow for an outside tool is kept
/// but ignored by the gate, so saving never widens what the owner set.
pub fn save_scope(host: &dyn Host, agent_id: &str, scope: &AgentScope) -> Result<(), HostError> {
    let mut props = BTreeMap::new();
    props.insert(TOOL_GRANTS_KEY.to_string(), scope.grants_value());
    host.update_properties(agent_id, props)
}

/// The first Agent object the host can read, or `None` when there is no agent yet.
pub fn first_agent(host: &dyn Host) -> Option<ObjectSnapshot> {
    host.query(&ObjectQuery::of_type(AGENT_TYPE).limit(1))
        .ok()?
        .into_iter()
        .next()
}

/// Read the Tool grants from an Agent object. A missing value gives no overrides (the defaults).
pub fn load_scope(
    agent: &ObjectSnapshot,
    spaces: impl IntoIterator<Item = impl Into<String>>,
) -> AgentScope {
    let scope = AgentScope::new(spaces);
    match agent.properties.get(TOOL_GRANTS_KEY) {
        Some(value) => scope.with_grants_value(value),
        None => scope,
    }
}

/// One checkbox row in the Outside tools card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutsideGrantRow {
    pub name: String,
    pub description: String,
    pub grant: ToolGrant,
}

impl OutsideGrantRow {
    /// Checked means ask every time.
    pub fn ask(&self) -> bool {
        self.grant == ToolGrant::Ask
    }
}

/// The grant an outside tool shows: its override when that is allowed for `Outside`, else the
/// default (Ask). A stored Allow for an outside tool is never shown or honoured.
pub fn current_grant(scope: &AgentScope, name: &str) -> ToolGrant {
    scope
        .grants
        .get(name)
        .copied()
        .filter(|g| allowed_grants(EffectClass::Outside).contains(g))
        .unwrap_or(default_grant(EffectClass::Outside))
}

/// One row per offered outside tool, in server order.
pub fn rows(scope: &AgentScope, offered: &[OfferedTool]) -> Vec<OutsideGrantRow> {
    offered
        .iter()
        .map(|t| OutsideGrantRow {
            name: t.name.clone(),
            description: t.description.clone(),
            grant: current_grant(scope, &t.name),
        })
        .collect()
}

/// Flip a row between Ask and Never. Returns the grant it now has.
pub fn toggle(scope: &mut AgentScope, name: &str) -> Result<ToolGrant, PolicyError> {
    let next = match current_grant(scope, name) {
        ToolGrant::Ask => ToolGrant::Never,
        _ => ToolGrant::Ask,
    };
    scope.set_grant(name, Some(EffectClass::Outside), next)?;
    Ok(next)
}

/// The text the card reports for screen readers and tests: `name=ask; name=never`.
pub fn summary(rows: &[OutsideGrantRow]) -> String {
    if rows.is_empty() {
        return "none".into();
    }
    rows.iter()
        .map(|r| format!("{}={}", r.name, if r.ask() { "ask" } else { "never" }))
        .collect::<Vec<_>>()
        .join("; ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn offered(name: &str) -> OfferedTool {
        OfferedTool {
            name: name.into(),
            upstream: name.trim_start_matches("fake_").into(),
            description: "d".into(),
        }
    }

    /// Dewey: `AGT.OBJ.110.404.DSK`
    #[test]
    fn agt_obj_110_404_outside_default_is_ask_and_toggle_flips_to_never() {
        let mut scope = AgentScope::new(["space-1"]);
        let tools = vec![offered("fake_echo")];
        assert_eq!(rows(&scope, &tools)[0].grant, ToolGrant::Ask);
        assert_eq!(toggle(&mut scope, "fake_echo").unwrap(), ToolGrant::Never);
        assert_eq!(rows(&scope, &tools)[0].grant, ToolGrant::Never);
        assert_eq!(toggle(&mut scope, "fake_echo").unwrap(), ToolGrant::Ask);
    }

    /// Dewey: `AGT.OBJ.110.404.DSK`
    #[test]
    fn agt_obj_110_404_outside_allow_is_never_shown_or_honoured() {
        let mut scope = AgentScope::new(["space-1"]);
        // A stored Allow (from an older build) is ignored; the row shows the default.
        scope.grants.insert("fake_echo".into(), ToolGrant::Allow);
        assert_eq!(current_grant(&scope, "fake_echo"), ToolGrant::Ask);
        // Setting Allow directly is refused by the policy.
        assert!(scope
            .set_grant("fake_echo", Some(EffectClass::Outside), ToolGrant::Allow)
            .is_err());
    }

    /// Dewey: `AGT.OBJ.110.404.DSK`
    #[test]
    fn agt_obj_110_404_outside_summary_reports_each_row() {
        let mut scope = AgentScope::new(["space-1"]);
        assert_eq!(summary(&rows(&scope, &[])), "none");
        toggle(&mut scope, "fake_echo").unwrap();
        let tools = vec![offered("fake_echo"), offered("fake_read")];
        assert_eq!(
            summary(&rows(&scope, &tools)),
            "fake_echo=never; fake_read=ask"
        );
    }
}
