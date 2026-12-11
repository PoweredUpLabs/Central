//! Central Talk voice UI bridge and session control (mic optional).

use std::sync::{Arc, Mutex};

use slint::ComponentHandle;

use crate::agt_ui::{AgtBridge, AgtCentralTalkHost, AgtWorkspaceHost};
use crate::voice::app::audio_focus::{AudioFocus, ConversationId};
use crate::voice::app::grantees::VoiceGrantees;
use crate::voice::app::hotkey::PttAction;
use crate::voice::app::pcm_buffer::ListenPcmBuffer;
use crate::voice::app::turn_loop::{TurnLoop, TurnLoopConfig, TurnPhase, TurnResult};

/// STUB(#140): persist turns as Conversation messages in the vault.
pub trait ConversationTurnSink: Send + Sync {
    fn record_turn(&self, user: &str, assistant: &str, conversation_id: &str);
}

#[derive(Default)]
pub struct StubConversationSink;

impl ConversationTurnSink for StubConversationSink {
    fn record_turn(&self, user: &str, assistant: &str, conversation_id: &str) {
        tracing::debug!(
            conversation_id,
            user,
            assistant,
            "STUB(#140): voice turn not persisted to Conversation yet"
        );
    }
}

#[derive(Debug, Clone)]
pub struct CentralTalkVoiceConfig {
    pub conversation_id: String,
    pub stop_phrase: String,
    pub mode: String,
}

impl Default for CentralTalkVoiceConfig {
    fn default() -> Self {
        Self {
            conversation_id: "central-talk-default".into(),
            stop_phrase: "stop".into(),
            mode: "push-to-talk".into(),
        }
    }
}

#[derive(Default)]
struct Inner {
    phase: TurnPhase,
    muted: bool,
    ptt_active: bool,
    background: bool,
    status_line: String,
    conversation_id: String,
    stop_phrase: String,
    mode: String,
}

pub struct CentralTalkVoiceController {
    inner: Mutex<Inner>,
    focus: AudioFocus,
    sink: Mutex<Arc<dyn ConversationTurnSink>>,
    listen_pcm: ListenPcmBuffer,
}

impl CentralTalkVoiceController {
    pub fn new(config: CentralTalkVoiceConfig, sink: Arc<dyn ConversationTurnSink>) -> Self {
        Self {
            inner: Mutex::new(Inner {
                conversation_id: config.conversation_id,
                stop_phrase: config.stop_phrase,
                mode: config.mode,
                ..Inner::default()
            }),
            focus: AudioFocus::new(),
            sink: Mutex::new(sink),
            listen_pcm: ListenPcmBuffer::new(),
        }
    }

    pub fn set_sink(&self, sink: Arc<dyn ConversationTurnSink>) {
        *self.sink.lock().expect("voice sink") = sink;
    }

    pub fn listen_pcm(&self) -> ListenPcmBuffer {
        self.listen_pcm.clone()
    }

    pub fn conversation_id(&self) -> String {
        self.inner.lock().expect("voice").conversation_id.clone()
    }

    pub fn is_background(&self) -> bool {
        self.inner.lock().expect("voice").background
    }

    pub fn apply_error(&self, message: &str) {
        let mut g = self.inner.lock().expect("voice");
        g.phase = TurnPhase::Idle;
        g.status_line = message.to_string();
        g.ptt_active = false;
    }

    pub fn complete_turn(&self, turn: &TurnResult) {
        let conversation_id = self.inner.lock().expect("voice").conversation_id.clone();
        self.sink.lock().expect("voice sink").record_turn(
            &turn.user_text,
            &turn.assistant_text,
            &conversation_id,
        );
        let mut g = self.inner.lock().expect("voice");
        g.phase = TurnPhase::Idle;
        g.ptt_active = false;
        g.status_line.clear();
        if let Some(reason) = &turn.tts_skipped_reason {
            if !reason.is_empty() {
                g.status_line = reason.clone();
            }
        }
    }

    pub fn reload_config(&self, stop_phrase: String, mode: String) {
        let mut g = self.inner.lock().expect("voice");
        g.stop_phrase = stop_phrase;
        g.mode = mode;
    }

    pub fn default_shared() -> Arc<Self> {
        Arc::new(Self::new(
            CentralTalkVoiceConfig::default(),
            Arc::new(StubConversationSink),
        ))
    }

    pub fn apply_to(&self, bridge: &AgtBridge) {
        let g = self.inner.lock().expect("voice");
        let state = match g.phase {
            TurnPhase::Idle => "idle",
            TurnPhase::Listening => "listening",
            TurnPhase::Thinking => "thinking",
            TurnPhase::Speaking => "speaking",
        };
        bridge.set_voice_state(state.into());
        bridge.set_voice_muted(g.muted);
        bridge.set_voice_background(g.background);
        bridge.set_voice_mode(g.mode.clone().into());
        let focus_id = ConversationId(g.conversation_id.clone());
        if self.focus.holds_focus(&focus_id) {
            bridge.set_voice_focus_label("Audio on".into());
        } else {
            bridge.set_voice_focus_label("Silent (background)".into());
        }
        bridge.set_voice_status_line(g.status_line.clone().into());
        bridge.set_voice_bar_value(
            format!(
                "state:{state}|mode:{}|muted:{}|background:{}",
                g.mode, g.muted, g.background
            )
            .into(),
        );
    }

    pub fn take_audio_focus(&self) {
        let id = self.inner.lock().expect("voice").conversation_id.clone();
        self.focus.focus(ConversationId(id));
        let mut g = self.inner.lock().expect("voice");
        g.background = false;
    }

    pub fn set_background(&self, background: bool) {
        self.inner.lock().expect("voice").background = background;
    }

    pub fn on_ptt(&self, action: PttAction) {
        let mut g = self.inner.lock().expect("voice");
        if g.muted {
            return;
        }
        let mut run_live_turn = false;
        match action {
            PttAction::Press if g.mode.as_str() == "push-to-talk" => {
                drop(g);
                self.listen_pcm.clear();
                let mut g = self.inner.lock().expect("voice");
                g.ptt_active = true;
                g.phase = TurnPhase::Listening;
                g.status_line = "Listening…".into();
            }
            PttAction::Release if g.ptt_active => {
                g.ptt_active = false;
                g.phase = TurnPhase::Thinking;
                g.status_line = "Thinking…".into();
                run_live_turn = true;
            }
            _ => {}
        }
        if run_live_turn
            && crate::voice::app::host_ctx::plugin_host().is_some()
            && tokio::runtime::Handle::try_current().is_ok()
        {
            let ctrl = voice_controller();
            crate::voice::app::live_turn::spawn_live_turn_on_ptt_release(
                ctrl,
                self.focus.clone(),
                self.listen_pcm.clone(),
            );
        }
    }

    pub fn toggle_mute(&self) {
        let mut g = self.inner.lock().expect("voice");
        g.muted = !g.muted;
        if g.muted {
            g.phase = TurnPhase::Idle;
            g.status_line = "Muted".into();
        } else {
            g.status_line.clear();
        }
    }

    pub fn stop(&self) {
        let mut g = self.inner.lock().expect("voice");
        g.ptt_active = false;
        g.phase = TurnPhase::Idle;
        g.status_line = "Stopped".into();
    }

    pub fn interrupt(&self) {
        let mut g = self.inner.lock().expect("voice");
        g.phase = TurnPhase::Listening;
        g.status_line = "Listening…".into();
    }

    pub fn toggle_hands_free_listen(&self) {
        if self.inner.lock().expect("voice").mode.as_str() == "hands-free" {
            let mut g = self.inner.lock().expect("voice");
            g.phase = TurnPhase::Listening;
            g.status_line = "Hands-free listening".into();
        }
    }

    pub fn grantees(&self) -> VoiceGrantees {
        crate::voice::app::host_ctx::with_ai_host(|host| {
            VoiceGrantees::from_host(host).unwrap_or(VoiceGrantees::all_enabled())
        })
        .unwrap_or(VoiceGrantees::all_enabled())
    }

    pub fn record_mock_turn(&self, user: &str, assistant: &str) {
        let id = self.inner.lock().expect("voice").conversation_id.clone();
        self.sink
            .lock()
            .expect("voice sink")
            .record_turn(user, assistant, &id);
        let mut g = self.inner.lock().expect("voice");
        g.phase = TurnPhase::Idle;
        g.status_line.clear();
    }

    pub fn turn_loop(&self) -> TurnLoop {
        let g = self.inner.lock().expect("voice");
        TurnLoop::new(TurnLoopConfig {
            stop_phrase: g.stop_phrase.clone(),
            ..TurnLoopConfig::default()
        })
    }
}

thread_local! {
    static VOICE: std::cell::RefCell<Option<Arc<CentralTalkVoiceController>>> =
        const { std::cell::RefCell::new(None) };
}

pub fn voice_controller() -> Arc<CentralTalkVoiceController> {
    VOICE.with(|slot| {
        if slot.borrow().is_none() {
            *slot.borrow_mut() = Some(CentralTalkVoiceController::default_shared());
        }
        slot.borrow().clone().expect("voice controller")
    })
}

pub fn wire_central_talk_voice_bridge(window: &AgtWorkspaceHost) {
    wire_central_talk_voice_bridge_generic(window);
}

pub fn wire_central_talk_voice_bridge_host(window: &AgtCentralTalkHost) {
    wire_central_talk_voice_bridge_generic(window);
}

fn wire_central_talk_voice_bridge_generic<W>(window: &W)
where
    W: ComponentHandle + 'static,
    for<'a> AgtBridge<'a>: slint::Global<'a, W>,
{
    let bridge = window.global::<AgtBridge>();
    let ctrl = voice_controller();
    ctrl.take_audio_focus();
    ctrl.apply_to(&bridge);

    let ctrl_mute = ctrl.clone();
    let weak = window.as_weak();
    bridge.on_voice_mute_toggle(move || {
        if let Some(w) = weak.upgrade() {
            let b = w.global::<AgtBridge>();
            ctrl_mute.toggle_mute();
            ctrl_mute.apply_to(&b);
        }
    });

    let ctrl_stop = ctrl.clone();
    let weak = window.as_weak();
    bridge.on_voice_stop(move || {
        if let Some(w) = weak.upgrade() {
            let b = w.global::<AgtBridge>();
            ctrl_stop.stop();
            ctrl_stop.apply_to(&b);
        }
    });

    let ctrl_int = ctrl.clone();
    let weak = window.as_weak();
    bridge.on_voice_interrupt(move || {
        if let Some(w) = weak.upgrade() {
            let b = w.global::<AgtBridge>();
            ctrl_int.interrupt();
            ctrl_int.apply_to(&b);
        }
    });

    let ctrl_ptt = ctrl.clone();
    let weak = window.as_weak();
    bridge.on_voice_ptt_pressed(move || {
        if let Some(w) = weak.upgrade() {
            let b = w.global::<AgtBridge>();
            ctrl_ptt.on_ptt(PttAction::Press);
            ctrl_ptt.apply_to(&b);
        }
    });

    let ctrl_ptt = ctrl.clone();
    let weak = window.as_weak();
    bridge.on_voice_ptt_released(move || {
        if let Some(w) = weak.upgrade() {
            let b = w.global::<AgtBridge>();
            ctrl_ptt.on_ptt(PttAction::Release);
            ctrl_ptt.apply_to(&b);
        }
    });
}
