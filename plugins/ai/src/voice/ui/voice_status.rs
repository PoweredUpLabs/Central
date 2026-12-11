//! Fetch `/v1/voice/status` over loopback or read embedded `AppState`.

use std::net::SocketAddr;

use crate::voice::server::status;
use serde_json::Value;
use slint::SharedString;

use super::voice::embedded_app_state;

pub async fn fetch_voice_status_http(addr: SocketAddr) -> Result<Value, String> {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::time::{sleep, Duration};

    let host = addr.ip().to_string();
    let request =
        format!("GET /v1/voice/status HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n");

    let mut last_err = String::from("no attempts");
    for attempt in 0..12 {
        if attempt > 0 {
            sleep(Duration::from_millis(25 * attempt)).await;
        }
        let mut stream = match tokio::net::TcpStream::connect(addr).await {
            Ok(s) => s,
            Err(e) => {
                last_err = format!("connect {addr}: {e}");
                continue;
            }
        };
        if stream.write_all(request.as_bytes()).await.is_err() {
            last_err = "write failed".into();
            continue;
        }
        let mut buf = Vec::new();
        match stream.read_to_end(&mut buf).await {
            Ok(_) => {
                let text = String::from_utf8_lossy(&buf);
                if let Some(body) = text.split("\r\n\r\n").nth(1) {
                    match serde_json::from_str::<Value>(body.trim()) {
                        Ok(json) => return Ok(json),
                        Err(e) => last_err = format!("invalid JSON: {e}"),
                    }
                } else {
                    last_err = "missing HTTP body".into();
                }
            }
            Err(e) => last_err = e.to_string(),
        }
    }
    Err(last_err)
}

pub fn fetch_voice_status_json(addr: Option<SocketAddr>) -> Result<Value, String> {
    if let Some(state) = embedded_app_state() {
        return Ok(status::status_json(&state));
    }
    let addr = addr.ok_or_else(|| "voice server address unknown (not embedded)".to_string())?;
    tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(fetch_voice_status_http(addr))
    })
}

pub fn dash_labels_from_json(value: &Value) -> VoiceDashLabels {
    let components = value["components"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .map(|c| {
                    format!(
                        "{}: {} ({}) — {}",
                        c["id"].as_str().unwrap_or("?"),
                        c["state"].as_str().unwrap_or("unknown"),
                        c["error_code"].as_str().unwrap_or(""),
                        c["detail"].as_str().unwrap_or("unknown")
                    )
                })
                .collect::<Vec<_>>()
                .join("\n")
        })
        .unwrap_or_else(|| "unknown".to_string());

    let conn = &value["connection"];
    VoiceDashLabels {
        poll_status: SharedString::from("ok"),
        bind_addr: json_str(&value["bind_addr"]),
        component_summary: SharedString::from(components),
        connection_where: format_section(&conn["where"]),
        connection_how: format_section(&conn["how"]),
        connection_who: format_who(&conn["who"]),
        connection_network: format_section(&conn["network"]),
        connection_integrations: format_integrations(&conn["integrations"]),
    }
}

fn json_str(v: &Value) -> SharedString {
    SharedString::from(v.as_str().unwrap_or("unknown"))
}

fn format_section(obj: &Value) -> SharedString {
    let Some(map) = obj.as_object() else {
        return SharedString::from("unknown");
    };
    let mut lines = Vec::new();
    for (k, v) in map {
        lines.push(format!("{k}: {}", value_line(v)));
    }
    lines.sort();
    SharedString::from(if lines.is_empty() {
        "unknown".to_string()
    } else {
        lines.join("\n")
    })
}

fn value_line(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        other => other.to_string(),
    }
}

fn format_who(who: &Value) -> SharedString {
    let count = who["active_connections"]
        .as_u64()
        .map(|n| n.to_string())
        .unwrap_or_else(|| "unknown".to_string());
    let clients = who["clients"].as_array();
    let mut lines = vec![format!("active_connections: {count}")];
    if let Some(list) = clients {
        if list.is_empty() {
            lines.push("clients: (none)".into());
        } else {
            for (i, c) in list.iter().enumerate() {
                lines.push(format!(
                    "client[{}]: session={} peer={} mode={} update={}",
                    i,
                    c["session_id"].as_str().unwrap_or("unknown"),
                    c["peer_addr"].as_str().unwrap_or("unknown"),
                    c["mode"].as_str().unwrap_or("unknown"),
                    c["last_session_update"].to_string(),
                ));
            }
        }
    } else {
        lines.push("clients: unknown".into());
    }
    SharedString::from(lines.join("\n"))
}

fn format_integrations(integ: &Value) -> SharedString {
    let mut lines = Vec::new();
    if let Some(talk) = integ.get("hermes_talk").and_then(Value::as_object) {
        lines.push("hermes_talk:".into());
        for (k, v) in talk {
            lines.push(format!("  {k}: {}", value_line(v)));
        }
    } else {
        lines.push("hermes_talk: unknown".into());
    }
    for key in ["hermes_mcp_server", "plugin_agent"] {
        if let Some(obj) = integ.get(key).and_then(Value::as_object) {
            lines.push(format!("{key}:"));
            for (k, v) in obj {
                lines.push(format!("  {k}: {}", value_line(v)));
            }
        }
    }
    if let Some(err) = integ.get("last_runtime_error") {
        lines.push(format!("last_runtime_error: {}", value_line(err)));
    }
    SharedString::from(lines.join("\n"))
}

/// Slint-bindable dashboard strings.
#[derive(Debug, Clone)]
pub struct VoiceDashLabels {
    pub poll_status: SharedString,
    pub bind_addr: SharedString,
    pub component_summary: SharedString,
    pub connection_where: SharedString,
    pub connection_how: SharedString,
    pub connection_who: SharedString,
    pub connection_network: SharedString,
    pub connection_integrations: SharedString,
}

/// Worst-of rollup for tray icon coloring.
pub fn tray_health_label(value: Option<&Value>) -> &'static str {
    let Some(json) = value else {
        return "unknown";
    };
    let Some(comps) = json["components"].as_array() else {
        return "unknown";
    };
    let mut seen_ok = false;
    let mut seen_degraded = false;
    for c in comps {
        match c["state"].as_str().unwrap_or("unknown") {
            "error" => return "error",
            "degraded" => seen_degraded = true,
            "ok" => seen_ok = true,
            _ => return "unknown",
        }
    }
    if seen_degraded {
        "degraded"
    } else if seen_ok {
        "ok"
    } else {
        "unknown"
    }
}

impl Default for VoiceDashLabels {
    fn default() -> Self {
        Self {
            poll_status: SharedString::from("idle"),
            bind_addr: SharedString::from("unknown"),
            component_summary: SharedString::from("unknown"),
            connection_where: SharedString::from("unknown"),
            connection_how: SharedString::from("unknown"),
            connection_who: SharedString::from("unknown"),
            connection_network: SharedString::from("unknown"),
            connection_integrations: SharedString::from("unknown"),
        }
    }
}
