//! Encryption of `vault.sqlite` at rest (CNTRL-B-027).
//!
//! The database is a SQLCipher database: every page of tables, indexes, the
//! search index and the WAL is encrypted. Its key comes from the vault key, so
//! only the vault key opens it. The one thing kept readable is `vault.header`,
//! which names the account so the saved key can be found before the database
//! can be read. It holds no user data.

use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

use hkdf::Hkdf;
use rusqlite::{Connection, OpenFlags};
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use zeroize::{Zeroize, Zeroizing};

use crate::vault::VaultError;
use crate::vault_location::write_atomic;

pub const HEADER_FILE: &str = "vault.header";
const HEADER_VERSION: u32 = 1;
const KEY_CONTEXT: &[u8] = b"central/vault-database-key/v1";
const PLAIN_SQLITE_MAGIC: &[u8; 16] = b"SQLite format 3\0";

/// Key of one vault's database.
#[derive(Clone)]
pub struct DbKey([u8; 32]);

impl DbKey {
    pub(crate) fn derive(wrap_key: &[u8; 32]) -> Self {
        // HKDF-SHA-256, with AES-256 in SQLCipher: both are FIPS-approved algorithms.
        let mut key = [0u8; 32];
        Hkdf::<Sha256>::new(None, wrap_key)
            .expand(KEY_CONTEXT, &mut key)
            .expect("32 bytes is a valid HKDF-SHA-256 length");
        Self(key)
    }

    /// The key as SQLCipher's raw key literal, so no passphrase stretching is done.
    pub(crate) fn raw_literal(&self) -> String {
        let hexed = Zeroizing::new(hex::encode(self.0));
        format!("x'{}'", hexed.as_str())
    }

    /// Sets the key on a new connection. Must run before any other statement.
    pub(crate) fn apply(&self, conn: &Connection) -> rusqlite::Result<()> {
        let raw = Zeroizing::new(self.raw_literal());
        let pragma = Zeroizing::new(format!("PRAGMA key = \"{}\";", raw.as_str()));
        conn.execute_batch(&pragma)?;
        conn.execute_batch("PRAGMA temp_store = MEMORY; PRAGMA secure_delete = ON;")
    }
}

impl Drop for DbKey {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}

impl std::fmt::Debug for DbKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("<redacted>")
    }
}

/// True for a database written before encryption at rest.
pub fn is_plaintext_database(path: &Path) -> bool {
    let mut magic = [0u8; 16];
    File::open(path)
        .and_then(|mut file| file.read_exact(&mut magic))
        .is_ok_and(|()| &magic == PLAIN_SQLITE_MAGIC)
}

/// Whether `path` has to be opened with a key: a new database, or an encrypted one.
pub(crate) fn needs_key(path: &Path) -> bool {
    !is_plaintext_database(path)
}

/// Opens the database of a closed vault with this device's saved key, running no
/// migrations. For restore checks and tests.
#[doc(hidden)]
pub fn open_database(vault_dir: &Path) -> Result<Connection, VaultError> {
    let db = vault_dir.join("vault.sqlite");
    let conn = Connection::open(&db).map_err(open_error)?;
    if needs_key(&db) {
        let store = crate::key_choice::open_secret_store(vault_dir, None)?;
        crate::store::account::load_or_create_crypto(vault_dir, None, &store)?
            .database_key()
            .apply(&conn)
            .map_err(open_error)?;
    }
    Ok(conn)
}

fn open_error(err: rusqlite::Error) -> VaultError {
    VaultError::Indexer(crate::indexer::IndexerError::Sqlite(err))
}

#[derive(Serialize, Deserialize)]
struct VaultHeader {
    version: u32,
    /// Account public key, hex.
    account: String,
}

pub(crate) fn header_path(vault_dir: &Path) -> PathBuf {
    vault_dir.join(HEADER_FILE)
}

pub(crate) fn write_header(vault_dir: &Path, account: &str) -> Result<(), VaultError> {
    if header_account(vault_dir).as_deref() == Some(account) {
        return Ok(());
    }
    let header = VaultHeader {
        version: HEADER_VERSION,
        account: account.to_string(),
    };
    write_atomic(
        &header_path(vault_dir),
        &serde_json::to_vec_pretty(&header)?,
    )
}

fn header_account(vault_dir: &Path) -> Option<String> {
    let raw = fs::read(header_path(vault_dir)).ok()?;
    serde_json::from_slice::<VaultHeader>(&raw)
        .ok()
        .map(|header| header.account)
        .filter(|account| !account.is_empty())
}

/// Account named by the vault in `vault_dir`, read without its key.
pub(crate) fn account_without_key(vault_dir: &Path) -> Option<String> {
    let db = vault_dir.join("vault.sqlite");
    if !db.is_file() {
        return None;
    }
    if needs_key(&db) {
        return header_account(vault_dir);
    }
    Connection::open_with_flags(db, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .and_then(|conn| {
            conn.query_row(
                "SELECT owner_pubkey FROM spaces WHERE space_id = ?1",
                [crate::store::account::ACCOUNT_SPACE_ID],
                |row| row.get::<_, String>(0),
            )
        })
        .ok()
        .filter(|account| !account.is_empty())
}
