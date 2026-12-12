//! AI plugin shell contributions (Pepper top bar, status, channel pin, settings).

use std::sync::Mutex;

use central_plugin_sdk::{
    ChannelPinItem, ChannelRail, Command, CommandOutcome, Commands, EventKind, FieldKind, Host,
    NodeKind, PanelEvent, PanelView, Panels, PluginError, Seam, SettingField, SettingValue,
    Settings, SettingsPage, StatusBar, StatusItem, Topbar, TopbarLauncher,
};

use crate::agt_ui;
use crate::assistant::{AssistantModelChoice, AI_ENABLED, MODEL_CHOICE_KEY};

pub const CMD_PEPPER: &str = "pepper";
pub const CMD_CENTRAL_TALK_TOGGLE: &str = "central_talk.toggle";
pub const CMD_CENTRAL_TALK_OPEN: &str = "central_talk.open";
pub const CMD_VOICE_PTT_TOGGLE: &str = "voice.ptt_toggle";
pub const TOPBAR_ASK: &str = "SHL.TOP.150.201.DSK";
pub const STATUS_PEPPER: &str = "SHL.TOP.150.101.DSK";
pub const PIN_HQ: &str = "SHL.CHN.120.201.DSK";
pub const PANEL_HQ: &str = "agt.hq";
pub const PANEL_CENTRAL_TALK: &str = "agt.central_talk";
pub const SETTINGS_AI: &str = "ai.settings";
pub const GATE_210_207: &str = "AGT.CMD.210.207.DSK";

#[derive(Default)]
pub struct AiChrome {
    state: Mutex<ChromeState>,
}

#[derive(Default)]
struct ChromeState {
    central_talk_open: bool,
    active_pin: String,
}

impl AiChrome {
    fn ai_on(&self, host: &dyn Host) -> bool {
        matches!(host.setting(AI_ENABLED), Some(SettingValue::Bool(true)))
    }

    pub fn central_talk_open(&self) -> bool {
        self.state.lock().expect("ai chrome").central_talk_open
    }

    fn set_central_talk_open(&self, open: bool) {
        self.state.lock().expect("ai chrome").central_talk_open = open;
        agt_ui::set_central_talk_drawer_open(open);
    }

    fn refresh_ai_surfaces(&self, host: &dyn Host) {
        host.refresh(Seam::Topbar);
        host.refresh(Seam::ChannelRail);
        host.refresh(Seam::StatusBar);
        host.refresh(Seam::Settings(SETTINGS_AI.into()));
    }
}

impl Topbar for AiChrome {
    fn launchers(&self, host: &dyn Host) -> Vec<TopbarLauncher> {
        if !self.ai_on(host) {
            return Vec::new();
        }
        vec![TopbarLauncher::new(
            TOPBAR_ASK,
            "Ask Pepper",
            "sparkle",
            TOPBAR_ASK,
            CMD_CENTRAL_TALK_TOGGLE,
        )
        .shortcut("Ctrl+J")
        .toggle(self.central_talk_open())]
    }
}

impl ChannelRail for AiChrome {
    fn pins(&self, host: &dyn Host) -> Vec<ChannelPinItem> {
        if !self.ai_on(host) {
            return Vec::new();
        }
        let selected = self.state.lock().expect("ai chrome").active_pin == "pepper_hq";
        let mut pin = ChannelPinItem::new(PIN_HQ, PIN_HQ, "pepper_hq", "Pepper HQ", "sparkle");
        pin.selected = selected;
        vec![pin]
    }
}

impl StatusBar for AiChrome {
    fn items(&self, host: &dyn Host) -> Vec<StatusItem> {
        let text = if !self.ai_on(host) {
            "Pepper off"
        } else if self.central_talk_open() {
            "Pepper open"
        } else {
            "Pepper idle"
        };
        vec![StatusItem::new(STATUS_PEPPER, text, "sparkle")
            .dewey(STATUS_PEPPER)
            .on_click(CMD_CENTRAL_TALK_OPEN)]
    }
}

impl Commands for AiChrome {
    fn list(&self) -> Vec<Command> {
        vec![
            Command::new(CMD_PEPPER, "Ask Pepper", "sparkle"),
            Command::new(CMD_CENTRAL_TALK_TOGGLE, "Toggle Central Talk", "sparkle"),
            Command::new(CMD_CENTRAL_TALK_OPEN, "Open Central Talk", "sparkle"),
            Command::new(CMD_VOICE_PTT_TOGGLE, "Voice listen toggle", "mic"),
        ]
    }

    fn run(&self, host: &dyn Host, id: &str) -> Result<CommandOutcome, PluginError> {
        if !self.ai_on(host) {
            return Ok(CommandOutcome::Done);
        }
        match id {
            CMD_PEPPER | CMD_CENTRAL_TALK_TOGGLE => {
                let open = !self.central_talk_open();
                self.set_central_talk_open(open);
                self.refresh_ai_surfaces(host);
                Ok(CommandOutcome::OpenPanel(PANEL_CENTRAL_TALK.into()))
            }
            CMD_CENTRAL_TALK_OPEN => {
                self.set_central_talk_open(true);
                self.refresh_ai_surfaces(host);
                Ok(CommandOutcome::OpenPanel(PANEL_CENTRAL_TALK.into()))
            }
            CMD_VOICE_PTT_TOGGLE => {
                crate::agt_ui::shell_voice_ptt_toggle();
                Ok(CommandOutcome::Done)
            }
            _ => Err(PluginError::UnknownId(id.into())),
        }
    }
}

impl Panels for AiChrome {
    fn view(&self, _host: &dyn Host, panel_id: &str) -> Result<PanelView, PluginError> {
        let title = match panel_id {
            PANEL_HQ => "Pepper HQ",
            PANEL_CENTRAL_TALK => "Ask Pepper",
            other => return Err(PluginError::UnknownId(other.into())),
        };
        Ok(PanelView::new(title).node(
            "open",
            NodeKind::Text {
                text: "Open plugin window".into(),
            },
        ))
    }

    fn on_event(&self, _host: &dyn Host, event: PanelEvent) -> Result<(), PluginError> {
        if event.kind == EventKind::Pressed && event.node_id == "open" {
            match event.panel_id.as_str() {
                PANEL_HQ => agt_ui::show_pepper_hq(),
                PANEL_CENTRAL_TALK => agt_ui::show_central_talk_window(),
                _ => {}
            }
        }
        Ok(())
    }
}

impl Settings for AiChrome {
    fn page(&self, host: &dyn Host, page_id: &str) -> Result<SettingsPage, PluginError> {
        if page_id != SETTINGS_AI {
            return Err(PluginError::UnknownId(page_id.into()));
        }
        let ai_on = self.ai_on(host);
        let model = match host.setting(MODEL_CHOICE_KEY) {
            Some(SettingValue::Text(t)) => AssistantModelChoice::parse(&t),
            _ => AssistantModelChoice::Local,
        };
        let voice = crate::voice::central_talk_env::CentralTalkVoiceEnv::load();
        let outside_servers_text =
            match host.setting(crate::agent::outside_servers::SETTING_OUTSIDE_SERVERS) {
                Some(SettingValue::Text(t)) => t,
                _ => String::new(),
            };
        let stt_key_set = host
            .secret(crate::voice::central_talk_env::SECRET_STT_API_KEY)
            .map(|v| v.is_some())
            .unwrap_or(false);
        let tts_key_set = host
            .secret(crate::voice::central_talk_env::SECRET_TTS_API_KEY)
            .map(|v| v.is_some())
            .unwrap_or(false);
        Ok(SettingsPage::new(SETTINGS_AI, "AI")
            .field(
                SettingField::new(
                    AI_ENABLED,
                    "Pepper",
                    FieldKind::Toggle,
                    SettingValue::Bool(ai_on),
                )
                .help("Turn AI on to show Pepper in the shell (`AGT.CMD.210.207.DSK`)."),
            )
            .field(SettingField::new(
                MODEL_CHOICE_KEY,
                "Model route",
                FieldKind::Select {
                    options: vec!["local".into(), "remote".into()],
                },
                SettingValue::Text(model.as_str().into()),
            ))
            .field(
                SettingField::new(
                    "voice.dashboard",
                    "Open voice dashboard",
                    FieldKind::Text,
                    SettingValue::Text("Run from Marketplace when AI is on".into()),
                )
                .help("Launches the voice dashboard window."),
            )
            .field(
                SettingField::new(
                    "voice.settings",
                    "Open voice settings",
                    FieldKind::Text,
                    SettingValue::Text("Run from Marketplace when AI is on".into()),
                )
                .help("Launches the voice settings window."),
            )
            .field(SettingField::new(
                crate::voice::central_talk_env::KEY_STT_BASE_URL,
                "STT base URL",
                FieldKind::Text,
                SettingValue::Text(voice.stt_base_url),
            ))
            .field(SettingField::new(
                crate::voice::central_talk_env::KEY_STT_MODEL,
                "STT model",
                FieldKind::Text,
                SettingValue::Text(voice.stt_model),
            ))
            .field(SettingField::new(
                crate::voice::central_talk_env::SECRET_STT_API_KEY,
                "STT API key",
                FieldKind::Secret,
                SettingValue::Secret { set: stt_key_set },
            ))
            .field(SettingField::new(
                crate::voice::central_talk_env::KEY_TTS_BASE_URL,
                "TTS base URL",
                FieldKind::Text,
                SettingValue::Text(voice.tts_base_url),
            ))
            .field(SettingField::new(
                crate::voice::central_talk_env::KEY_TTS_MODEL,
                "TTS model",
                FieldKind::Text,
                SettingValue::Text(voice.tts_model),
            ))
            .field(SettingField::new(
                crate::voice::central_talk_env::KEY_TTS_VOICE,
                "TTS voice",
                FieldKind::Text,
                SettingValue::Text(voice.tts_voice),
            ))
            .field(SettingField::new(
                crate::voice::central_talk_env::SECRET_TTS_API_KEY,
                "TTS API key",
                FieldKind::Secret,
                SettingValue::Secret { set: tts_key_set },
            ))
            .field(SettingField::new(
                crate::voice::central_talk_env::KEY_VOICE_MODE,
                "Voice mode",
                FieldKind::Select {
                    options: vec!["push-to-talk".into(), "hands-free".into()],
                },
                SettingValue::Text(voice.voice_mode),
            ))
            .field(SettingField::new(
                crate::voice::central_talk_env::KEY_VOICE_STOP_PHRASE,
                "Stop phrase",
                FieldKind::Text,
                SettingValue::Text(voice.voice_stop_phrase),
            ))
            .field(
                SettingField::new(
                    crate::agent::outside_servers::SETTING_OUTSIDE_SERVERS,
                    "Outside MCP servers",
                    FieldKind::Text,
                    SettingValue::Text(outside_servers_text),
                )
                .help("One per line: slug | program | arguments. Started on your machine when the Pepper HQ window opens (#142)."),
            ))
    }

    fn on_change(
        &self,
        host: &dyn Host,
        page_id: &str,
        key: &str,
        value: SettingValue,
    ) -> Result<(), PluginError> {
        if page_id != SETTINGS_AI {
            return Err(PluginError::UnknownId(page_id.into()));
        }
        match key {
            AI_ENABLED | MODEL_CHOICE_KEY => self.refresh_ai_surfaces(host),
            "voice.dashboard" => {
                crate::voice::ui::run_voice_dashboard().ok();
            }
            "voice.settings" => {
                crate::voice::ui::run_voice_settings().ok();
            }
            crate::voice::central_talk_env::KEY_STT_BASE_URL
            | crate::voice::central_talk_env::KEY_STT_MODEL
            | crate::voice::central_talk_env::KEY_TTS_BASE_URL
            | crate::voice::central_talk_env::KEY_TTS_MODEL
            | crate::voice::central_talk_env::KEY_TTS_VOICE
            | crate::voice::central_talk_env::KEY_VOICE_MODE
            | crate::voice::central_talk_env::KEY_VOICE_STOP_PHRASE => {
                let SettingValue::Text(text) = value else {
                    return Ok(());
                };
                let mut voice = crate::voice::central_talk_env::CentralTalkVoiceEnv::load();
                match key {
                    crate::voice::central_talk_env::KEY_STT_BASE_URL => voice.stt_base_url = text,
                    crate::voice::central_talk_env::KEY_STT_MODEL => voice.stt_model = text,
                    crate::voice::central_talk_env::KEY_TTS_BASE_URL => voice.tts_base_url = text,
                    crate::voice::central_talk_env::KEY_TTS_MODEL => voice.tts_model = text,
                    crate::voice::central_talk_env::KEY_TTS_VOICE => voice.tts_voice = text,
                    crate::voice::central_talk_env::KEY_VOICE_MODE => voice.voice_mode = text,
                    crate::voice::central_talk_env::KEY_VOICE_STOP_PHRASE => {
                        voice.voice_stop_phrase = text;
                    }
                    _ => {}
                }
                crate::voice::central_talk_env::save(&voice).map_err(PluginError::msg)?;
                crate::voice::central_talk_env::apply_to_process(&voice);
                crate::voice::app::voice_controller()
                    .reload_config(voice.voice_stop_phrase, voice.voice_mode);
            }
            crate::voice::central_talk_env::SECRET_STT_API_KEY
            | crate::voice::central_talk_env::SECRET_TTS_API_KEY => {
                self.refresh_ai_surfaces(host);
            }
            crate::agent::outside_servers::SETTING_OUTSIDE_SERVERS => {
                let SettingValue::Text(text) = value else {
                    return Ok(());
                };
                crate::agent::outside_servers::parse(&text).map_err(PluginError::msg)?;
            }
            other => return Err(PluginError::UnknownId(other.into())),
        }
        Ok(())
    }
}
