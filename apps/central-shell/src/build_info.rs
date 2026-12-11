//! Compile-time release identity (app SemVer + optional batch stamp).

use db_core::release_stamp::format_app_and_batch_label;

pub const APP_SEMVER: &str = env!("CARGO_PKG_VERSION");
pub const RELEASE_BATCH_STAMP: &str = env!("CENTRAL_RELEASE_STAMP");

pub fn release_batch_stamp() -> &'static str {
    RELEASE_BATCH_STAMP
}

pub fn settings_version_label() -> String {
    format_app_and_batch_label(APP_SEMVER, RELEASE_BATCH_STAMP)
}

/// Identity used for update checks (batch stamp when the build carries one).
pub fn running_release_identity() -> String {
    if RELEASE_BATCH_STAMP == "dev" {
        APP_SEMVER.to_string()
    } else {
        RELEASE_BATCH_STAMP.to_string()
    }
}

pub fn cli_version_line() -> String {
    if RELEASE_BATCH_STAMP == "dev" {
        format!("central {APP_SEMVER}")
    } else {
        let batch = if RELEASE_BATCH_STAMP.starts_with('v') {
            RELEASE_BATCH_STAMP.to_string()
        } else {
            format!("v{RELEASE_BATCH_STAMP}")
        };
        format!("central {APP_SEMVER} (batch {batch})")
    }
}
