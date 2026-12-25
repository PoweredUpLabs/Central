//! OpenAI-compatible chat adapter (`AGT.RTR.210.202.COR`).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use serde_json::{json, Value};

use crate::agent::presets::AuthHeaderStyle;
use crate::agent::provider::{
    AgentProvider, ProviderCapabilities, ProviderError, ProviderEvent, ProviderRequest,
    ProviderStream, ProviderWire,
};
use crate::agent::sse::parse_sse_data_lines;

pub struct OpenAiCompatAdapter {
    pub base_url: String,
    pub api_key: Option<String>,
    pub model: String,
    pub auth: AuthHeaderStyle,
    client: ureq::Agent,
    cancelled: Arc<AtomicBool>,
}

impl OpenAiCompatAdapter {
    pub fn new(
        base_url: impl Into<String>,
        api_key: Option<String>,
        model: impl Into<String>,
        auth: AuthHeaderStyle,
    ) -> Self {
        Self {
            base_url: base_url.into(),
            api_key,
            model: model.into(),
            auth,
            client: ureq::AgentBuilder::new()
                .timeout_connect(Duration::from_millis(2_000))
                .timeout_read(Duration::from_millis(10_000))
                .build(),
            cancelled: Arc::new(AtomicBool::new(false)),
        }
    }

    fn chat_url(&self) -> String {
        let base = self.base_url.trim_end_matches('/');
        format!("{base}/chat/completions")
    }

    pub fn start_streaming_http(
        &self,
        request: ProviderRequest,
    ) -> Result<Vec<ProviderEvent>, ProviderError> {
        let mut body = json!({
            "model": self.model,
            "stream": true,
            "messages": request.messages.iter().map(|m| json!({"role": m.role, "content": m.content})).collect::<Vec<_>>(),
            "tools": request.tools,
        });
        if reports_usage_on_request(&self.base_url) {
            body["stream_options"] = json!({ "include_usage": true });
        }
        let mut req = self
            .client
            .post(&self.chat_url())
            .set("Content-Type", "application/json");
        if let Some(key) = &self.api_key {
            match self.auth {
                AuthHeaderStyle::Bearer => {
                    req = req.set("Authorization", &format!("Bearer {key}"));
                }
                AuthHeaderStyle::ApiKey => {
                    req = req.set("api-key", key);
                }
            }
        }
        let resp = req
            .send_string(&body.to_string())
            .map_err(|e| ProviderError::Message(e.to_string()))?;
        let text = resp
            .into_string()
            .map_err(|e| ProviderError::Message(e.to_string()))?;
        if self.cancelled.load(Ordering::Relaxed) {
            return Ok(vec![ProviderEvent::Cancelled]);
        }
        parse_openai_sse_response(&text)
    }

    /// For tests: feed raw SSE body without HTTP.
    pub fn parse_fixture_sse(body: &str) -> Result<Vec<ProviderEvent>, ProviderError> {
        parse_openai_sse_response(body)
    }
}

/// OpenAI, Azure and DeepSeek leave token counts out of a stream unless asked. The other
/// presets aren't sent the option, because some OpenAI-compatible APIs refuse unknown fields.
fn reports_usage_on_request(base_url: &str) -> bool {
    ["api.openai.com", ".openai.azure.com", "api.deepseek.com"]
        .iter()
        .any(|host| base_url.contains(host))
}

fn parse_openai_sse_response(body: &str) -> Result<Vec<ProviderEvent>, ProviderError> {
    let mut events = Vec::new();
    for data in parse_sse_data_lines(body) {
        let v: Value =
            serde_json::from_str(&data).map_err(|e| ProviderError::Message(e.to_string()))?;
        if let Some(tool) = v
            .pointer("/choices/0/delta/tool_calls/0")
            .and_then(|t| t.as_object())
        {
            let id = tool
                .get("id")
                .and_then(|x| x.as_str())
                .unwrap_or("call")
                .to_string();
            let name = tool
                .get("function")
                .and_then(|f| f.get("name"))
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string();
            let args = tool
                .get("function")
                .and_then(|f| f.get("arguments"))
                .cloned()
                .unwrap_or_else(|| json!(""));
            events.push(ProviderEvent::ToolCall {
                id,
                name,
                arguments: args,
            });
        }
        if let Some(delta) = v
            .pointer("/choices/0/delta/content")
            .and_then(|c| c.as_str())
        {
            if !delta.is_empty() {
                events.push(ProviderEvent::TextDelta(delta.to_string()));
            }
        }
        if let Some(usage) = v.get("usage").and_then(|u| u.as_object()) {
            events.push(ProviderEvent::Done {
                usage: crate::agent::provider::ProviderUsage {
                    input_tokens: usage.get("prompt_tokens").and_then(|x| x.as_u64()),
                    output_tokens: usage.get("completion_tokens").and_then(|x| x.as_u64()),
                },
            });
        }
    }
    if events.is_empty() {
        events.push(ProviderEvent::Done {
            usage: Default::default(),
        });
    }
    Ok(events)
}

impl AgentProvider for OpenAiCompatAdapter {
    fn wire(&self) -> ProviderWire {
        ProviderWire::OpenAiCompat
    }

    fn capabilities(&self) -> ProviderCapabilities {
        ProviderCapabilities {
            streaming: true,
            tools: true,
        }
    }

    fn start(&self, request: ProviderRequest) -> Result<ProviderStream, ProviderError> {
        let events = self.start_streaming_http(request)?;
        Ok(ProviderStream::from_events(events))
    }

    fn cancel(&self) {
        self.cancelled.store(true, Ordering::Relaxed);
    }
}
