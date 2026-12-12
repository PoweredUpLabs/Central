//! Dewey: `PLG.AIX.110.201.COR` — AI plugin Agent type registration descriptors.

use central_plugin_ai::agent::registration::AgentTypeRegistration;
use central_plugin_sdk::TypeRegistration;

/// Dewey: `PLG.AIX.110.201.COR`
#[test]
fn plg_aix_110_201_describes_agent_type_pack() {
    static REG: AgentTypeRegistration = AgentTypeRegistration;
    let types = REG.types();
    assert_eq!(types.len(), 3);
    assert_eq!(types[0].key, "system/agent");
    assert_eq!(types[0].name, "Agent");
    assert_eq!(types[0].property_keys.len(), 3);

    let props = REG.properties();
    assert_eq!(props.len(), 15);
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
