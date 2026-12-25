//! Who may use this person's own saved keys and settings (`ENG.SYN.240.205.COR`).
//!
//! Off by default: the OS key store refuses Central's entries, and settings go to an
//! empty temporary folder. A Central program turns it on first thing in `main`. Tests
//! never run that `main`, so they can't reach the real ones.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

#[cfg(any(windows, target_os = "macos", target_os = "linux"))]
use crate::seal::KeyError;

/// Start of the names a hands-on test may use in the real OS key store.
pub const TEST_ENTRY_PREFIX: &str = "central-test-";

static REAL_PROFILE: AtomicBool = AtomicBool::new(false);

/// Lets this process use the person's saved keys and settings. Only for the `main` of a
/// Central program; the `cntrl_b_009` tests check that nothing else calls it.
pub fn use_real_profile() {
    REAL_PROFILE.store(true, Ordering::SeqCst);
}

pub fn real_profile_in_use() -> bool {
    REAL_PROFILE.load(Ordering::SeqCst)
}

/// Settings folder for a process that may not use the real one. Different for every
/// process, and not created until something is saved in it.
pub fn isolated_profile_dir() -> PathBuf {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_nanos());
        std::env::temp_dir().join(format!("central-isolated-{}-{nanos}", std::process::id()))
    })
    .clone()
}

#[cfg(any(windows, target_os = "macos", target_os = "linux"))]
pub(crate) fn check_os_entry(name: &str) -> Result<(), KeyError> {
    if real_profile_in_use() || name.starts_with(TEST_ENTRY_PREFIX) {
        return Ok(());
    }
    Err(KeyError::Store(
        "the real OS key store is off outside the Central app".into(),
    ))
}
