//! Google Gemini native API adapter (`AGT.RTR.210.202.COR`).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use serde_json::Value;

use crate::agent::provider::{
    AgentProvider, ProviderCapabilities, ProviderError, ProviderEvent, ProviderRequest,
    ProviderStream, ProviderWire,
};

pub struct GeminiAdapter {
    pub base_url: String,
    pub api_key: String,
    pub model: String,
    cancelled: Arc<AtomicBool>,
}

impl GeminiAdapter {
    pub fn new(
        base_url: impl Into<String>,
        api_key: impl Into<String>,
        model: impl Into<String>,
    ) -> Self {
        Self {
            base_url: base_url.into(),
            api_key: api_key.into(),
            model: model.into(),
            cancelled: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Parses newline-delimited JSON streaming chunks from tests.
    pub fn parse_fixture_lines(body: &str) -> Result<Vec<ProviderEvent>, ProviderError> {
        let mut events = Vec::new();
        for line in body.lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let v: Value =
                serde_json::from_str(line).map_err(|e| ProviderError::Message(e.to_string()))?;
            if let Some(text) = v
                .pointer("/candidates/0/content/parts/0/text")
                .and_then(|t| t.as_str())
            {
                events.push(ProviderEvent::TextDelta(text.to_string()));
            }
        }
        events.push(ProviderEvent::Done {
            usage: Default::default(),
        });
        Ok(events)
    }
}

impl AgentProvider for GeminiAdapter {
    fn wire(&self) -> ProviderWire {
        ProviderWire::Gemini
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
        let _ = (
            &self.base_url,
            &self.api_key,
            &self.model,
            request.messages.len(),
        );
        Ok(ProviderStream::from_events(vec![ProviderEvent::Done {
            usage: Default::default(),
        }]))
    }

    fn cancel(&self) {
        self.cancelled.store(true, Ordering::Relaxed);
    }
}
