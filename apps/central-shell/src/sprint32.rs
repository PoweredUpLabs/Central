//! Sprint 32 shell bindings. Values come from vault / sync / cas / server APIs.

use slint::ComponentHandle;

use crate::{CentralWin11Shell, Sprint32Bridge};

/// Strings the sprint 32 surface shows. Each Dewey control reads one field.
#[derive(Debug, Clone, Default)]
pub struct Sprint32Surface {
    pub number_zero: String,
    pub reading_order: String,
    pub multi_edit: String,
    pub journal_mention: String,
    pub reminder: String,
    pub recurrence: String,
    pub calendar_day: String,
    pub local_backup: String,
    pub space_transfer: String,
    pub dependents_bin: String,
    pub local_only_sync: String,
    pub file_fetch: String,
    pub purge_bytes: String,
    pub wake_ping: String,
}

pub fn publish_sprint32(window: &CentralWin11Shell, surface: &Sprint32Surface) {
    let bridge = window.global::<Sprint32Bridge>();
    bridge.set_number_zero(surface.number_zero.as_str().into());
    bridge.set_reading_order(surface.reading_order.as_str().into());
    bridge.set_multi_edit(surface.multi_edit.as_str().into());
    bridge.set_journal_mention(surface.journal_mention.as_str().into());
    bridge.set_reminder(surface.reminder.as_str().into());
    bridge.set_recurrence(surface.recurrence.as_str().into());
    bridge.set_calendar_day(surface.calendar_day.as_str().into());
    bridge.set_local_backup(surface.local_backup.as_str().into());
    bridge.set_space_transfer(surface.space_transfer.as_str().into());
    bridge.set_dependents_bin(surface.dependents_bin.as_str().into());
    bridge.set_local_only_sync(surface.local_only_sync.as_str().into());
    bridge.set_file_fetch(surface.file_fetch.as_str().into());
    bridge.set_purge_bytes(surface.purge_bytes.as_str().into());
    bridge.set_wake_ping(surface.wake_ping.as_str().into());
}
