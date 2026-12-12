//! Dewey: `PLG.AIX.110.201.COR` — AI plugin Agent type registration descriptors.

use central_plugin_ai::agent::registration::AgentTypeRegistration;
use central_plugin_sdk::TypeRegistration;

/// Dewey: `PLG.AIX.110.201.COR`
#[test]
fn plg_aix_110_201_describes_agent_type_pack() {
    static REG: AgentTypeRegistration = AgentTypeRegistration;
    let types = REG.types();
    let agent = types
        .iter()
        .find(|t| t.key == "system/agent")
        .expect("Agent type");
    assert_eq!(agent.name, "Agent");
    assert_eq!(agent.property_keys.len(), 3);

    // Schedule and Trigger (#145), each listing only registered properties.
    let props = REG.properties();
    for (key, name) in [
        ("system/schedule", "Schedule"),
        ("system/trigger", "Trigger"),
    ] {
        let ty = types.iter().find(|t| t.key == key).expect(key);
        assert_eq!(ty.name, name);
        for prop in &ty.property_keys {
            assert!(
                props.iter().any(|p| &p.key == prop),
                "{key} lists unknown {prop}"
            );
        }
    }
    let mut keys: Vec<_> = props.iter().map(|p| p.key.as_str()).collect();
    keys.sort_unstable();
    keys.dedup();
    assert_eq!(keys.len(), props.len(), "one entry per property key");
    assert!(types
        .iter()
        .any(|t| t.key == "system/agent_run" && t.property_keys.len() == 10));
    assert!(types
        .iter()
        .any(|t| t.key == "system/rule" && t.property_keys.len() == 2));
    // Tool calls and Approvals are private: they never sync to share peers.
    let private: Vec<&str> = props
        .iter()
        .filter(|p| p.private)
        .map(|p| p.key.as_str())
        .collect();
    assert_eq!(private, ["tool_calls", "approvals"]);
    assert!(props.iter().any(|p| p.key == "routing_preference"
        && p.default.as_ref() == Some(&serde_json::json!("hybrid_local_first"))));
    assert!(props
        .iter()
        .any(|p| p.key == "temperature" && p.default.as_ref() == Some(&serde_json::json!(0.2))));
}
