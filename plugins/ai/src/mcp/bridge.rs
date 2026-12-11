//! Line relay used by the `central-mcp` stdio bridge.

use serde_json::{json, Value};

/// Send one line; return the response line, if the message expects one.
pub fn relay(agent: &ureq::Agent, url: &str, key: &str, line: &str) -> Option<String> {
    let id = serde_json::from_str::<Value>(line)
        .ok()
        .and_then(|v| v.get("id").cloned());
    let result = agent
        .post(url)
        .set("Content-Type", "application/json")
        .set("Accept", "application/json")
        .set("Authorization", &format!("Bearer {}", key.trim()))
        .send_string(line);
    let body = match result {
        Ok(resp) => resp.into_string().unwrap_or_default(),
        Err(ureq::Error::Status(_, resp)) => resp.into_string().unwrap_or_default(),
        Err(err) => {
            let id = id?;
            return Some(
                json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "error": { "code": -32000, "message": format!("Central is not reachable at {url}: {err}. Is the app running with the local API on?") }
                })
                .to_string(),
            );
        }
    };
    let body = body.trim();
    if body.is_empty() {
        None
    } else {
        Some(body.to_string())
    }
}
