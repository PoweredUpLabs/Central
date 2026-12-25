# Vault key storage (CNTRL-F-080)

> **Dewey (proposed):** `ENG.SYN.240.205.COR` — vault key in the OS credential manager,
> separate from vault data.

Central never stores the 12-word **vault key** inside the vault data directory,
Automerge, SQLite, or sync. On Windows and Linux 0.1.0 builds, the default backend is
the **OS credential manager**:

| OS | Backend |
|---|---|
| Windows 11 | Windows Credential Manager (`keyring` crate) |
| Linux | Freedesktop Secret Service (same API as plugin secrets) |

Implementation lives in `crates/vault-keys` (`PartitionedSecretStore` in
`src/credential.rs`):

- **Vault key** — `central.account.phrase` in the OS credential store.
- **Device keys, app-lock verifier, PIN salt** — passphrase-sealed file under the host
  **state** directory (`device.secrets`), e.g. `$XDG_STATE_HOME/central/state/` on Linux
  or `%LOCALAPPDATA%\Central\state\` on Windows, never under the vault folder.

## No recovery

Central and Powered Up Labs **cannot** read or restore a vault key. There is no escrow,
server copy, or team backup. If the OS credential entry is missing, the app shows the
vault key entry screen (restore flow); it never offers “recover my key”.

A vault wipe or `--reset-vault` does **not** delete the credential-manager entry unless
the user removes it separately in system settings.

## Headless / CI fallback

When the OS credential daemon is unavailable (typical in CI), Central seals the vault key
in `vault-key.secrets` under the same host state directory. That file is still outside vault
data; desktop installs with a running keyring use the OS store instead.

## Tests never use the real key

The OS store is off until a Central program calls `vault_keys::use_real_profile()` as the
first line of its `main`. Tests never run that `main`, so they get `vault-key.secrets` in
their own temporary folder, an empty plugin settings folder and no OS store for plugin
secrets. No environment variable is needed. Don't call `use_real_profile()` anywhere else;
`crates/vault-keys/tests/cntrl_b_009.rs` fails if you do.

A hands-on test of the OS store must be `#[ignore]` and use an entry name that starts with
`central-test-`.

## Old `{vault}.secrets` files

The key moves from the old file to the OS store when the store has none. It is deleted from
the old file only when the saved key is the same. If the store holds a different key, the old
file keeps its own.

## Related code

- `VaultManager::init_or_load` — `crates/db-core/src/vault.rs`
- Onboarding create/restore — `crates/ui-bridge/src/settings.rs`
- Tests — `crates/vault-keys/tests/eng_syn_240.rs`, `crates/db-core/tests/eng_syn_240_205.rs`