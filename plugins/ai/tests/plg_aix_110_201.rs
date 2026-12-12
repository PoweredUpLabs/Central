//! Dewey: `PLG.AIX.110.201.COR` — AI plugin Agent type registration descriptors.

use central_plugin_ai::agent::registration::AgentTypeRegistration;
use central_plugin_sdk::TypeRegistration;

/// Dewey: `PLG.AIX.110.201.COR`
#[test]
fn plg_aix_110_201_describes_agent_type_pack() {
    static REG: AgentTypeRegistration = AgentTypeRegistration;
    let types = REG.types();
    assert_eq!(types.len(), 1);
    assert_eq!(types[0].key, "system/agent");
    assert_eq!(types[0].name, "Agent");
    assert_eq!(types[0].property_keys.len(), 3);

    let props = REG.properties();
    assert_eq!(props.len(), 5);
    // Agent Hub (#143): Agent and Conversation are object properties for delegated Tasks.
    for key in ["agent", "conversation"] {
        let p = props.iter().find(|p| p.key == key).unwrap();
        assert_eq!(p.format, "objects");
        assert!(!types[0].property_keys.contains(&key.to_string()));
    }
    assert!(props.iter().any(|p| p.key == "routing_preference"
        && p.default.as_ref() == Some(&serde_json::json!("hybrid_local_first"))));
    assert!(props
        .iter()
        .any(|p| p.key == "temperature" && p.default.as_ref() == Some(&serde_json::json!(0.2))));
}
