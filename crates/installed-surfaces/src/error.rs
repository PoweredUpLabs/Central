use conn_anytype_mcp::AnytypeConnectorError;
use db_core::VaultError;
use hw_solana_nfc::NfcVerifyError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum InstalledSurfaceError {
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error("space not found: {0}")]
    SpaceNotFound(String),
    #[error("connector secret is empty")]
    EmptySecret,
    #[error("sealed secret is invalid")]
    InvalidSeal,
    #[error("ntag424 challenge did not match")]
    ChallengeMismatch,
    #[error("ntag424 verification failed: {0}")]
    Nfc(#[from] NfcVerifyError),
    #[error("gmail wasm guest failed: {0}")]
    Wasm(#[from] wasmtime::Error),
    #[error("gmail wasm guest rejected the mailbox")]
    GuestRejectedMailbox,
    #[error("anytype connector failed: {0}")]
    Anytype(#[from] AnytypeConnectorError),
    #[error("unexpected anytype tool result")]
    UnexpectedAnytypeTool,
    #[error("anytype connector returned no spaces")]
    NoAnytypeSpaces,
    #[error("anytype base URL is empty")]
    EmptyAnytypeUrl,
    #[error("anytype app code is empty")]
    EmptyAnytypeCode,
    #[error("custom hub name is empty")]
    EmptyHubName,
    #[error("custom hub relay is empty")]
    EmptyHubRelay,
    #[error("{0}")]
    Invalid(String),
}
