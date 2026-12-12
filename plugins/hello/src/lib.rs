//! Hello: Central's example plugin. It fills every seam once, so it is the guide's worked
//! example and the plugin the shell's tests install. Not built into release.

use std::sync::Mutex;

use central_plugin_sdk::serde_json::{json, Value};
use central_plugin_sdk::{
    export_plugin, Command, CommandOutcome, Commands, EventKind, FieldKind, Host, Manifest,
    McpTool, McpTools, NodeKind, ObjectQuery, PanelEvent, PanelView, Panels, Placement, Plugin,
    PluginError, SettingField, SettingValue, Settings, SettingsPage, StatusBar, StatusItem, Tone,
    WidgetView, Widgets,
};

export_plugin!(Hello::default);

pub const PANEL: &str = "hello.panel";
pub const OPEN: &str = "hello.open";
pub const GREET: &str = "hello.greet";
pub const STATUS: &str = "hello.status";
pub const SETTINGS: &str = "hello.settings";
pub const WIDGET: &str = "hello.widget";

/// Setting keys on the `hello.settings` page.
pub const LOUD: &str = "loud";
pub const GREETING: &str = "greeting";
pub const TOKEN: &str = "token";

#[derive(Default)]
pub struct Hello {
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    name: String,
    last: String,
}

impl Hello {
    /// The greeting with the current settings: `"<greeting>, <name>!"`.
    pub fn greeting_for(host: &dyn Host, name: &str) -> String {
        let word = match host.setting(GREETING) {
            Some(SettingValue::Text(t)) if !t.trim().is_empty() => t,
            _ => "Hello".to_string(),
        };
        let name = if name.trim().is_empty() {
            "world"
        } else {
            name.trim()
        };
        let text = format!("{word}, {name}!");
        match host.setting(LOUD) {
            Some(SettingValue::Bool(true)) => text.to_uppercase(),
            _ => text,
        }
    }

    fn greet(&self, host: &dyn Host) -> String {
        let mut state = self.state.lock().expect("hello state");
        state.last = Self::greeting_for(host, &state.name);
        state.last.clone()
    }
}

impl Plugin for Hello {
    fn manifest(&self) -> &Manifest {
        plugin_manifest()
    }
    fn panels(&self) -> Option<&dyn Panels> {
        Some(self)
    }
    fn commands(&self) -> Option<&dyn Commands> {
        Some(self)
    }
    fn status_bar(&self) -> Option<&dyn StatusBar> {
        Some(self)
    }
    fn settings(&self) -> Option<&dyn Settings> {
        Some(self)
    }
    fn mcp_tools(&self) -> Option<&dyn McpTools> {
        Some(self)
    }
    fn widgets(&self) -> Option<&dyn Widgets> {
        Some(self)
    }
}

/// The example widget: one icon button in the header bar (`ENG.XRT.010.202.COR`).
impl Widgets for Hello {
    fn view(&self, _host: &dyn Host, widget_id: &str) -> Result<WidgetView, PluginError> {
        if widget_id != WIDGET {
            return Err(PluginError::UnknownId(widget_id.to_string()));
        }
        Ok(WidgetView::new("Hello", Placement::Header).header_node(
            "greet",
            NodeKind::IconButton {
                icon: "hand".into(),
                label: "Greet".into(),
            },
        ))
    }

    fn on_event(&self, _host: &dyn Host, event: PanelEvent) -> Result<(), PluginError> {
        if event.panel_id != WIDGET || event.node_id != "greet" {
            return Err(PluginError::UnknownId(event.node_id));
        }
        Ok(())
    }
}

impl Panels for Hello {
    fn view(&self, host: &dyn Host, panel_id: &str) -> Result<PanelView, PluginError> {
        if panel_id != PANEL {
            return Err(PluginError::UnknownId(panel_id.into()));
        }
        // `read_types = ["note"]`: the host only ever returns notes here.
        let notes = host.query(&ObjectQuery::of_type("note"))?.len();
        let state = self.state.lock().expect("hello state");
        let mut view = PanelView::new("Hello")
            .node(
                "heading",
                NodeKind::Heading {
                    text: "Say hello".into(),
                },
            )
            .node(
                "name",
                NodeKind::TextInput {
                    placeholder: "Your name".into(),
                    value: state.name.clone(),
                },
            )
            .node(
                "greet",
                NodeKind::Button {
                    label: "Say hello".into(),
                    primary: true,
                },
            )
            .node(
                "notes",
                NodeKind::Text {
                    text: format!("You have {notes} notes."),
                },
            );
        if !state.last.is_empty() {
            view = view.node(
                "last",
                NodeKind::Message {
                    author: "Hello".into(),
                    text: state.last.clone(),
                },
            );
        }
        Ok(view)
    }

    fn on_event(&self, host: &dyn Host, event: PanelEvent) -> Result<(), PluginError> {
        match (event.node_id.as_str(), event.kind) {
            ("name", EventKind::Submitted(name)) => {
                self.state.lock().expect("hello state").name = name;
            }
            ("greet", EventKind::Pressed) => {
                self.greet(host);
                host.refresh(central_plugin_sdk::Seam::StatusBar);
            }
            (other, _) => return Err(PluginError::UnknownId(other.into())),
        }
        host.refresh(central_plugin_sdk::Seam::Panel(PANEL.into()));
        Ok(())
    }
}

impl Commands for Hello {
    fn list(&self) -> Vec<Command> {
        vec![
            Command::new(OPEN, "Open Hello", "hand"),
            Command::new(GREET, "Say hello", "message-circle"),
        ]
    }

    fn run(&self, host: &dyn Host, id: &str) -> Result<CommandOutcome, PluginError> {
        match id {
            OPEN => Ok(CommandOutcome::OpenPanel(PANEL.into())),
            GREET => {
                let text = self.greet(host);
                host.refresh(central_plugin_sdk::Seam::StatusBar);
                Ok(CommandOutcome::Status(text))
            }
            other => Err(PluginError::UnknownId(other.into())),
        }
    }
}

impl StatusBar for Hello {
    fn items(&self, _host: &dyn Host) -> Vec<StatusItem> {
        let last = self.state.lock().expect("hello state").last.clone();
        let (text, tone) = if last.is_empty() {
            ("Hello".to_string(), Tone::Neutral)
        } else {
            (last, Tone::Positive)
        };
        vec![StatusItem::new(STATUS, text, "hand")
            .tone(tone)
            .on_click(OPEN)]
    }
}

impl Settings for Hello {
    fn page(&self, host: &dyn Host, page_id: &str) -> Result<SettingsPage, PluginError> {
        if page_id != SETTINGS {
            return Err(PluginError::UnknownId(page_id.into()));
        }
        let loud = matches!(host.setting(LOUD), Some(SettingValue::Bool(true)));
        let greeting = match host.setting(GREETING) {
            Some(SettingValue::Text(t)) => t,
            _ => "Hello".into(),
        };
        let token_set = matches!(
            host.setting(TOKEN),
            Some(SettingValue::Secret { set: true })
        );
        Ok(SettingsPage::new(SETTINGS, "Hello")
            .field(
                SettingField::new(LOUD, "Shout", FieldKind::Toggle, SettingValue::Bool(loud))
                    .help("Greet in capitals."),
            )
            .field(SettingField::new(
                GREETING,
                "Greeting",
                FieldKind::Text,
                SettingValue::Text(greeting),
            ))
            .field(
                SettingField::new(
                    TOKEN,
                    "Example secret",
                    FieldKind::Secret,
                    SettingValue::Secret { set: token_set },
                )
                .help("Stored sealed in your vault. Hello never reads it."),
            ))
    }

    fn on_change(
        &self,
        host: &dyn Host,
        page_id: &str,
        key: &str,
        _value: SettingValue,
    ) -> Result<(), PluginError> {
        if page_id != SETTINGS {
            return Err(PluginError::UnknownId(page_id.into()));
        }
        if ![LOUD, GREETING, TOKEN].contains(&key) {
            return Err(PluginError::UnknownId(key.into()));
        }
        // The shell has stored the value already; redraw what shows it.
        host.refresh(central_plugin_sdk::Seam::StatusBar);
        Ok(())
    }
}

impl McpTools for Hello {
    fn list(&self) -> Vec<McpTool> {
        vec![McpTool::new(
            "greet",
            "Greet",
            "Returns a greeting for a name.",
            json!({
                "type": "object",
                "properties": { "name": { "type": "string" } },
            }),
        )]
    }

    fn call(&self, host: &dyn Host, name: &str, args: Value) -> Result<Value, PluginError> {
        if name != "greet" {
            return Err(PluginError::UnknownId(name.into()));
        }
        let who = args.get("name").and_then(Value::as_str).unwrap_or_default();
        Ok(json!({ "text": Self::greeting_for(host, who) }))
    }
}
