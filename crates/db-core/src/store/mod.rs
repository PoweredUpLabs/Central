//! Change store, migrations, projection rebuild, and integrity.

pub mod changes;
pub mod integrity;
pub mod lock;
pub mod migrate;
pub mod projection;
pub mod vault_api;

pub use changes::{set_fail_projection_after_change, ApplyReport, ChangeRecord};
pub use integrity::IntegrityReport;
pub use projection::{ObjectQuery, QueryPage};
