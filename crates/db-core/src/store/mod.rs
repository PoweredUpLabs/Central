//! Change store, migrations, projection rebuild, and integrity.

pub mod account;
pub mod changes;
pub mod integrity;
pub mod lock;
pub mod migrate;
pub mod projection;
pub mod seal;
pub mod vault_api;
pub mod vault_crypto_api;

pub use account::{heads_digest, Envelope, VaultCryptoState, ACCOUNT_SPACE_ID};
pub use changes::{set_fail_projection_after_change, ApplyReport, ChangeRecord};
pub use integrity::IntegrityReport;
pub use projection::{ObjectQuery, QueryPage};
