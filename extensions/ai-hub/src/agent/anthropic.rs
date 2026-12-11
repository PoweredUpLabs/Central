//! Anthropic Messages API adapter (`AGT.RTR.210.202.COR`).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use serde_json::{json, Value};

use crate::agent::provider::{
    AgentProvider, ProviderCapabilities, ProviderError, ProviderEvent, ProviderRequest,
    ProviderStream, ProviderWire,
};
use crate::agent::sse::parse_sse_data_lines;

pub struct AnthropicAdapter {
    pub base_url: String,
    pub api_key: String,
    pub model: String,
    cancelled: Arc<AtomicBool>,
}

impl AnthropicAdapter {
    pub fn new(base_url: impl Into<String>, api_key: impl Into<String>, model: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into(),
            api_key: api_key.into(),
            model: model.into(),
            cancelled: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn parse_fixture_sse(body: &str) -> Result<Vec<ProviderEvent>, ProviderError> {
        parse_anthropic_sse(body)
    }
}

fn messages_url(base: &str) -> String {
    let base = base.trim_end_matches('/');
    format!("{base}/v1/messages")
}

fn parse_anthropic_sse(body: &str) -> Result<Vec<ProviderEvent>, ProviderError> {
    let mut events = Vec::new();
    for data in parse_sse_data_lines(body) {
        let v: Value =
            serde_json::from_str(&data).map_err(|e| ProviderError::Message(e.to_string()))?;
        match v.get("type").and_then(|t| t.as_str()) {
            Some("content_block_delta") => {
                if let Some(text) = v
                    .pointer("/delta/text")
                    .and_then(|t| t.as_str())
                {
                    events.push(ProviderEvent::TextDelta(text.to_string()));
                }
            }
            Some("message_delta") => {
                if let Some(usage) = v.get("usage").and_then(|u| u.as_object()) {
                    events.push(ProviderEvent::Done {
                        usage: crate::agent::provider::ProviderUsage {
                            input_tokens: usage.get("input_tokens").and_then(|x| x.as_u64()),
                            output_tokens: usage.get("output_tokens").and_then(|x| x.as_u64()),
                        },
                    });
                }
            }
            Some("content_block_start") => {
                if v.pointer("/content_block/type").and_then(|t| t.as_str()) == Some("tool_use") {
                    let id = v
                        .pointer("/content_block/id")
                        .and_then(|x| x.as_str())
                        .unwrap_or("tool")
                        .to_string();
                    let name = v
                        .pointer("/content_block/name")
                        .and_then(|x| x.as_str())
                        .unwrap_or("")
                        .to_string();
                    events.push(ProviderEvent::ToolCall {
                        id,
                        name,
                        arguments: json!({}),
                    });
                }
            }
            _ => {}
        }
    }
    if !events.iter().any(|e| matches!(e, ProviderEvent::Done { .. })) {
        events.push(ProviderEvent::Done {
            usage: Default::default(),
        });
    }
    Ok(events)
}

impl AgentProvider for AnthropicAdapter {
    fn wire(&self) -> ProviderWire {
        ProviderWire::Anthropic
    }

    fn capabilities(&self) -> ProviderCapabilities {
        ProviderCapabilities {
            streaming: true,
            tools: true,
        }
    }

    fn start(&self, request: ProviderRequest) -> Result<ProviderStream, ProviderError> {
        if self.cancelled.load(Ordering::Relaxed) {
            return Ok(ProviderStream::from_events(vec![ProviderEvent::Cancelled]));
        }
        let _ = messages_url(&self.base_url);
        let _ = (
            &self.api_key,
            &self.model,
            request.messages.len(),
        );
        // MVP: HTTP streaming wiring follows in post-0.1.0; fixture parsing is tested offline.
        Ok(ProviderStream::from_events(vec![ProviderEvent::Done {
            usage: Default::default(),
        }]))
    }

    fn cancel(&self) {
        self.cancelled.store(true, Ordering::Relaxed);
    }
}