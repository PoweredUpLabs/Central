//! The vault's own name (CNTRL-F-167). Separate from the names of the Spaces inside it.
//!
//! Kept on the account settings object, so every device of the account shares it.
//! Read it from an opened vault only: before the key is accepted no screen may show it
//! (CNTRL-F-274).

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

fn name_in(value: Option<&PropertyValue>) -> Option<String> {
    value
        .and_then(PropertyValue::as_text)
        .filter(|name| !name.is_empty())
        .map(str::to_string)
}
