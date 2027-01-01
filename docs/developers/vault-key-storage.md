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

- **Vault key** — `central.account.phrase.<id>` in the OS credential store. `<id>` is the
  first 16 characters of the vault account's public key, so each vault on a device keeps its
  own key (CNTRL-F-312). It is not secret. Older versions used one shared entry,
  `central.account.phrase`; Central still reads it when its key belongs to the vault being
  opened. Central never moves or overwrites it; only forgetting that same key removes it.
- **Device keys, app-lock verifier, PIN salt** — passphrase-sealed file under the host
  **state** directory (`device.secrets`), e.g. `$XDG_STATE_HOME/central/state/` on Linux
  or `%LOCALAPPDATA%\Central\state\` on Windows, never under the vault folder.
  A vault folder not named `vault` keeps its state beside it in `<folder name>.host-state`.
  If a new vault is made where another one was, the old file is kept as `device.secrets.old-1`
  (CNTRL-B-018), because it may have the only copy of that vault's space keys.

## Recovery

Central and Powered Up Labs **cannot** read or restore a vault key. Central has no copy,
and there is no escrow, server copy, or team backup. If the key was saved in this device's
own key store, Central shows the steps to find it there. If it isn't there, it can't be
recovered. If the OS credential entry is missing, the app shows the vault key entry screen
(restore flow).

The recovery title and text are constants in `crates/ui-bridge/src/key_recovery.rs`, as in the
Figma frames:

> **Recover your vault key**
>
> If you set up key saving on this device, your vault key should be in the place below.
>
> If it isn't there, we can't recover it.

"I've lost my vault key" on the vault key screen (also reached from the lock screen) opens a
dialog, and "See the steps" opens the recovery screen (`apps/central-shell/ui/onboarding/recover-key.slint`,
`SHL.SET.050.004`). When there are no steps, the screen shows only the reason.

A vault wipe or `--reset-vault` does **not** delete the credential-manager entry unless
the user removes it separately in system settings.

## Finding a saved key (CNTRL-F-240)

`key_recovery` in `crates/ui-bridge/src/key_recovery.rs` returns the steps for the system
the build runs on. Each build shows only its own system's steps, with no picker. Entry names come from the constants the stores save with, and the result
never holds the key.

| System | Where | Entry |
|---|---|---|
| macOS | Keychain Access, `login` keychain | Name `central`, account `central.account.phrase.<id>` |
| Linux (GNOME) | Passwords and Keys, `Login` keyring | `central:central.account.phrase.<id>` |
| Windows | Credential Manager, Windows Credentials, Generic Credentials | `central.account.phrase.<id>.central` |

An old key may still be under the name without `.<id>`. The app names the entry it found.
If the key store can't be read, it names the new one.

**macOS**

1. Open Keychain Access.
2. Choose the `login` keychain.
3. Search for `central` and open the entry whose account is `central.account.phrase.<id>`.
4. Turn on **Show password** and enter the Mac password.
5. Copy the 12 words and paste them into "Open your vault with its key".

**Linux (GNOME)**

1. Open Passwords and Keys.
2. Unlock the `Login` keyring.
3. Right-click `central:central.account.phrase.<id>` and choose **Properties**.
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

## Forgetting the saved key (CNTRL-F-283)

`db_core::key_choice::forget_saved_key` removes this vault's key from the OS store, Central's
sealed file and the old file next to the vault. The vault and other vaults' keys are not
changed. The device also stops saving that key, so Central asks for it at each start. If a
copy may be left, it returns an error for the app to show.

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

The key moves from the old file to its own entry in the OS store when that entry is empty. It is deleted from
the old file only when the saved key is the same. If the store holds a different key, the old
file keeps its own.

When the vault folder is gone but this file is still there, a new vault renames it to
`{vault}.secrets.old-1` (then `.old-2`, and so on), the same idea as `device.secrets.old-*` in
the host state folder (CNTRL-B-020). The file is never deleted.

## Related code

- `VaultManager::init_or_load` — `crates/db-core/src/vault.rs`
- Onboarding create/restore — `crates/ui-bridge/src/settings.rs`
- Recovery steps — `crates/ui-bridge/src/key_recovery.rs`
- Tests — `crates/vault-keys/tests/eng_syn_240.rs`,
  `crates/vault-keys/tests/cntrl_f_240_windows_script.rs`, `crates/db-core/tests/eng_syn_240_205.rs`