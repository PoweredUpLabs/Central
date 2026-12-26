# Vault key storage (CNTRL-F-080)

> **Dewey (proposed):** `ENG.SYN.240.205.COR` — vault key in the OS credential manager,
> separate from vault data.

Central never stores the 12-word **vault key** inside the vault data directory,
Automerge, SQLite, or sync. Saving the key on this device is a **choice** made when a vault
is created, **on by default** (decided by Powerline, 2026-12-25; the create vault switch is
built separately under CNTRL-F-240):

- **On** — the key is saved in the OS credential manager below.
- **Off** — the key is not saved on this device. Central asks for it each time it starts,
  and there is nothing on the device to recover.

The backend on Windows, macOS and Linux is the **OS credential manager**:

| OS | Backend |
|---|---|
| Windows 11 | Windows Credential Manager (`keyring` crate) |
| macOS | Keychain, `login` keychain (`keyring` crate). Not yet run on a Mac |
| Linux | Freedesktop Secret Service (same API as plugin secrets) |

Implementation lives in `crates/vault-keys` (`PartitionedSecretStore` in
`src/credential.rs`):

- **Vault key** — `central.account.phrase` in the OS credential store.
- **Device keys, app-lock verifier, PIN salt** — passphrase-sealed file under the host
  **state** directory (`device.secrets`), e.g. `$XDG_STATE_HOME/central/state/` on Linux
  or `%LOCALAPPDATA%\Central\state\` on Windows, never under the vault folder.

## Recovery

Central and Powered Up Labs **cannot** read or restore a vault key. Central has no copy,
and there is no escrow, server copy, or team backup. If the key was saved in this device's
own key store, Central shows the steps to find it there. If it isn't there, it can't be
recovered. If the OS credential entry is missing, the app shows the vault key entry screen
(restore flow).

The recovery title and text are constants in `crates/ui-bridge/src/key_recovery.rs` (draft
text; the meaning is settled):

> **Recover your key**
>
> If you set up key saving on this device, your key should be in the place below. If it
> isn't there, we can't recover it.

A vault wipe or `--reset-vault` does **not** delete the credential-manager entry unless
the user removes it separately in system settings.

## Finding a saved key (CNTRL-F-240)

`key_recovery` in `crates/ui-bridge/src/key_recovery.rs` returns the steps for the system
the build runs on. Each build shows only its own system's steps, with no picker. No screen
shows them yet. Entry names come from the constants the stores save with, and the result
never holds the key.

| System | Where | Entry |
|---|---|---|
| macOS | Keychain Access, `login` keychain | Name `central`, account `central.account.phrase` |
| Linux (GNOME) | Passwords and Keys, `Login` keyring | `central:central.account.phrase` |
| Windows | Credential Manager, Windows Credentials, Generic Credentials | `central.account.phrase.central` |

**macOS**

1. Open Keychain Access.
2. Choose the `login` keychain.
3. Search for `central` and open the entry whose account is `central.account.phrase`.
4. Turn on **Show password** and enter the Mac password.
5. Copy the 12 words and paste them into "Open your vault with its key".

**Linux (GNOME)**

1. Open Passwords and Keys.
2. Unlock the `Login` keyring.
3. Right-click `central:central.account.phrase` and choose **Properties**.
4. Reveal the password.
5. Copy the 12 words and paste them into "Open your vault with its key".

KDE and other Linux desktops have no steps yet; the result says so.

**Windows**

Credential Manager lists the entry but can't show the password, so the steps use a script.

1. Open Windows PowerShell from the Start menu.
2. Copy the script.
3. Paste it into PowerShell and press Enter.
4. Copy the 12 words and paste them into "Open your vault with its key".
5. Close the PowerShell window.

The script is `crates/vault-keys/src/read-vault-key.ps1`, with the entry name filled in by
`windows_recovery_script`. It reads that one entry for the signed-in Windows user and prints
it. It uses no network, clipboard or files.

The result tells these apart, from whether each store has a key and never the key itself:

- **Saved in the system key store** — the steps above.
- **Saved only in Central's sealed file** (see the fallback below) — no steps can find it.
- **Not saved on this device** — saving is off or the entry is gone; nothing to recover.
- **Key store couldn't be read**, for example because it is locked — says so, and still
  gives the steps.

Opening the secret stores never creates or saves a new key. An old vault that still has its
key in the sibling `{vault}.secrets` file has that key moved into the key store on open.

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
- Recovery steps — `crates/ui-bridge/src/key_recovery.rs`
- Tests — `crates/vault-keys/tests/eng_syn_240.rs`,
  `crates/vault-keys/tests/cntrl_f_240_windows_script.rs`, `crates/db-core/tests/eng_syn_240_205.rs`