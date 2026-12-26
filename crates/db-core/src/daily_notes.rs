//! Daily notes setting: one on/off choice for the whole vault, kept on this device.

use crate::store::account::ACCOUNT_SPACE_ID;
use crate::vault::{JournalOpen, VaultError, VaultManager};

const KEY_DAILY_NOTES: &str = "daily_notes";

impl VaultManager {
    /// Off until someone turns it on, because nothing made daily notes before this setting.
    pub fn daily_notes_enabled(&self) -> Result<bool, VaultError> {
        Ok(self.state(ACCOUNT_SPACE_ID, KEY_DAILY_NOTES)? == "on")
    }

    pub fn set_daily_notes_enabled(&self, enabled: bool) -> Result<(), VaultError> {
        let value = if enabled { "on" } else { "off" };
        self.put_state(ACCOUNT_SPACE_ID, KEY_DAILY_NOTES, value)
    }

    /// For automatic callers such as app start: opens or makes today's note only when
    /// daily notes are on. A user's own click calls [`Self::open_today_journal`].
    pub fn open_daily_note_if_enabled(
        &self,
        space_id: &str,
    ) -> Result<Option<JournalOpen>, VaultError> {
        if !self.daily_notes_enabled()? {
            return Ok(None);
        }
        self.open_today_journal(space_id).map(Some)
    }
}
