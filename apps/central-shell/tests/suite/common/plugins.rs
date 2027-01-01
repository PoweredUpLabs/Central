//! Plugin registries for Marketplace Plugins tab tests (`EXT.MKT.213.*`).

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use central_plugin_sdk::{Manifest, Plugin};
use central_shell::plugins::PluginRuntime;
use central_shell::CentralShell;

pub const HELLO: &str = "central-plugin-hello";

/// A plugin with only a manifest, for catalog rows.
pub struct Stub(Manifest);

impl Plugin for Stub {
    fn manifest(&self) -> &Manifest {
        &self.0
    }
}

/// A stub plugin from `plugin.toml` text.
pub fn stub(toml: &str) -> Box<dyn Plugin> {
    Box::new(Stub(Manifest::from_toml(toml).expect("stub manifest").0))
}

fn stub_toml(id: &str, name: &str, sdk: &str, tier: &str, category: &str, network: &str) -> String {
    format!(
        "[plugin]\nid = \"{id}\"\nname = \"{name}\"\nversion = \"0.1.0\"\nsdk = \"{sdk}\"\n\
         tier = \"{tier}\"\ncategory = \"{category}\"\nsummary = \"Test plugin.\"\n\
         [permissions]\nnetwork = [{network}]\n"
    )
}

/// First-party plugin that needs a newer SDK than this build has.
pub fn later() -> Box<dyn Plugin> {
    stub(&stub_toml(
        "central-plugin-later",
        "Later",
        "9.0",
        "central-verified",
        "tools",
        "",
    ))
}

/// Community plugin that connects to one domain.
pub fn aardvark() -> Box<dyn Plugin> {
    stub(&stub_toml(
        "aardvark-notes",
        "Aardvark",
        "0.1",
        "community",
        "productivity",
        "\"api.example.com\"",
    ))
}

/// A registry with `plugins` in a fresh config folder, wired to the window's Plugins tab.
pub fn wire(
    window: &CentralShell,
    plugins: Vec<Box<dyn Plugin>>,
) -> (tempfile::TempDir, &'static PluginRuntime) {
    let dir = tempfile::tempdir().expect("config dir");
    let runtime: &'static PluginRuntime =
        Box::leak(Box::new(PluginRuntime::start(dir.path(), plugins)));
    // Install and uninstall sync plugin grants, which needs an open vault.
    let vault = std::sync::Arc::new(std::sync::Mutex::new(
        db_core::VaultManager::init_or_load(&dir.path().join("vault")).expect("test vault"),
    ));
    runtime.connect_vault(vault);
    central_shell::marketplace_plugins::wire_marketplace_plugins(window, runtime);
    central_shell::marketplace_tools::wire_marketplace_tools(window, runtime);
    (dir, runtime)
}

pub fn with_hello(extra: Vec<Box<dyn Plugin>>) -> Vec<Box<dyn Plugin>> {
    let mut out = vec![central_plugin_hello::central_plugin()];
    out.extend(extra);
    out
}

pub async fn wait_ms(duration: Duration) {
    let done = Rc::new(RefCell::new(None::<std::task::Waker>));
    let fired = Rc::new(RefCell::new(false));
    let (d, f) = (done.clone(), fired.clone());
    slint::Timer::single_shot(duration, move || {
        *f.borrow_mut() = true;
        if let Some(w) = d.borrow_mut().take() {
            w.wake();
        }
    });
    std::future::poll_fn(move |cx| {
        if *fired.borrow() {
            std::task::Poll::Ready(())
        } else {
            *done.borrow_mut() = Some(cx.waker().clone());
            std::task::Poll::Pending
        }
    })
    .await;
}

/// Polls every 50 ms for up to 5 s (plugin calls run on the worker thread).
pub async fn wait_until(mut check: impl FnMut() -> bool) -> bool {
    for _ in 0..100 {
        if check() {
            return true;
        }
        wait_ms(Duration::from_millis(50)).await;
    }
    check()
}
