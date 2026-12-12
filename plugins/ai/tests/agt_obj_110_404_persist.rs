//! Dewey: `AGT.OBJ.110.404.DSK`. Tool grants saved on the Agent object and read back (#142).

use std::collections::BTreeMap;
use std::sync::Mutex;

use central_plugin_ai::agent::grants_ui::{current_grant, load_scope, save_scope};
use central_plugin_ai::agent::policy::{
    decide, AgentScope, EffectClass, PolicyDecision, ToolGrant,
};
use central_plugin_sdk::{
    serde_json::{json, Value},
    Host, HostError, ObjectQuery, ObjectSnapshot, RegisteredMcpTool, Seam, SettingValue,
};

/// Keeps one Agent object and records its property writes.
#[derive(Default)]
struct AgentHost {
    agent: Mutex<Option<ObjectSnapshot>>,
}

impl AgentHost {
    fn with_agent(props: Value) -> Self {
        let mut snap = ObjectSnapshot::new("agent-1", "home", "system/agent", "Pepper");
        if let Value::Object(map) = props {
            snap.properties = map.into_iter().collect();
        }
        Self {
            agent: Mutex::new(Some(snap)),
        }
    }
}

impl Host for AgentHost {
    fn query(&self, _q: &ObjectQuery) -> Result<Vec<ObjectSnapshot>, HostError> {
        Ok(self.agent.lock().unwrap().iter().cloned().collect())
    }
    fn create_object(
        &self,
        _: &str,
        _: &str,
        _: BTreeMap<String, Value>,
    ) -> Result<String, HostError> {
        Err(HostError::Unsupported)
    }
    fn update_properties(
        &self,
        object_id: &str,
        props: BTreeMap<String, Value>,
    ) -> Result<(), HostError> {
        let mut guard = self.agent.lock().unwrap();
        let obj = guard
            .as_mut()
            .filter(|o| o.id == object_id)
            .ok_or_else(|| HostError::NotFound(object_id.into()))?;
        obj.properties.extend(props);
        Ok(())
    }
    fn move_to_bin(&self, _: &str) -> Result<(), HostError> {
        Err(HostError::Unsupported)
    }
    fn contributed_grantee_enabled(&self, _: &str) -> Result<bool, HostError> {
        Ok(true)
    }
    fn setting(&self, _: &str) -> Option<SettingValue> {
        None
    }
    fn secret(&self, _: &str) -> Result<Option<String>, HostError> {
        Ok(None)
    }
    fn set_secret(&self, _: &str, _: &str) -> Result<(), HostError> {
        Ok(())
    }
    fn refresh(&self, _: Seam) {}
    fn open_panel(&self, _: &str) {}
    fn mcp_catalog(&self) -> Result<Vec<RegisteredMcpTool>, HostError> {
        Ok(Vec::new())
    }
    fn call_mcp(&self, _: &str, _: Value) -> Result<Value, HostError> {
        Err(HostError::Unsupported)
    }
}

/// Dewey: `AGT.OBJ.110.404.DSK`
#[test]
fn agt_obj_110_404_persist_saved_never_reads_back() {
    let host = AgentHost::with_agent(json!({}));
    let mut scope = AgentScope::new(["home"]);
    scope
        .set_grant("fake_echo", Some(EffectClass::Outside), ToolGrant::Never)
        .unwrap();
    save_scope(&host, "agent-1", &scope).unwrap();

    let agent = host.query(&ObjectQuery::default()).unwrap().remove(0);
    let loaded = load_scope(&agent, ["home"]);
    assert_eq!(current_grant(&loaded, "fake_echo"), ToolGrant::Never);
    assert_eq!(
        decide(&loaded, "fake_echo", Some(EffectClass::Outside), None),
        PolicyDecision::Never
    );
}

/// Dewey: `AGT.OBJ.110.404.DSK`
#[test]
fn agt_obj_110_404_persist_stored_allow_for_outside_is_not_honoured() {
    // A stored Allow for an outside tool (say, from a hand-edited record) must not widen.
    let host = AgentHost::with_agent(json!({"tool_grants": {"fake_echo": "allow"}}));
    let agent = host.query(&ObjectQuery::default()).unwrap().remove(0);
    let loaded = load_scope(&agent, ["home"]);
    assert_eq!(current_grant(&loaded, "fake_echo"), ToolGrant::Ask);
    assert_eq!(
        decide(&loaded, "fake_echo", Some(EffectClass::Outside), None),
        PolicyDecision::Ask
    );
}

/// Dewey: `AGT.OBJ.110.404.DSK`
#[test]
fn agt_obj_110_404_persist_missing_value_gives_defaults() {
    let host = AgentHost::with_agent(json!({"mcp_tool_grants": ["query_view"]}));
    let agent = host.query(&ObjectQuery::default()).unwrap().remove(0);
    let loaded = load_scope(&agent, ["home"]);
    assert!(loaded.grants.is_empty());
    assert_eq!(current_grant(&loaded, "fake_echo"), ToolGrant::Ask);
}

/// Dewey: `AGT.OBJ.110.404.DSK`. The card binds to the first Agent and reads its saved grants.
#[test]
fn agt_obj_110_404_persist_binds_first_agent_grants() {
    use central_plugin_ai::agent::grants_ui::first_agent;
    let host = AgentHost::with_agent(json!({"tool_grants": {"fake_echo": "never"}}));
    let agent = first_agent(&host).expect("agent should be found");
    assert_eq!(agent.id, "agent-1");
    let loaded = load_scope(&agent, [agent.space_id.clone()]);
    assert_eq!(current_grant(&loaded, "fake_echo"), ToolGrant::Never);
    assert_eq!(loaded.spaces, vec!["home".to_string()]);
}

/// Dewey: `AGT.OBJ.110.404.DSK`. No agent yet gives no binding.
#[test]
fn agt_obj_110_404_persist_no_agent_gives_none() {
    use central_plugin_ai::agent::grants_ui::first_agent;
    let host = AgentHost::default();
    assert!(first_agent(&host).is_none());
}
