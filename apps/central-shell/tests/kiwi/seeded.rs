//! A throwaway vault with a few fake items, wired to the window the way `main` does.

use std::future::Future;
use std::path::Path;
use std::sync::{Arc, Mutex};

use central_shell::CentralShell;
use db_core::{ObjectType, VaultManager};
use slint::ComponentHandle;

use crate::harness::{run, wait};

pub const ALPHA: &str = "Fake task alpha";
pub const BRAVO: &str = "Fake task bravo";
pub const CHARLIE: &str = "Fake note charlie";

fn seed(dir: &Path) {
    let vault = VaultManager::init_or_load(dir).expect("new vault");
    let space = vault.list_spaces().expect("spaces")[0].space_id.clone();
    for (kind, title, status) in [
        (ObjectType::Task, ALPHA, "Todo"),
        (ObjectType::Task, BRAVO, "Done"),
        (ObjectType::Note, CHARLIE, "Published"),
    ] {
        vault
            .create_object(&space, kind, title, Some(status))
            .expect("seed item");
    }
}

/// Opens the app on the fake vault (seeding it the first time) and runs `check`.
pub fn seeded<Fut>(
    home: &Path,
    check: impl FnOnce(CentralShell, Arc<Mutex<VaultManager>>) -> Fut + 'static,
) where
    Fut: Future<Output = ()> + 'static,
{
    let dir = home.join("vault");
    if !dir.join("vault.sqlite").exists() {
        seed(&dir);
    }
    let vault = Arc::new(Mutex::new(
        VaultManager::init_or_load(&dir).expect("open vault"),
    ));
    run(move |window| async move {
        central_shell::wire_live_vault(&window, vault.clone());
        window
            .window()
            .set_size(slint::LogicalSize::new(1440.0, 900.0));
        wait(150).await;
        check(window, vault).await;
    });
}
