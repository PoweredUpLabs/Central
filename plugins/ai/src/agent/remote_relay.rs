//! Desktop → sync-node Iroh session for phone agent ask (#145 Part B).

use std::net::SocketAddr;
use std::sync::OnceLock;
use std::thread;
use std::time::Duration;

use central_plugin_sdk::{Host, SettingValue};
use db_sync::{run_desktop_session, AGENT_ASK_ALPN};
use iroh::{Endpoint, NodeAddr, NodeId, RelayMode};

use super::remote_ask::answer_agent_ask;
use super::schedule::ai_enabled;

pub const SETTING_ACCOUNT_HEX: &str = "central/account_public_hex";
pub const SETTING_NODE_CONFIG: &str = "central/node_config_toml";

const RECONNECT: Duration = Duration::from_secs(15);

struct RelayPlan {
    account_hex: String,
    peer: NodeAddr,
}

pub fn spawn_agent_ask_relay() {
    static START: OnceLock<()> = OnceLock::new();
    START.get_or_init(|| {
        thread::spawn(|| {
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("agent ask relay runtime");
            loop {
                let plan = crate::voice::app::host_ctx::with_ai_host(relay_plan).flatten();
                if let Some(plan) = plan {
                    let _ = rt.block_on(run_relay_session(plan));
                }
                thread::sleep(RECONNECT);
            }
        });
    });
}

fn relay_plan(host: &dyn Host) -> Option<RelayPlan> {
    if !ai_enabled(host) {
        return None;
    }
    let account_hex = match host.setting(SETTING_ACCOUNT_HEX) {
        Some(SettingValue::Text(hex)) if !hex.is_empty() => hex,
        _ => return None,
    };
    let toml = match host.setting(SETTING_NODE_CONFIG) {
        Some(SettingValue::Text(t)) if !t.trim().is_empty() => t,
        _ => return None,
    };
    let peer = parse_node_addr(&toml).ok()?;
    Some(RelayPlan { account_hex, peer })
}

async fn run_relay_session(plan: RelayPlan) -> Result<(), String> {
    let endpoint = Endpoint::builder()
        .relay_mode(RelayMode::Disabled)
        .discovery_local_network()
        .bind()
        .await
        .map_err(|e| e.to_string())?;
    let conn = endpoint
        .connect(plan.peer, AGENT_ASK_ALPN)
        .await
        .map_err(|e| e.to_string())?;
    let (send, recv) = conn.open_bi().await.map_err(|e| e.to_string())?;
    let (mut send, mut recv) = (send, recv);
    run_desktop_session(
        plan.account_hex,
        &mut send,
        &mut recv,
        |agent, question| async move {
            let answered = crate::voice::app::host_ctx::with_ai_host(|host| {
                answer_agent_ask(host, &agent, &question)
            });
            answered.unwrap_or_else(|| Err("Central AI host is not ready.".into()))
        },
    )
    .await
}

fn parse_node_addr(toml_text: &str) -> Result<NodeAddr, String> {
    let value: toml::Value = toml::from_str(toml_text).map_err(|e| e.to_string())?;
    let table = value
        .as_table()
        .ok_or_else(|| "node config must be a table".to_string())?;
    let node_id_str = table
        .get("node_id")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "node config needs node_id".to_string())?;
    let node_id: NodeId = node_id_str
        .parse()
        .map_err(|_| "invalid node_id".to_string())?;
    let addrs: Vec<SocketAddr> = table
        .get("addresses")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|entry| entry.as_str().and_then(|s| s.parse().ok()))
                .collect()
        })
        .unwrap_or_default();
    Ok(NodeAddr::from_parts(node_id, None, addrs))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_node_config_needs_node_id() {
        assert!(parse_node_addr("network_mode = \"x\"").is_err());
    }
}
