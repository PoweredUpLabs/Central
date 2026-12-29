//! CNTRL-B-027: the lock screen before the vault opens, when the saved vault key is kept
//! only under the owner's PIN or password.
//!
//! The vault cannot open until the owner types it: the key is unwrapped with it, used, and
//! never saved. "Forgot" falls back to entering the 12-word vault key.

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

use db_core::vault::VaultError;
use db_core::VaultManager;
use slint::ComponentHandle;
use ui_bridge::{lock_for_startup, SettingsState};

use crate::{CentralShell, SettingsUiBridge};

/// How the lock screen ended.
pub enum LaunchUnlock {
    /// The password was right and the vault is open.
    Opened(Box<VaultManager>),
    /// The owner chose to enter the vault key instead.
    UseVaultKey,
    /// The window was closed.
    Closed,
}

/// Shows the lock screen over the shell and waits for the PIN or password.
pub fn unlock_at_launch(window: &CentralShell, data_dir: &Path) -> LaunchUnlock {
    let mut state = SettingsState::new(data_dir);
    lock_for_startup(&mut state);
    let bridge = window.global::<SettingsUiBridge>();
    bridge.set_pin_set(true);
    bridge.set_pin_locked(true);
    bridge.set_lock_kind(state.lock_kind.clone().into());
    bridge.set_lock_error("".into());

    let outcome: Rc<RefCell<Option<LaunchUnlock>>> = Rc::new(RefCell::new(None));
    {
        let outcome = outcome.clone();
        let weak = window.as_weak();
        let data_dir = data_dir.to_path_buf();
        let password = state.lock_kind == "password";
        bridge.on_unlock(move |secret| {
            let Some(window) = weak.upgrade() else {
                return;
            };
            let bridge = window.global::<SettingsUiBridge>();
            match VaultManager::unlock_with_password(&data_dir, secret.as_str()) {
                Ok(vault) => {
                    ui_bridge::mark_unlocked_at_launch();
                    *outcome.borrow_mut() = Some(LaunchUnlock::Opened(Box::new(vault)));
                    let _ = slint::quit_event_loop();
                }
                Err(VaultError::WrongPassword) => bridge.set_lock_error(
                    if password {
                        "Incorrect password"
                    } else {
                        "Incorrect PIN"
                    }
                    .into(),
                ),
                Err(err) => bridge.set_lock_error(err.to_string().into()),
            }
        });
    }
    {
        let outcome = outcome.clone();
        bridge.on_forgot_lock(move || {
            *outcome.borrow_mut() = Some(LaunchUnlock::UseVaultKey);
            let _ = slint::quit_event_loop();
        });
    }
    let _ = window.show();
    let _ = slint::run_event_loop();
    let result = outcome.borrow_mut().take();
    result.unwrap_or(LaunchUnlock::Closed)
}
