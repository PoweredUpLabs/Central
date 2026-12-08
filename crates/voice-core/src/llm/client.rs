//! Dewey: `VC.LX.EN.004.001` — streaming client for OpenAI-compatible chat completions.

use futures_util::stream::Empty;
use serde::{Deserialize, Serialize};

/// Chat message on the OpenAI-compatible wire format.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

/// Error from the streaming LLM client. Scaffolding only.
#[derive(Debug, thiserror::Error)]
pub enum LlmError {
    #[error("llm stub: {0}")]
    Stub(&'static str),
}

/// HTTP client for `POST /chat/completions` with `stream: true`.
#[derive(Debug, Clone)]
pub struct LlmClient {
    pub base_url: String,
    pub api_key: Option<String>,
    pub model: String,
}

impl LlmClient {
    /// Stream assistant tokens from an OpenAI-compatible chat completions endpoint.
    pub async fn stream_chat_completions(
        &self,
        _messages: &[ChatMessage],
    ) -> Result<Empty<Result<String, LlmError>>, LlmError> {
        todo!("reqwest streaming OpenAI-compatible chat completions")
    }
}
