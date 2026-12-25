//! The vault's own name (CNTRL-F-167). Separate from the names of the Spaces inside it.
//!
//! Kept on the account settings object, so every device of the account shares it.

use std::collections::BTreeMap;
use std::path::Path;

use rusqlite::{Connection, OpenFlags, OptionalExtension};

use crate::profile::check_name;
use crate::store::account::ACCOUNT_SPACE_ID;
use crate::types::{ObjectType, PropertyValue};
use crate::vault::{VaultError, VaultManager};

pub const ACCOUNT_SETTINGS_ID: &str = "account-settings";
pub const VAULT_NAME_KEY: &str = "vault_name";

impl VaultManager {
    /// The saved vault name, or `None` for a vault nobody has named.
    pub fn vault_name(&self) -> Result<Option<String>, VaultError> {
        Ok(self
            .get_object(ACCOUNT_SETTINGS_ID)?
            .and_then(|doc| name_in(doc.public_properties.get(VAULT_NAME_KEY))))
    }

    pub fn set_vault_name(&self, name: &str) -> Result<(), VaultError> {
        let name = check_name(name)?;
        if self.get_object(ACCOUNT_SETTINGS_ID)?.is_none() {
            self.create_object_with_id(
                ACCOUNT_SETTINGS_ID,
                ACCOUNT_SPACE_ID,
                ObjectType::Custom("system/account-settings".into()),
                "Account settings",
                None,
            )?;
        }
        self.set_property_value(
            ACCOUNT_SETTINGS_ID,
            VAULT_NAME_KEY,
            PropertyValue::Text(name.to_string()),
            true,
        )?;
        Ok(())
    }
}

/// Reads the name of the vault in `vault_dir` without opening the vault or needing its key,
/// for screens shown while the key is entered and checked. `None` when there is no vault
/// there or it has no name.
pub fn read_vault_name(vault_dir: &Path) -> Result<Option<String>, VaultError> {
    let db = vault_dir.join("vault.sqlite");
    if !db.is_file() {
        return Ok(None);
    }
    let sql = |err: rusqlite::Error| VaultError::InvalidInput(format!("read vault name: {err}"));
    let conn = Connection::open_with_flags(db, OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(sql)?;
    let props: Option<String> = conn
        .query_row(
            "SELECT public_props_json FROM objects WHERE id = ?1",
            [ACCOUNT_SETTINGS_ID],
            |row| row.get(0),
        )
        .optional()
        .map_err(sql)?;
    let Some(props) = props else {
        return Ok(None);
    };
    let props: BTreeMap<String, PropertyValue> = serde_json::from_str(&props)?;
    Ok(name_in(props.get(VAULT_NAME_KEY)))
}

fn name_in(value: Option<&PropertyValue>) -> Option<String> {
    value
        .and_then(PropertyValue::as_text)
        .filter(|name| !name.is_empty())
        .map(str::to_string)
}
