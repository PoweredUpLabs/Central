//! Dewey: `PLG.AIX.010.101.COR` — AI plugin manifest parses and matches the Cargo package.

use central_plugin_ai::plugin_manifest;
use central_plugin_sdk::Tier;

#[test]
fn plg_aix_010_101_ai_manifest_id_and_tier() {
    let m = plugin_manifest();
    assert_eq!(m.plugin.id, "central-plugin-ai");
    assert_eq!(m.plugin.name, "AI");
    assert_eq!(
        m.plugin.tier,
        Tier::CentralVerified
    );
    assert!(m.permissions.serve_mcp);
}
