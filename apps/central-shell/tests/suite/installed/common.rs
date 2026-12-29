#![allow(dead_code)]

use db_core::VaultManager;
use slint::ComponentHandle;
use std::rc::Rc;

pub struct Session {
    pub window: central_shell::Sprint14Host,
    pub vault: Rc<VaultManager>,
    pub runtime: Rc<tokio::runtime::Runtime>,
    _dir: tempfile::TempDir,
}

impl Session {
    pub fn open() -> Self {
        let dir = tempfile::tempdir().expect("temp vault dir");
        let vault = Rc::new(VaultManager::init_or_load(dir.path()).expect("vault"));
        let runtime = Rc::new(tokio::runtime::Runtime::new().expect("tokio runtime"));
        let window = central_shell::Sprint14Host::new().expect("sprint 14 window");
        central_shell::wire_installed_actions(&window, vault.clone(), runtime.clone());
        Self {
            window,
            vault,
            runtime,
            _dir: dir,
        }
    }

    pub fn show_panel(&self, panel: &str) {
        self.window.set_visible_panel(panel.into());
        self.window.show().expect("show sprint 14 window");
    }
}
