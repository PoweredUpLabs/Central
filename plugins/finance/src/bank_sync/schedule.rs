//! When to sync (`PLG.BNK.610.101.DSK`, issue #212 decision 7): on app start when the last sync
//! is more than 12 hours old, and on Sync now; at most 6 provider calls a day per connection;
//! the window starts 5 days before the last sync, and one request never asks for more than 90
//! days. The first sync pulls 90 days. SimpleFIN allows 24 calls a day and 90 days a request,
//! so this keeps a margin.
//!
//! The state lives on the connection's Connector object as plain numbers; it holds no secret.

use super::BankError;

pub const HOUR_MS: i64 = 60 * 60 * 1000;
pub const DAY_MS: i64 = 24 * HOUR_MS;
/// A sync at app start happens only when the last one is older than this.
pub const STALE_AFTER_MS: i64 = 12 * HOUR_MS;
/// Provider calls a connection may make in one UTC day.
pub const MAX_CALLS_PER_DAY: u32 = 6;
/// How far before the last sync a window starts, to catch late-posting transactions.
pub const OVERLAP_MS: i64 = 5 * DAY_MS;
/// The longest window one request asks for; also the first sync's window.
pub const MAX_WINDOW_MS: i64 = 90 * DAY_MS;

/// Sync bookkeeping for one connection.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SyncState {
    /// End of the last successful sync, Unix ms.
    pub last_sync_ms: Option<i64>,
    /// UTC day number (`ms / DAY_MS`) that `calls_today` counts.
    pub calls_day: i64,
    pub calls_today: u32,
}

impl SyncState {
    /// Whether app start should sync this connection.
    pub fn due_on_start(&self, now_ms: i64) -> bool {
        self.last_sync_ms
            .is_none_or(|last| now_ms - last > STALE_AFTER_MS)
    }

    /// Calls left today.
    pub fn calls_left(&self, now_ms: i64) -> u32 {
        if self.calls_day == now_ms.div_euclid(DAY_MS) {
            MAX_CALLS_PER_DAY.saturating_sub(self.calls_today)
        } else {
            MAX_CALLS_PER_DAY
        }
    }

    /// Counts one provider call, or refuses when today's budget is spent.
    pub fn take_call(&mut self, now_ms: i64) -> Result<(), BankError> {
        let today = now_ms.div_euclid(DAY_MS);
        if self.calls_day != today {
            self.calls_day = today;
            self.calls_today = 0;
        }
        if self.calls_today >= MAX_CALLS_PER_DAY {
            return Err(BankError::QuotaReached);
        }
        self.calls_today += 1;
        Ok(())
    }

    /// The `(since, until)` window for a sync now: 5 days before the last sync, never more
    /// than 90 days back; 90 days on the first sync.
    pub fn window(&self, now_ms: i64) -> (i64, i64) {
        let floor = now_ms - MAX_WINDOW_MS;
        let since = match self.last_sync_ms {
            Some(last) => (last - OVERLAP_MS).max(floor),
            None => floor,
        };
        (since.min(now_ms), now_ms)
    }

    /// Records a successful sync that ended at `now_ms`.
    pub fn synced(&mut self, now_ms: i64) {
        self.last_sync_ms = Some(now_ms);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Dewey: `PLG.BNK.610.101.DSK`
    #[test]
    fn plg_bnk_610_101_sync_schedule_within_provider_limits() {
        let start = 20_000 * DAY_MS + 3 * HOUR_MS;
        let mut s = SyncState::default();

        // First sync: due at start, pulls exactly 90 days.
        assert!(s.due_on_start(start));
        assert_eq!(s.window(start), (start - MAX_WINDOW_MS, start));

        // Six calls a day, then refused; the budget resets the next UTC day.
        for _ in 0..MAX_CALLS_PER_DAY {
            s.take_call(start).unwrap();
        }
        assert_eq!(s.calls_left(start), 0);
        assert_eq!(s.take_call(start + HOUR_MS), Err(BankError::QuotaReached));
        let tomorrow = start + DAY_MS;
        assert_eq!(s.calls_left(tomorrow), MAX_CALLS_PER_DAY);
        s.take_call(tomorrow).unwrap();
        assert_eq!(s.calls_today, 1);

        // After a sync: not due again until 12 hours have passed.
        s.synced(start);
        assert!(!s.due_on_start(start + 11 * HOUR_MS));
        assert!(s.due_on_start(start + 13 * HOUR_MS));

        // Later windows start 5 days before the last sync...
        let later = start + 2 * DAY_MS;
        assert_eq!(s.window(later), (start - OVERLAP_MS, later));
        // ...and never ask for more than 90 days, however long the app was closed.
        let much_later = start + 400 * DAY_MS;
        let (since, until) = s.window(much_later);
        assert_eq!(until - since, MAX_WINDOW_MS);
    }
}
