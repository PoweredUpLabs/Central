//! Dewey: `ENG.XRT.510.501.COR` — MCP tool registry and routing in the plugin host (#213).
#![cfg(feature = "host")]

use central_plugin_sdk::registry::*;
use central_plugin_sdk::*;
use serde_json::json;

struct Tooly {
    manifest: Manifest,
}

impl Tooly {
    fn new(id: &str, serve_mcp: bool) -> Self {
        let toml = format!(
            "[plugin]\nid = \"{id}\"\nname = \"{id}\"\nversion = \"0.1.0\"\nsdk = \"0.1\"\n\
             [permissions]\nserve_mcp = {serve_mcp}\n[contributes]\nmcp_tools = [\"greet\"]\n"
        );
        Self {
            manifest: Manifest::from_toml(&toml).unwrap().0,
        }
    }
}

impl Plugin for Tooly {
    fn manifest(&self) -> &Manifest {
        &self.manifest
    }
    fn mcp_tools(&self) -> Option<&dyn McpTools> {
        Some(self)
    }
}

impl McpTools for Tooly {
    fn list(&self) -> Vec<McpTool> {
        vec![McpTool::new(
            "greet",
            "Greet",
            "Says hello to a name.",
            json!({"type": "object", "properties": {"name": {"type": "string"}}, "required": ["name"]}),
        )
        .with_effect(EffectClass::Write)]
    }
    fn call(
        &self,
        _host: &dyn Host,
        name: &str,
        args: serde_json::Value,
    ) -> Result<serde_json::Value, PluginError> {
        assert_eq!(name, "greet");
        let who = args["name"]
            .as_str()
            .ok_or_else(|| PluginError::msg("name is required"))?;
        Ok(json!({ "text": format!("Hello, {who}!") }))
    }
}

/// Dewey: `ENG.XRT.510.501.COR`
#[test]
fn eng_xrt_510_501_mcp_registry_routes_and_guards() {
    let host = PluginHost::new(sdk_version());
    host.register(
        Box::new(Tooly::new("central-plugin-hello", false)),
        TierProof::FirstPartyBuild,
    )
    .unwrap();
    host.install("central-plugin-hello").unwrap();

    // 1. Listed as <slug>_<name> with its schema, routed by qualified name.
    let tools = host.mcp_tools();
    assert_eq!(tools.len(), 1);
    assert_eq!(tools[0].qualified, "hello_greet");
    assert_eq!(tools[0].tool.effect, Some(EffectClass::Write));
    assert_eq!(tools[0].tool.effective_effect(), EffectClass::Write);
    assert_eq!(tools[0].tool.input_schema["required"], json!(["name"]));

    let legacy: McpTool = serde_json::from_value(json!({
        "name": "legacy",
        "title": "Legacy",
        "description": "No effect field.",
        "input_schema": {"type": "object"},
    }))
    .unwrap();
    assert_eq!(legacy.effect, None);
    assert_eq!(legacy.effective_effect(), EffectClass::Outside);

    let fresh = McpTool::new(
        "fresh",
        "Fresh",
        "Still outside by default.",
        json!({"type": "object"}),
    );
    assert_eq!(fresh.effect, None);
    assert_eq!(fresh.effective_effect(), EffectClass::Outside);
    assert_eq!(
        host.call_mcp("hello_greet", json!({"name": "Ada"}))
            .unwrap(),
        json!({"text": "Hello, Ada!"})
    );
    assert!(host.call_mcp("hello_missing", json!({})).is_err());

    // 2. A second plugin registering the same qualified name is refused.
    //    `hello` (community) slugs to `hello` too.
    assert_eq!(
        host.register(Box::new(Tooly::new("hello", false)), TierProof::None),
        Err(RegisterError::DuplicateMcpTool("hello_greet".into()))
    );

    // 3. Only a serve_mcp plugin may read the catalog and call other plugins' tools.
    host.register(
        Box::new(Tooly::new("central-plugin-agent", true)),
        TierProof::FirstPartyBuild,
    )
    .unwrap();
    host.install("central-plugin-agent").unwrap();
    let agent = host.host_for("central-plugin-agent");
    let names: Vec<_> = agent
        .mcp_catalog()
        .unwrap()
        .into_iter()
        .map(|t| t.qualified)
        .collect();
    assert_eq!(names, vec!["hello_greet", "agent_greet"]);
    assert_eq!(
        agent
            .call_mcp("hello_greet", json!({"name": "Bo"}))
            .unwrap(),
        json!({"text": "Hello, Bo!"})
    );
    let plain = host.host_for("central-plugin-hello");
    assert!(matches!(
        plain.mcp_catalog(),
        Err(HostError::NotPermitted(_))
    ));
    assert!(matches!(
        plain.call_mcp("agent_greet", json!({"name": "x"})),
        Err(HostError::NotPermitted(_))
    ));
    host.uninstall("central-plugin-hello").unwrap();
    assert!(
        host.call_mcp("hello_greet", json!({"name": "Ada"}))
            .is_err(),
        "uninstalled tools leave the catalog"
    );
}
