//! `central-mcp`: stdio bridge to Central's MCP server.
//!
//! Reads one JSON-RPC message per line on stdin, sends it to
//! `http://127.0.0.1:<port>/mcp` with `CENTRAL_API_KEY` as the Bearer token,
//! and writes each response as one line on stdout. Central must be running
//! with the local API on.
//!
//! Environment:
//! * `CENTRAL_API_KEY` (required): key from Settings > API keys pairing.
//! * `CENTRAL_API_PORT`: port, default 47231.
//! * `CENTRAL_MCP_URL`: full URL instead of the port (loopback only).

use std::io::{BufRead, Write};

use central_plugin_ai::mcp::bridge::relay;

fn main() {
    let key = std::env::var("CENTRAL_API_KEY").unwrap_or_default();
    let url = std::env::var("CENTRAL_MCP_URL").unwrap_or_else(|_| {
        let port = std::env::var("CENTRAL_API_PORT")
            .ok()
            .and_then(|p| p.trim().parse::<u16>().ok())
            .unwrap_or(local_api::DEFAULT_PORT);
        format!("http://127.0.0.1:{port}/mcp")
    });
    if !is_loopback_url(&url) {
        eprintln!("central-mcp: refusing non-loopback URL {url}");
        std::process::exit(2);
    }
    if key.trim().is_empty() {
        eprintln!("central-mcp: CENTRAL_API_KEY is not set; pair in Central Settings > API keys");
    }
    let agent = ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_secs(120))
        .build();
    let stdin = std::io::stdin();
    let mut out = std::io::stdout().lock();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        if let Some(reply) = relay(&agent, &url, &key, &line) {
            let _ = writeln!(out, "{reply}");
            let _ = out.flush();
        }
    }
}

fn is_loopback_url(url: &str) -> bool {
    let rest = url
        .strip_prefix("http://")
        .unwrap_or_else(|| url.strip_prefix("https://").unwrap_or(""));
    let host = rest.split(['/', ':']).next().unwrap_or("");
    matches!(host, "127.0.0.1" | "localhost" | "[") || rest.starts_with("[::1]")
}
