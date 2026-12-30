//! Settings the person picks in the Settings window, kept per device: Spell check, Date format
//! and the Notifications switches (`SHL.SET.070.004`, `SHL.SET.070.005`, `SHL.SET.080.002`).
//!
//! Stored as a sealed state file in the vault folder, so it is still there after a restart.
//! No file means nothing was changed and the defaults apply.

use std::sync::atomic::{AtomicU8, Ordering};

use serde::{Deserialize, Serialize};

use crate::store::side_file::{read_side_file, write_side_file};
use crate::vault::{VaultError, VaultManager};

const UI_PREFERENCES_FILE: &str = "ui_preferences.json";

/// How dates show: 0 `Dec 29, 2026`, 1 `29 Dec 2026`, 2 `2026-12-29`.
static DATE_FORMAT: AtomicU8 = AtomicU8::new(0);

/// The date format in use for this run of Central.
pub fn date_format() -> u8 {
    DATE_FORMAT.load(Ordering::Relaxed)
}

/// Switches the date format for every date Central shows. Unknown values fall back to 0.
pub fn set_date_format(format: u8) {
    DATE_FORMAT.store(if format <= 2 { format } else { 0 }, Ordering::Relaxed);
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiPreferences {
    pub spell_check: bool,
    pub date_format: u8,
    pub notify_mentions: bool,
    pub notify_replies: bool,
    pub notify_invites: bool,
    pub mute_space: bool,
}

impl Default for UiPreferences {
    fn default() -> Self {
        Self {
            spell_check: true,
            date_format: 0,
            notify_mentions: true,
            notify_replies: true,
            notify_invites: true,
            mute_space: false,
        }
    }
}

impl VaultManager {
    /// The saved choices, or the defaults when nothing was saved or the file can't be read.
    pub fn ui_preferences(&self) -> Result<UiPreferences, VaultError> {
        let path = self.data_dir().join(UI_PREFERENCES_FILE);
        let key = self.side_key();
        let Some(raw) = read_side_file(key.as_ref(), "state-json", &path)? else {
            return Ok(UiPreferences::default());
        };
        let mut prefs: UiPreferences = serde_json::from_slice(&raw).unwrap_or_default();
        if prefs.date_format > 2 {
            prefs.date_format = 0;
        }
        Ok(prefs)
    }

    /// Remembers the choices.
    pub fn set_ui_preferences(&self, prefs: &UiPreferences) -> Result<(), VaultError> {
        write_side_file(
            self.side_key().as_ref(),
            "state-json",
            &self.data_dir().join(UI_PREFERENCES_FILE),
            &serde_json::to_vec_pretty(prefs)?,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choices_survive_a_restart() {
        let dir = tempfile::tempdir().unwrap();
        {
            let vault = VaultManager::init_or_load(dir.path()).unwrap();
            assert_eq!(vault.ui_preferences().unwrap(), UiPreferences::default());
            let prefs = UiPreferences {
                spell_check: false,
                date_format: 2,
                notify_replies: false,
                mute_space: true,
                ..UiPreferences::default()
            };
            vault.set_ui_preferences(&prefs).unwrap();
        }
        let again = VaultManager::init_or_load(dir.path()).unwrap();
        let prefs = again.ui_preferences().unwrap();
        assert!(!prefs.spell_check && prefs.mute_space && !prefs.notify_replies);
        assert_eq!(prefs.date_format, 2);
    }
}
