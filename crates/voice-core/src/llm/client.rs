//! Dewey: `VC.LX.EN.004.001` — streaming client for OpenAI-compatible chat completions.
//!
//! `POST {LLM_BASE_URL}/chat/completions` with `stream: true`; the
//! server-sent-event body is parsed incrementally and each
//! `choices[0].delta.content` is yielded as a token.

use std::collections::VecDeque;

use futures_util::future::BoxFuture;
use futures_util::stream::{self, BoxStream};
use futures_util::{FutureExt, StreamExt};
use serde::{Deserialize, Serialize};

/// Default `LLM_BASE_URL` (llama.cpp server on localhost).
pub const DEFAULT_LLM_BASE_URL: &str = "http://127.0.0.1:8080/v1";

/// Chat message on the OpenAI-compatible wire format.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

impl ChatMessage {
    pub fn system(content: impl Into<String>) -> Self {
        Self {
            role: "system".into(),
            content: content.into(),
        }
    }

    pub fn user(content: impl Into<String>) -> Self {
        Self {
            role: "user".into(),
            content: content.into(),
        }
    }

    pub fn assistant(content: impl Into<String>) -> Self {
        Self {
            role: "assistant".into(),
            content: content.into(),
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum LlmError {
    #[error("LLM request failed: {0}")]
    Http(#[from] reqwest::Error),
    #[error("LLM returned HTTP {status}: {body}")]
    Status { status: u16, body: String },
    #[error("LLM stream sent invalid JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("LLM stream error: {0}")]
    Stream(String),
}

/// Stream of reply tokens.
pub type TokenStream = BoxStream<'static, Result<String, LlmError>>;

/// A chat backend that streams reply tokens. Object-safe so the server can
/// swap the HTTP client for a fake in tests.
pub trait ChatBackend: Send + Sync {
    fn stream_chat(
        &self,
        messages: Vec<ChatMessage>,
    ) -> BoxFuture<'_, Result<TokenStream, LlmError>>;
}

/// Connection settings for [`LlmClient`].
#[derive(Debug, Clone, PartialEq)]
pub struct LlmConfig {
    pub base_url: String,
    pub api_key: Option<String>,
    pub model: String,
    pub temperature: Option<f32>,
}

impl Default for LlmConfig {
    fn default() -> Self {
        Self {
            base_url: DEFAULT_LLM_BASE_URL.into(),
            api_key: None,
            model: "local".into(),
            temperature: None,
        }
    }
}

/// HTTP client for `POST /chat/completions` with `stream: true`.
#[derive(Debug, Clone)]
pub struct LlmClient {
    config: LlmConfig,
    http: reqwest::Client,
}

#[derive(Serialize)]
struct ChatRequest<'a> {
    model: &'a str,
    messages: &'a [ChatMessage],
    stream: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f32>,
}

#[derive(Deserialize)]
struct ChatChunk {
    #[serde(default)]
    choices: Vec<ChunkChoice>,
}

#[derive(Deserialize)]
struct ChunkChoice {
    #[serde(default)]
    delta: ChunkDelta,
}

#[derive(Default, Deserialize)]
struct ChunkDelta {
    #[serde(default)]
    content: Option<String>,
}

impl LlmClient {
    pub fn new(config: LlmConfig) -> Self {
        Self {
            config,
            http: reqwest::Client::new(),
        }
    }

    pub fn config(&self) -> &LlmConfig {
        &self.config
    }

    fn endpoint(&self) -> String {
        format!(
            "{}/chat/completions",
            self.config.base_url.trim_end_matches('/')
        )
    }

    /// Stream assistant tokens from an OpenAI-compatible chat completions endpoint.
    pub async fn stream_chat_completions(
        &self,
        messages: &[ChatMessage],
    ) -> Result<TokenStream, LlmError> {
        let body = ChatRequest {
            model: &self.config.model,
            messages,
            stream: true,
            temperature: self.config.temperature,
        };
        let mut request = self.http.post(self.endpoint()).json(&body);
        if let Some(key) = self.config.api_key.as_deref().filter(|k| !k.is_empty()) {
            request = request.bearer_auth(key);
        }
        let response = request.send().await?;
        let status = response.status();
        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            return Err(LlmError::Status {
                status: status.as_u16(),
                body,
            });
        }
        Ok(token_stream(
            response
                .bytes_stream()
                .map(|chunk| chunk.map(|b| b.to_vec()).map_err(LlmError::Http))
                .boxed(),
        ))
    }
}

impl ChatBackend for LlmClient {
    fn stream_chat(
        &self,
        messages: Vec<ChatMessage>,
    ) -> BoxFuture<'_, Result<TokenStream, LlmError>> {
        async move { self.stream_chat_completions(&messages).await }.boxed()
    }
}

struct TokenState {
    body: BoxStream<'static, Result<Vec<u8>, LlmError>>,
    parser: SseParser,
    ready: VecDeque<Result<String, LlmError>>,
    finished: bool,
}

/// Turn a raw SSE byte stream into reply tokens. Stops at `data: [DONE]`.
pub fn token_stream(body: BoxStream<'static, Result<Vec<u8>, LlmError>>) -> TokenStream {
    let state = TokenState {
        body,
        parser: SseParser::default(),
        ready: VecDeque::new(),
        finished: false,
    };
    stream::unfold(state, |mut state| async move {
        loop {
            if let Some(item) = state.ready.pop_front() {
                return Some((item, state));
            }
            if state.finished {
                return None;
            }
            let events = match state.body.next().await {
                Some(Ok(bytes)) => state.parser.push(&bytes),
                Some(Err(e)) => {
                    state.finished = true;
                    state.ready.push_back(Err(e));
                    continue;
                }
                None => {
                    state.finished = true;
                    state.parser.finish()
                }
            };
            for event in events {
                match event {
                    SseData::Done => {
                        state.finished = true;
                        break;
                    }
                    SseData::Data(data) => match parse_delta(&data) {
                        Ok(Some(token)) => state.ready.push_back(Ok(token)),
                        Ok(None) => {}
                        Err(e) => state.ready.push_back(Err(e)),
                    },
                }
            }
        }
    })
    .boxed()
}

/// Extract `choices[0].delta.content` from one SSE `data:` payload.
pub fn parse_delta(data: &str) -> Result<Option<String>, LlmError> {
    let value: serde_json::Value = serde_json::from_str(data)?;
    if let Some(error) = value.get("error") {
        let message = error
            .get("message")
            .and_then(|m| m.as_str())
            .map(str::to_string)
            .unwrap_or_else(|| error.to_string());
        return Err(LlmError::Stream(message));
    }
    let chunk: ChatChunk = serde_json::from_value(value)?;
    Ok(chunk
        .choices
        .into_iter()
        .next()
        .and_then(|c| c.delta.content)
        .filter(|c| !c.is_empty()))
}

/// One decoded server-sent event payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SseData {
    Data(String),
    Done,
}

/// Incremental parser for `text/event-stream` bodies (byte-oriented so UTF-8
/// sequences split across network chunks are reassembled).
#[derive(Debug, Default)]
pub struct SseParser {
    line: Vec<u8>,
    data: Vec<String>,
}

impl SseParser {
    pub fn push(&mut self, bytes: &[u8]) -> Vec<SseData> {
        let mut out = Vec::new();
        for &b in bytes {
            if b == b'\n' {
                let mut line = std::mem::take(&mut self.line);
                if line.last() == Some(&b'\r') {
                    line.pop();
                }
                self.handle_line(&String::from_utf8_lossy(&line), &mut out);
            } else {
                self.line.push(b);
            }
        }
        out
    }

    /// Dispatch any event left without a terminating blank line.
    pub fn finish(&mut self) -> Vec<SseData> {
        let mut out = Vec::new();
        if !self.line.is_empty() {
            let line = std::mem::take(&mut self.line);
            self.handle_line(&String::from_utf8_lossy(&line), &mut out);
        }
        self.dispatch(&mut out);
        out
    }

    fn handle_line(&mut self, line: &str, out: &mut Vec<SseData>) {
        if line.is_empty() {
            self.dispatch(out);
            return;
        }
        if line.starts_with(':') {
            return;
        }
        let (field, value) = match line.split_once(':') {
            Some((f, v)) => (f, v.strip_prefix(' ').unwrap_or(v)),
            None => (line, ""),
        };
        if field == "data" {
            self.data.push(value.to_string());
        }
    }

    fn dispatch(&mut self, out: &mut Vec<SseData>) {
        if self.data.is_empty() {
            return;
        }
        let data = std::mem::take(&mut self.data).join("\n");
        if data.trim() == "[DONE]" {
            out.push(SseData::Done);
        } else {
            out.push(SseData::Data(data));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    fn chunk(content: &str) -> String {
        format!(
            "data: {}\n\n",
            serde_json::json!({"choices": [{"index": 0, "delta": {"content": content}}]})
        )
    }

    #[test]
    fn sse_parser_handles_split_lines_and_crlf() {
        let mut parser = SseParser::default();
        assert!(parser.push(b"data: {\"a\"").is_empty());
        assert!(parser.push(b":1}\r\n").is_empty());
        assert_eq!(
            parser.push(b"\r\n: keep-alive\n\ndata: [DONE]\n\n"),
            vec![SseData::Data("{\"a\":1}".into()), SseData::Done]
        );
    }

    #[test]
    fn sse_parser_reassembles_split_utf8() {
        let bytes = "data: é\n\n".as_bytes();
        let mut parser = SseParser::default();
        assert!(parser.push(&bytes[..7]).is_empty());
        assert_eq!(parser.push(&bytes[7..]), vec![SseData::Data("é".into())]);
    }

    #[test]
    fn parse_delta_reads_content_and_errors() {
        assert_eq!(
            parse_delta(r#"{"choices":[{"delta":{"content":"Hi"}}]}"#).unwrap(),
            Some("Hi".into())
        );
        assert_eq!(
            parse_delta(r#"{"choices":[{"delta":{"role":"assistant"}}]}"#).unwrap(),
            None
        );
        assert!(matches!(
            parse_delta(r#"{"error":{"message":"boom"}}"#),
            Err(LlmError::Stream(m)) if m == "boom"
        ));
    }

    #[tokio::test]
    async fn token_stream_stops_at_done() {
        let body = format!(
            "{}{}data: [DONE]\n\n{}",
            chunk("Hel"),
            chunk("lo"),
            chunk("ignored")
        );
        let chunks: Vec<Result<Vec<u8>, LlmError>> =
            body.as_bytes().chunks(7).map(|c| Ok(c.to_vec())).collect();
        let tokens: Vec<String> = token_stream(stream::iter(chunks).boxed())
            .map(|t| t.unwrap())
            .collect()
            .await;
        assert_eq!(tokens, vec!["Hel", "lo"]);
    }

    #[tokio::test]
    async fn streams_from_openai_compatible_server() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut request = Vec::new();
            let mut buf = [0u8; 4096];
            loop {
                let n = socket.read(&mut buf).await.unwrap();
                request.extend_from_slice(&buf[..n]);
                let text = String::from_utf8_lossy(&request);
                if let Some(head_end) = text.find("\r\n\r\n") {
                    let length = text[..head_end]
                        .lines()
                        .find_map(|l| {
                            l.to_ascii_lowercase()
                                .strip_prefix("content-length:")
                                .map(|v| v.trim().parse::<usize>().unwrap())
                        })
                        .unwrap_or(0);
                    if request.len() >= head_end + 4 + length {
                        break;
                    }
                }
            }
            let body = format!("{}{}data: [DONE]\n\n", chunk("Hi"), chunk(" there."));
            let response = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\ncontent-length: {}\r\n\r\n{}",
                body.len(),
                body
            );
            socket.write_all(response.as_bytes()).await.unwrap();
            String::from_utf8(request).unwrap()
        });

        let client = LlmClient::new(LlmConfig {
            base_url: format!("http://{addr}/v1/"),
            api_key: Some("secret".into()),
            model: "test-model".into(),
            temperature: None,
        });
        let tokens: Vec<String> = client
            .stream_chat(vec![ChatMessage::user("hello")])
            .await
            .unwrap()
            .map(|t| t.unwrap())
            .collect()
            .await;
        assert_eq!(tokens, vec!["Hi", " there."]);

        let request = server.await.unwrap();
        assert!(request.starts_with("POST /v1/chat/completions "));
        assert!(request
            .to_ascii_lowercase()
            .contains("authorization: bearer secret"));
        assert!(request.contains(r#""stream":true"#));
        assert!(request.contains(r#""model":"test-model""#));
    }

    #[tokio::test]
    async fn surfaces_http_errors() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut buf = [0u8; 4096];
            let _ = socket.read(&mut buf).await;
            socket
                .write_all(b"HTTP/1.1 503 Service Unavailable\r\ncontent-length: 4\r\n\r\nbusy")
                .await
                .unwrap();
        });
        let client = LlmClient::new(LlmConfig {
            base_url: format!("http://{addr}/v1"),
            ..LlmConfig::default()
        });
        match client.stream_chat(vec![ChatMessage::user("x")]).await {
            Err(LlmError::Status { status, body }) => {
                assert_eq!(status, 503);
                assert_eq!(body, "busy");
            }
            Err(other) => panic!("unexpected error {other}"),
            Ok(_) => panic!("expected an error"),
        }
    }
}
