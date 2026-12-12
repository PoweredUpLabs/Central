//! A two-step setup plugin for the setup modal tests (`CVS.PNL.030.*`, CNTRL-F-050).
//!
//! Step 1 asks for a name and has Cancel and Next. Step 2 shows the name and has Back and
//! Done. It records every event it gets, so tests can check what the modal sent.

use std::sync::{Arc, Mutex};

use central_plugin_sdk::setup::Footer;
use central_plugin_sdk::{
    Command, CommandOutcome, Commands, EventKind, Host, Manifest, NodeKind, PanelEvent, PanelView,
    Panels, Plugin, PluginError,
};

pub const ID: &str = "central-test-setup";
pub const PANEL: &str = "wizard";
pub const COMMAND: &str = "wizard.open";
/// The name field's node id (plain, so it needs no Dewey code).
pub const NAME: &str = "field@name";

#[derive(Default)]
pub struct State {
    pub step: u32,
    pub name: String,
    pub events: Vec<(String, EventKind)>,
}

pub struct SetupPlugin {
    manifest: Manifest,
    pub state: Arc<Mutex<State>>,
}

pub fn plugin() -> (Box<dyn Plugin>, Arc<Mutex<State>>) {
    let toml = format!(
        "[plugin]\nid = \"{ID}\"\nname = \"Setup test\"\nversion = \"0.1.0\"\nsdk = \"0.1\"\n\
         tier = \"central-verified\"\ncategory = \"misc\"\nsummary = \"Test plugin.\"\n\
         [contributes]\npanels = [\"{PANEL}\"]\ncommands = [\"{COMMAND}\"]\n"
    );
    let state = Arc::new(Mutex::new(State {
        step: 1,
        ..State::default()
    }));
    let plugin = SetupPlugin {
        manifest: Manifest::from_toml(&toml).expect("setup manifest").0,
        state: state.clone(),
    };
    (Box::new(plugin), state)
}

impl Plugin for SetupPlugin {
    fn manifest(&self) -> &Manifest {
        &self.manifest
    }
    fn panels(&self) -> Option<&dyn Panels> {
        Some(self)
    }
    fn commands(&self) -> Option<&dyn Commands> {
        Some(self)
    }
}

impl Panels for SetupPlugin {
    fn view(&self, _host: &dyn Host, _panel_id: &str) -> Result<PanelView, PluginError> {
        let s = self.state.lock().unwrap();
        Ok(if s.step == 1 {
            PanelView::new("Set up test")
                .step(1, 2, "Your name")
                .node(
                    NAME,
                    NodeKind::TextInput {
                        placeholder: "Name".into(),
                        value: s.name.clone(),
                    },
                )
                .footer(Footer::Cancel, "Cancel", false)
                .footer(Footer::Next, "Next", true)
        } else {
            PanelView::new("Set up test")
                .step(2, 2, "Check")
                .node(
                    "summary@name",
                    NodeKind::Text {
                        text: format!("Hello, {}", s.name),
                    },
                )
                .footer(Footer::Back, "Back", false)
                .footer(Footer::Done, "Done", true)
        })
    }

    fn on_event(&self, _host: &dyn Host, event: PanelEvent) -> Result<(), PluginError> {
        let mut s = self.state.lock().unwrap();
        s.events.push((event.node_id.clone(), event.kind.clone()));
        if let EventKind::Submitted(text) = &event.kind {
            if event.node_id == NAME {
                s.name = text.clone();
            }
        }
        match Footer::from_node_id(&event.node_id) {
            Some(Footer::Next) => s.step = 2,
            Some(Footer::Back) => s.step = 1,
            Some(Footer::Cancel) | Some(Footer::Done) => {
                s.step = 1;
                s.name.clear();
            }
            None => {}
        }
        Ok(())
    }
}

impl Commands for SetupPlugin {
    fn list(&self) -> Vec<Command> {
        vec![Command::new(COMMAND, "Set up test", "wrench")]
    }
    fn run(&self, _host: &dyn Host, id: &str) -> Result<CommandOutcome, PluginError> {
        if id == COMMAND {
            self.state.lock().unwrap().step = 1;
            Ok(CommandOutcome::OpenPanel(PANEL.into()))
        } else {
            Err(PluginError::msg(format!("no command {id}")))
        }
    }
}

/// Opens a fresh vault in the runtime (install records plugin grants there) and installs the
/// test plugin. Keep the returned folder alive for the test.
pub fn install(runtime: &central_shell::plugins::PluginRuntime) -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("vault dir");
    let vault = db_core::VaultManager::init_or_load(dir.path()).expect("vault");
    runtime.connect_vault(Arc::new(Mutex::new(vault)));
    runtime.install(ID).expect("install");
    dir
}
