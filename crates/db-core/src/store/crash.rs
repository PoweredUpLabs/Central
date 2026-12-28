//! Crash and disk-full hardening helpers (sprint 53).
//!
//! Committed Automerge changes survive process death (`kill -9`). In-flight
//! uncommitted transactions are lost by design — SQLite rolls them back on
//! reopen. Disk-full writes surface as [`VaultError::DiskFull`] and leave the
//! previous projection readable.

use std::cell::Cell;
use std::io;
use std::path::Path;

use rusqlite::Connection;

use crate::vault::VaultError;

thread_local! {
    /// Test-only: force the next persist path to report disk full and roll back.
    static FAIL_DISK_FULL: Cell<bool> = const { Cell::new(false) };
    /// Test-only: after inserting a change, panic/abort the transaction without commit.
    static ABORT_AFTER_CHANGE: Cell<bool> = const { Cell::new(false) };
}

/// Enable/disable the disk-full injection hook (tests only).
pub fn set_fail_disk_full(fail: bool) {
    FAIL_DISK_FULL.with(|c| c.set(fail));
}

pub fn fail_disk_full_enabled() -> bool {
    FAIL_DISK_FULL.with(|c| c.get())
}

/// Enable/disable mid-write abort injection (tests only).
pub fn set_abort_after_change(abort: bool) {
    ABORT_AFTER_CHANGE.with(|c| c.set(abort));
}

pub fn abort_after_change_enabled() -> bool {
    ABORT_AFTER_CHANGE.with(|c| c.get())
}

/// Map an I/O error to [`VaultError::DiskFull`] when the OS reports no space.
pub fn map_io(err: io::Error) -> VaultError {
    if err.kind() == io::ErrorKind::StorageFull
        || err.raw_os_error() == Some(28) // ENOSPC on Linux
        || err.to_string().to_ascii_lowercase().contains("no space")
    {
        VaultError::DiskFull
    } else {
        VaultError::Io(err)
    }
}

/// Checkpoint the WAL so on-disk files reflect every committed transaction.
pub fn checkpoint_wal(conn: &Connection) -> Result<(), VaultError> {
    conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")
        .map_err(|e| VaultError::InvalidInput(format!("wal checkpoint: {e}")))?;
    Ok(())
}

/// Deterministic crash-schedule steps used by the always-on subset of fuzz tests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CrashStep {
    WriteObject,
    Checkpoint,
    SimulatedKill,
    DiskFullWrite,
}

/// A short fixed schedule exercised by CI (fast). Random longer schedules use
/// [`random_crash_schedule`] behind `#[ignore]`.
pub fn deterministic_crash_schedule() -> Vec<CrashStep> {
    vec![
        CrashStep::WriteObject,
        CrashStep::WriteObject,
        CrashStep::Checkpoint,
        CrashStep::DiskFullWrite,
        CrashStep::WriteObject,
        CrashStep::SimulatedKill,
    ]
}

/// Build a random crash schedule of `len` steps (debug / ignored tests).
pub fn random_crash_schedule(len: usize, seed: u64) -> Vec<CrashStep> {
    let mut state = seed;
    let mut out = Vec::with_capacity(len);
    for _ in 0..len {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        out.push(match state % 4 {
            0 => CrashStep::WriteObject,
            1 => CrashStep::Checkpoint,
            2 => CrashStep::DiskFullWrite,
            _ => CrashStep::SimulatedKill,
        });
    }
    out
}

/// Copy vault files as they exist on disk right now (including WAL), simulating
/// the durable state a hard kill would leave for a subsequent reopen.
pub fn snapshot_vault_files(src: &Path, dest: &Path) -> Result<(), VaultError> {
    std::fs::create_dir_all(dest).map_err(map_io)?;
    for name in [
        "vault.sqlite",
        "vault.sqlite-wal",
        "vault.sqlite-shm",
        crate::store::at_rest::HEADER_FILE,
        "automerge_actor.json",
    ] {
        let from = src.join(name);
        if from.exists() {
            std::fs::copy(&from, dest.join(name)).map_err(map_io)?;
        }
    }
    let am = src.join("automerge");
    if am.is_dir() {
        copy_dir(&am, &dest.join("automerge"))?;
    }
    let cas = src.join("cas");
    if cas.is_dir() {
        copy_dir(&cas, &dest.join("cas"))?;
    }
    // Sibling sealed secrets store.
    crate::store::account::copy_vault_secrets(src, dest).ok();
    Ok(())
}

fn copy_dir(src: &Path, dest: &Path) -> Result<(), VaultError> {
    std::fs::create_dir_all(dest).map_err(map_io)?;
    for entry in std::fs::read_dir(src).map_err(map_io)? {
        let entry = entry.map_err(map_io)?;
        let to = dest.join(entry.file_name());
        if entry.file_type().map_err(map_io)?.is_dir() {
            copy_dir(&entry.path(), &to)?;
        } else if entry.file_type().map_err(map_io)?.is_file() {
            std::fs::copy(entry.path(), to).map_err(map_io)?;
        }
    }
    Ok(())
}
