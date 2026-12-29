//! Change store, migrations, projection rebuild, and integrity.

pub mod account;
pub mod at_rest;
pub mod backup;
pub mod changes;
pub mod crash;
pub mod encrypt_existing;
pub mod integrity;
pub mod lock;
pub mod migrate;
pub mod projection;
pub mod seal;
pub(crate) mod seal_leftovers;
pub mod side_file;
pub mod vault_api;
pub mod vault_crypto_api;

pub use account::{heads_digest, Envelope, VaultCryptoState, ACCOUNT_SPACE_ID};
pub use backup::{
    restore_backup, scheduled_backup, scheduled_backup_open, write_dated_vault_backup,
    BackupManifest, BACKUP_MANIFEST_VERSION, MANIFEST_FILE,
};
pub use changes::{set_fail_projection_after_change, ApplyReport, ChangeRecord};
pub use crash::{
    deterministic_crash_schedule, map_io, random_crash_schedule, set_abort_after_change,
    set_fail_disk_full, snapshot_vault_files, CrashStep,
};
pub use integrity::IntegrityReport;
pub use projection::{ObjectQuery, QueryPage};
