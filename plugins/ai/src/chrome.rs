//! AI plugin shell contributions (Pepper top bar, status, channel pin, settings).

use std::sync::Mutex;

use central_plugin_sdk::{
    ChannelPinItem, ChannelRail, Command, CommandOutcome, Commands, EventKind, FieldKind, Host,
    NodeKind, PanelEvent, PanelView, Panels, PluginError, Seam, SettingField, SettingValue,
    Settings, SettingsPage, StatusBar, StatusItem, Topbar, TopbarLauncher,
};

use crate::agt_ui;
use crate::assistant::{AI_ENABLED, MODEL_CHOICE_KEY, AssistantModelChoice};

pub const CMD_PEPPER: &str = "pepper";
pub const CMD_COPILOT_TOGGLE: &str = "copilot.toggle";
pub const CMD_COPILOT_OPEN: &str = "copilot.open";
pub const TOPBAR_ASK: &str = "SHL.TOP.150.201.DSK";
pub const STATUS_PEPPER: &str = "SHL.TOP.150.101.DSK";
pub const PIN_HQ: &str = "SHL.CHN.120.201.DSK";
pub const PANEL_HQ: &str = "agt.hq";
pub const PANEL_COPILOT: &str = "agt.copilot";
pub const SETTINGS_AI: &str = "ai.settings";
pub const GATE_210_207: &str = "AGT.CMD.210.207.DSK";

#[derive(Default)]
pub struct AiChrome {
    state: Mutex<ChromeState>,
}

#[derive(Default)]
struct ChromeState {
    copilot_open: bool,
    active_pin: String,
}

impl AiChrome {
    fn ai_on(&self, host: &dyn Host) -> bool {
        matches!(host.setting(AI_ENABLED), Some(SettingValue::Bool(true)))
    }

    pub fn copilot_open(&self) -> bool {
        self.state.lock().expect("ai chrome").copilot_open
    }

    fn set_copilot_open(&self, open: bool) {
        self.state.lock().expect("ai chrome").copilot_open = open;
        agt_ui::set_copilot_drawer_open(open);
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
            CMD_COPILOT_TOGGLE,
        )
        .shortcut("Ctrl+J")
        .toggle(self.copilot_open())]
    }
}

impl ChannelRail for AiChrome {
    fn pins(&self, host: &dyn Host) -> Vec<ChannelPinItem> {
        if !self.ai_on(host) {
            return Vec::new();
        }
        let selected = self.state.lock().expect("ai chrome").active_pin == "pepper_hq";
        let mut pin = ChannelPinItem::new(
            PIN_HQ,
            PIN_HQ,
            "pepper_hq",
            "Pepper HQ",
            "sparkle",
        );
        pin.selected = selected;
        vec![pin]
    }
}

impl StatusBar for AiChrome {
    fn items(&self, host: &dyn Host) -> Vec<StatusItem> {
        let text = if !self.ai_on(host) {
            "Pepper off"
        } else if self.copilot_open() {
            "Pepper open"
        } else {
            "Pepper idle"
        };
        vec![StatusItem::new(STATUS_PEPPER, text, "sparkle")
            .dewey(STATUS_PEPPER)
            .on_click(CMD_COPILOT_OPEN)]
    }
}

impl Commands for AiChrome {
    fn list(&self) -> Vec<Command> {
        vec![
            Command::new(CMD_PEPPER, "Ask Pepper", "sparkle"),
            Command::new(CMD_COPILOT_TOGGLE, "Toggle Co-Pilot", "sparkle"),
            Command::new(CMD_COPILOT_OPEN, "Open Co-Pilot", "sparkle"),
        ]
    }

    fn run(&self, host: &dyn Host, id: &str) -> Result<CommandOutcome, PluginError> {
        if !self.ai_on(host) {
            return Ok(CommandOutcome::Done);
        }
        match id {
            CMD_PEPPER | CMD_COPILOT_TOGGLE => {
                let open = !self.copilot_open();
                self.set_copilot_open(open);
                self.refresh_ai_surfaces(host);
                Ok(CommandOutcome::OpenPanel(PANEL_COPILOT.into()))
            }
            CMD_COPILOT_OPEN => {
                self.set_copilot_open(true);
                self.refresh_ai_surfaces(host);
                Ok(CommandOutcome::OpenPanel(PANEL_COPILOT.into()))
            }
            _ => Err(PluginError::UnknownId(id.into())),
        }
    }
}

impl Panels for AiChrome {
    fn view(&self, _host: &dyn Host, panel_id: &str) -> Result<PanelView, PluginError> {
        let title = match panel_id {
            PANEL_HQ => "Pepper HQ",
            PANEL_COPILOT => "Ask Pepper",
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
                PANEL_COPILOT => agt_ui::show_copilot_window(),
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
            ))
    }

    fn on_change(
        &self,
        host: &dyn Host,
        page_id: &str,
        key: &str,
        _value: SettingValue,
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
            other => return Err(PluginError::UnknownId(other.into())),
        }
        Ok(())
    }
}