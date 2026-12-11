//! Bank secrets (`PLG.BNK.610.401.DSK`): a SimpleFIN Access URL, or Plaid keys and access token.
//! They go through the host's secret store, which Central's shell backs with the OS secret store
//! (`vault-keys::SecretStore`), and never into an object property, a log line or a sync payload.
//! The Connector object keeps only the secret's name.
//!
//! The plugin may depend only on `central-plugin-sdk`, so it reaches the store through
//! [`Host::secret`] and [`Host::set_secret`]; the host prefixes the plugin id.

use central_plugin_sdk::Host;

use super::BankError;

/// The secret's name for one connection, as the plugin asks for it.
pub fn secret_name(connection_id: &str) -> String {
    format!("bank.{connection_id}")
}

pub fn store(host: &dyn Host, connection_id: &str, value: &str) -> Result<(), BankError> {
    if value.is_empty() {
        return Err(BankError::Secret("nothing to store".into()));
    }
    host.set_secret(&secret_name(connection_id), value)
        .map_err(|e| BankError::Secret(e.to_string()))
}

pub fn read(host: &dyn Host, connection_id: &str) -> Result<Option<String>, BankError> {
    host.secret(&secret_name(connection_id))
        .map_err(|e| BankError::Secret(e.to_string()))
}

/// Removes the secret. The SDK's `set_secret` with an empty value deletes it.
pub fn delete(host: &dyn Host, connection_id: &str) -> Result<(), BankError> {
    host.set_secret(&secret_name(connection_id), "")
        .map_err(|e| BankError::Secret(e.to_string()))
}
