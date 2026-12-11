//! Reply pipeline: LLM (`VC.LX.EN.004.001`) → sentence splitter
//! (`VC.LX.EN.004.002`) → TTS (`VC.LX.SP.003.001`) → 24 kHz PCM16 frames.
//!
//! The LLM stream and TTS run concurrently: each sentence goes to TTS the
//! moment the splitter completes it, while the LLM keeps streaming. The whole
//! reply runs under one [`CancellationToken`] (`VC.LX.EN.005.002`): cancelling
//! it drops the LLM request, the TTS call, and any audio not yet sent.

use std::sync::Arc;
use std::time::Duration;

use futures_util::StreamExt;
use tokio::sync::mpsc;
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;

use crate::voice::core::audio::framing::OutputFramer;
use crate::voice::core::audio::{samples_for_ms, CLIENT_SAMPLE_RATE};
use crate::voice::core::llm::client::{ChatBackend, ChatMessage, StreamEvent};
use crate::voice::core::llm::splitter::SentenceSplitter;
use crate::voice::core::tts::TtsEngine;
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResponseConfig {
    /// Synthesize audio; when false only text deltas are produced.
    pub audio: bool,
    /// Engine-specific voice override.
    pub voice: Option<String>,
    /// Output frame duration (20–40 ms).
    pub frame_ms: u32,
    /// Pace audio to real time, allowing this much lead. `None` sends as fast
    /// as TTS produces it. Pacing keeps unsent audio on the server, so a
    /// barge-in can drop it instead of the client having to.
    pub pace_lead_ms: Option<u32>,
}

impl Default for ResponseConfig {
    fn default() -> Self {
        Self {
            audio: true,
            voice: None,
            frame_ms: 20,
            pace_lead_ms: Some(500),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResponseStatus {
    Completed,
    Cancelled,
    Failed,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ResponseEvent {
    /// A streamed LLM token (also the audio transcript delta).
    TextDelta(String),
    /// Tool-call JSON arguments streamed to the client (Realtime protocol).
    FunctionCallArgumentsDelta {
        call_id: String,
        name: String,
        delta: String,
    },
    /// Completed tool call waiting for `function_call_output` from the client.
    FunctionCallDone {
        call_id: String,
        name: String,
        arguments: String,
    },
    /// One PCM16 24 kHz frame.
    Audio(Vec<u8>),
    /// Non-fatal or fatal error detail; `Done` follows.
    Error(String),
    /// Always the last event.
    Done {
        text: String,
        status: ResponseStatus,
    },
}

struct Pacer {
    lead: Option<Duration>,
    start: Option<Instant>,
    sent: Duration,
}

impl Pacer {
    fn new(lead_ms: Option<u32>) -> Self {
        Self {
            lead: lead_ms.map(|ms| Duration::from_millis(u64::from(ms))),
            start: None,
            sent: Duration::ZERO,
        }
    }

    async fn wait(&mut self, frame: Duration) {
        if let Some(lead) = self.lead {
            let start = *self.start.get_or_insert_with(Instant::now);
            let ahead = self.sent.saturating_sub(start.elapsed());
            if ahead > lead {
                tokio::time::sleep(ahead - lead).await;
            }
        }
        self.sent += frame;
    }
}

/// Run one reply to completion or cancellation, streaming events to `events`.
pub async fn run_response(
    llm: Arc<dyn ChatBackend>,
    tts: Arc<dyn TtsEngine>,
    messages: Vec<ChatMessage>,
    tools: Option<Vec<Value>>,
    config: ResponseConfig,
    cancel: CancellationToken,
    events: mpsc::Sender<ResponseEvent>,
) {
    let mut text = String::new();
    let outcome = tokio::select! {
        biased;
        _ = cancel.cancelled() => Err(None),
        result = pipeline(&llm, &tts, messages, tools, &config, &events, &mut text) => {
            result.map_err(Some)
        }
    };
    let status = match outcome {
        Ok(()) => ResponseStatus::Completed,
        Err(None) => ResponseStatus::Cancelled,
        Err(Some(message)) => {
            let _ = events.send(ResponseEvent::Error(message)).await;
            ResponseStatus::Failed
        }
    };
    let _ = events.send(ResponseEvent::Done { text, status }).await;
}

async fn pipeline(
    llm: &Arc<dyn ChatBackend>,
    tts: &Arc<dyn TtsEngine>,
    messages: Vec<ChatMessage>,
    tools: Option<Vec<Value>>,
    config: &ResponseConfig,
    events: &mpsc::Sender<ResponseEvent>,
    text: &mut String,
) -> Result<(), String> {
    let (sentence_tx, mut sentence_rx) = mpsc::channel::<String>(32);

    let llm_part = async {
        let sentence_tx = sentence_tx;
        let mut stream = llm
            .stream(messages, tools)
            .await
            .map_err(|e| e.to_string())?;
        let mut splitter = SentenceSplitter::new();
        while let Some(item) = stream.next().await {
            let item = item.map_err(|e| e.to_string())?;
            match item {
                StreamEvent::Token(token) => {
                    text.push_str(&token);
                    let sentences = splitter.push(&token);
                    let _ = events.send(ResponseEvent::TextDelta(token)).await;
                    if config.audio {
                        for sentence in sentences {
                            let _ = sentence_tx.send(sentence).await;
                        }
                    }
                }
                StreamEvent::ToolCall {
                    call_id,
                    name,
                    arguments,
                } => {
                    if !arguments.is_empty() {
                        let _ = events
                            .send(ResponseEvent::FunctionCallArgumentsDelta {
                                call_id: call_id.clone(),
                                name: name.clone(),
                                delta: arguments.clone(),
                            })
                            .await;
                    }
                    let _ = events
                        .send(ResponseEvent::FunctionCallDone {
                            call_id,
                            name,
                            arguments,
                        })
                        .await;
                }
            }
        }
        if config.audio {
            if let Some(rest) = splitter.finish() {
                let _ = sentence_tx.send(rest).await;
            }
        }
        Ok::<(), String>(())
    };

    let tts_part = async {
        if !config.audio {
            return Ok::<(), String>(());
        }
        let mut framer =
            OutputFramer::new(CLIENT_SAMPLE_RATE, config.frame_ms).map_err(|e| e.to_string())?;
        let frame_duration = Duration::from_millis(u64::from(config.frame_ms));
        debug_assert_eq!(
            framer.frame_samples(),
            samples_for_ms(config.frame_ms, CLIENT_SAMPLE_RATE)
        );
        let mut pacer = Pacer::new(config.pace_lead_ms);
        while let Some(sentence) = sentence_rx.recv().await {
            let started = Instant::now();
            let audio = tts
                .synthesize(&sentence, config.voice.as_deref())
                .await
                .map_err(|e| format!("{} TTS: {e}", tts.name()))?;
            tracing::debug!(
                engine = tts.name(),
                chars = sentence.len(),
                elapsed_ms = started.elapsed().as_millis() as u64,
                "sentence synthesized"
            );
            let samples = audio
                .resampled_to(CLIENT_SAMPLE_RATE)
                .map_err(|e| e.to_string())?;
            for frame in framer.push(&samples) {
                pacer.wait(frame_duration).await;
                if events.send(ResponseEvent::Audio(frame)).await.is_err() {
                    return Ok(());
                }
            }
        }
        if let Some(frame) = framer.flush() {
            pacer.wait(frame_duration).await;
            let _ = events.send(ResponseEvent::Audio(frame)).await;
        }
        Ok(())
    };

    let (llm_result, tts_result) = tokio::join!(llm_part, tts_part);
    llm_result.and(tts_result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::voice::core::llm::client::{LlmError, StreamEvent};
    use crate::voice::core::tts::{TtsAudio, TtsError};
    use futures_util::future::BoxFuture;
    use futures_util::stream::BoxStream;
    use futures_util::{stream, FutureExt};
    use std::sync::Mutex;

    struct ScriptedLlm {
        events: Vec<StreamEvent>,
        delay: Duration,
    }

    impl ChatBackend for ScriptedLlm {
        fn stream(
            &self,
            _messages: Vec<ChatMessage>,
            _tools: Option<Vec<Value>>,
        ) -> BoxFuture<'_, Result<BoxStream<'static, Result<StreamEvent, LlmError>>, LlmError>>
        {
            let events = self.events.clone();
            let delay = self.delay;
            async move {
                let stream = stream::iter(events).then(move |event| async move {
                    tokio::time::sleep(delay).await;
                    Ok(event)
                });
                Ok(stream.boxed())
            }
            .boxed()
        }
    }

    /// 100 ms of audio per sentence at 16 kHz; records what it was asked to say.
    struct RecordingTts {
        spoken: Mutex<Vec<String>>,
        delay: Duration,
    }

    impl TtsEngine for RecordingTts {
        fn name(&self) -> &'static str {
            "recording"
        }

        fn synthesize<'a>(
            &'a self,
            text: &'a str,
            _voice: Option<&'a str>,
        ) -> BoxFuture<'a, Result<TtsAudio, TtsError>> {
            async move {
                tokio::time::sleep(self.delay).await;
                self.spoken.lock().unwrap().push(text.to_string());
                Ok(TtsAudio {
                    samples: vec![0.1; 1600],
                    sample_rate: 16_000,
                })
            }
            .boxed()
        }
    }

    fn tts(delay_ms: u64) -> Arc<RecordingTts> {
        Arc::new(RecordingTts {
            spoken: Mutex::new(Vec::new()),
            delay: Duration::from_millis(delay_ms),
        })
    }

    async fn collect(mut rx: mpsc::Receiver<ResponseEvent>) -> Vec<ResponseEvent> {
        let mut out = Vec::new();
        while let Some(event) = rx.recv().await {
            let done = matches!(event, ResponseEvent::Done { .. });
            out.push(event);
            if done {
                break;
            }
        }
        out
    }

    #[tokio::test]
    async fn streams_text_and_sentence_audio() {
        let llm = Arc::new(ScriptedLlm {
            events: vec![
                StreamEvent::Token("Hello".into()),
                StreamEvent::Token(" there.".into()),
                StreamEvent::Token(" How are".into()),
                StreamEvent::Token(" you?".into()),
            ],
            delay: Duration::ZERO,
        });
        let tts = tts(0);
        let (tx, rx) = mpsc::channel(256);
        let config = ResponseConfig {
            pace_lead_ms: None,
            ..ResponseConfig::default()
        };
        run_response(
            llm,
            tts.clone(),
            vec![],
            None,
            config,
            CancellationToken::new(),
            tx,
        )
        .await;
        let events = collect(rx).await;

        assert_eq!(
            *tts.spoken.lock().unwrap(),
            vec!["Hello there.", "How are you?"]
        );
        let frames: Vec<&Vec<u8>> = events
            .iter()
            .filter_map(|e| match e {
                ResponseEvent::Audio(f) => Some(f),
                _ => None,
            })
            .collect();
        // 2 × 100 ms at 24 kHz = 4800 samples = 10 frames of 20 ms (480 samples).
        assert_eq!(frames.len(), 10);
        assert!(frames.iter().all(|f| f.len() == 960));
        assert_eq!(
            events.last(),
            Some(&ResponseEvent::Done {
                text: "Hello there. How are you?".into(),
                status: ResponseStatus::Completed
            })
        );
    }

    #[tokio::test]
    async fn first_sentence_is_spoken_before_llm_finishes() {
        let llm = Arc::new(ScriptedLlm {
            events: vec![
                StreamEvent::Token("One.".into()),
                StreamEvent::Token(" Two".into()),
                StreamEvent::Token(" three".into()),
                StreamEvent::Token(" four".into()),
                StreamEvent::Token(" five.".into()),
            ],
            delay: Duration::from_millis(40),
        });
        let tts = tts(0);
        let (tx, mut rx) = mpsc::channel(256);
        let config = ResponseConfig {
            pace_lead_ms: None,
            ..ResponseConfig::default()
        };
        let handle = tokio::spawn(run_response(
            llm,
            tts,
            vec![],
            None,
            config,
            CancellationToken::new(),
            tx,
        ));
        let mut deltas_before_audio = 0;
        while let Some(event) = rx.recv().await {
            match event {
                ResponseEvent::TextDelta(_) => deltas_before_audio += 1,
                ResponseEvent::Audio(_) => break,
                other => panic!("unexpected {other:?}"),
            }
        }
        assert!(deltas_before_audio < 5, "audio waited for the whole reply");
        handle.await.unwrap();
    }

    #[tokio::test]
    async fn cancellation_stops_llm_and_tts() {
        let llm = Arc::new(ScriptedLlm {
            events: vec![
                StreamEvent::Token("A.".into()),
                StreamEvent::Token(" B.".into()),
                StreamEvent::Token(" C.".into()),
                StreamEvent::Token(" D.".into()),
                StreamEvent::Token(" E.".into()),
            ],
            delay: Duration::from_millis(50),
        });
        let tts = tts(10);
        let (tx, rx) = mpsc::channel(256);
        let cancel = CancellationToken::new();
        let handle = tokio::spawn(run_response(
            llm,
            tts.clone(),
            vec![],
            None,
            ResponseConfig::default(),
            cancel.clone(),
            tx,
        ));
        tokio::time::sleep(Duration::from_millis(80)).await;
        cancel.cancel();
        tokio::time::timeout(Duration::from_secs(1), handle)
            .await
            .expect("response task exits promptly")
            .unwrap();
        let events = collect(rx).await;
        match events.last() {
            Some(ResponseEvent::Done { status, text }) => {
                assert_eq!(*status, ResponseStatus::Cancelled);
                assert!(text.len() < "A. B. C. D. E.".len());
            }
            other => panic!("expected Done, got {other:?}"),
        }
        assert!(tts.spoken.lock().unwrap().len() < 5);
    }

    #[tokio::test]
    async fn text_only_mode_skips_tts() {
        let llm = Arc::new(ScriptedLlm {
            events: vec![StreamEvent::Token("Hi.".into())],
            delay: Duration::ZERO,
        });
        let tts = tts(0);
        let (tx, rx) = mpsc::channel(16);
        let config = ResponseConfig {
            audio: false,
            ..ResponseConfig::default()
        };
        run_response(
            llm,
            tts.clone(),
            vec![],
            None,
            config,
            CancellationToken::new(),
            tx,
        )
        .await;
        let events = collect(rx).await;
        assert!(tts.spoken.lock().unwrap().is_empty());
        assert!(events.iter().all(|e| !matches!(e, ResponseEvent::Audio(_))));
    }

    #[tokio::test]
    async fn llm_failure_reports_error_then_done() {
        struct Failing;
        impl ChatBackend for Failing {
            fn stream(
                &self,
                _m: Vec<ChatMessage>,
                _tools: Option<Vec<Value>>,
            ) -> BoxFuture<'_, Result<BoxStream<'static, Result<StreamEvent, LlmError>>, LlmError>>
            {
                async { Err(LlmError::Stream("down".into())) }.boxed()
            }
        }
        let (tx, rx) = mpsc::channel(16);
        run_response(
            Arc::new(Failing),
            tts(0),
            vec![],
            None,
            ResponseConfig::default(),
            CancellationToken::new(),
            tx,
        )
        .await;
        let events = collect(rx).await;
        assert!(matches!(&events[0], ResponseEvent::Error(m) if m.contains("down")));
        assert!(matches!(
            events.last(),
            Some(ResponseEvent::Done {
                status: ResponseStatus::Failed,
                ..
            })
        ));
    }

    #[tokio::test]
    async fn pacing_limits_lead() {
        let mut pacer = Pacer::new(Some(100));
        let start = Instant::now();
        for _ in 0..10 {
            pacer.wait(Duration::from_millis(20)).await;
        }
        // 200 ms of audio with 100 ms lead: the 10th frame waits until t ≈ 80 ms.
        let elapsed = start.elapsed();
        assert!(
            elapsed >= Duration::from_millis(75) && elapsed < Duration::from_millis(400),
            "{elapsed:?}"
        );
    }
}
