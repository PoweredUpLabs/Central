//! Steps for finding a saved vault key in this system's own key store (CNTRL-F-240).
//!
//! Nothing here holds the key: the guide says where to look, and people read the key
//! from the key store themselves. Entry names come from `vault_keys`, which saves them.

use std::path::Path;

use db_core::key_choice::saved_key_location;
use serde::{Deserialize, Serialize};
use vault_keys::{
    secret_service_label, windows_credential_target, windows_recovery_script, VaultKeyLocation,
    OS_STORE_SERVICE,
};

use crate::settings::SettingsError;

/// Title over the recovery steps (Figma frames 771:16478, 771:16538 and 771:16598).
pub const KEY_RECOVERY_TITLE: &str = "Recover your vault key";
/// Text between the title and the steps; the meaning was settled by Powerline 2026-12-25.
pub const KEY_RECOVERY_TEXT: &str =
    "If you set up key saving on this device, your vault key should be in the place below.";
/// Said under [`KEY_RECOVERY_TEXT`].
pub const KEY_RECOVERY_WARNING: &str = "If it isn't there, we can't recover it.";

/// Systems the guide tells apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RecoverySystem {
    MacOs,
    LinuxGnome,
    LinuxKde,
    /// Any other Linux desktop.
    LinuxOther,
    Windows,
}

impl RecoverySystem {
    /// The system this build runs on; the app shows only its steps.
    pub fn current() -> Self {
        if cfg!(target_os = "windows") {
            Self::Windows
        } else if cfg!(target_os = "macos") {
            Self::MacOs
        } else {
            Self::from_linux_desktop(&std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default())
        }
    }

    /// `desktop` is `XDG_CURRENT_DESKTOP`: names separated by colons, like `ubuntu:GNOME`.
    fn from_linux_desktop(desktop: &str) -> Self {
        let is = |name: &str| desktop.split(':').any(|d| d.eq_ignore_ascii_case(name));
        if is("KDE") {
            Self::LinuxKde
        } else if is("GNOME") {
            Self::LinuxGnome
        } else {
            Self::LinuxOther
        }
    }
}

/// How to find the saved vault key on one system.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyRecoveryGuide {
    pub system: RecoverySystem,
    /// Sub-heading over the steps: the system and the app that holds the key.
    pub place: String,
    /// Where the key is inside that app.
    pub stored_in: String,
    /// Exact name of the entry that holds the key.
    pub entry_name: String,
    /// Account on the entry, where the system shows one.
    pub account: Option<String>,
    /// Steps in order.
    pub steps: Vec<String>,
    /// Script the steps ask people to copy and run (Windows only).
    pub script: Option<String>,
}

/// Why the key is not in this system's key store.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NotInKeyStoreReason {
    /// Central keeps it in its own sealed file on this device, which no steps can open.
    KeptInCentralsFile,
    /// The key is not saved on this device: saving was turned off, or the entry is gone.
    NoSavedKey,
}

/// What the app can tell someone who lost their vault key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum KeyRecovery {
    /// The key is in this system's key store; follow the steps.
    Steps(KeyRecoveryGuide),
    /// The key store could not be read (it may be locked), so the key may or may not be there.
    CouldNotCheck(KeyRecoveryGuide),
    NotInKeyStore(NotInKeyStoreReason),
    /// The key is, or may be, in the key store, but there are no steps for this system yet.
    StepsNotAvailableYet(RecoverySystem),
}

impl KeyRecovery {
    /// Plain sentence for this result.
    pub fn message(&self) -> &'static str {
        match self {
            Self::Steps(_) => "Your vault key is saved in this system's key store.",
            Self::CouldNotCheck(_) => {
                "Central couldn't check this system's key store. Your vault key may still be there."
            }
            Self::NotInKeyStore(NotInKeyStoreReason::KeptInCentralsFile) => {
                "Your vault key is not in this system's key store. Central keeps it in its own sealed file on this device, so there are no steps to find it."
            }
            Self::NotInKeyStore(NotInKeyStoreReason::NoSavedKey) => {
                "Your vault key is not in this system's key store. No saved key was found on this device."
            }
            Self::StepsNotAvailableYet(_) => "Steps are not available for this system yet.",
        }
    }
}

/// Recovery result for the vault in `data_dir` on this device.
pub fn key_recovery(data_dir: &Path) -> Result<KeyRecovery, SettingsError> {
    let (location, entry) = saved_key_location(data_dir)?;
    Ok(key_recovery_for(
        RecoverySystem::current(),
        location,
        &entry,
    ))
}

/// Recovery result for a key saved at `location` on `system`, under the name `saved_as`.
pub fn key_recovery_for(
    system: RecoverySystem,
    location: VaultKeyLocation,
    saved_as: &str,
) -> KeyRecovery {
    let found = match location {
        VaultKeyLocation::SealedFile => {
            return KeyRecovery::NotInKeyStore(NotInKeyStoreReason::KeptInCentralsFile)
        }
        VaultKeyLocation::NotSaved => {
            return KeyRecovery::NotInKeyStore(NotInKeyStoreReason::NoSavedKey)
        }
        VaultKeyLocation::OsStore => true,
        VaultKeyLocation::OsStoreUnavailable => false,
    };
    match guide(system, saved_as) {
        Some(guide) if found => KeyRecovery::Steps(guide),
        Some(guide) => KeyRecovery::CouldNotCheck(guide),
        None => KeyRecovery::StepsNotAvailableYet(system),
    }
}

fn guide(system: RecoverySystem, account: &str) -> Option<KeyRecoveryGuide> {
    Some(match system {
        RecoverySystem::MacOs => KeyRecoveryGuide {
            system,
            place: "macOS · Keychain Access".into(),
            stored_in: "login keychain".into(),
            entry_name: OS_STORE_SERVICE.into(),
            account: Some(account.into()),
            steps: vec![
                "Open Keychain Access.".into(),
                "Choose the login keychain.".into(),
                format!(
                    "Search for {OS_STORE_SERVICE} and open the entry whose account is {account}."
                ),
                "Turn on Show password and enter your Mac password.".into(),
                "Copy the 12 words and paste them into \"Open your vault with its key\".".into(),
            ],
            script: None,
        },
        RecoverySystem::LinuxGnome => {
            let entry_name = secret_service_label(account);
            KeyRecoveryGuide {
                system,
                place: "Linux · Passwords and Keys".into(),
                stored_in: "Login keyring".into(),
                steps: vec![
                    "Open Passwords and Keys.".into(),
                    "Unlock the Login keyring.".into(),
                    format!("Right-click {entry_name} and choose Properties."),
                    "Reveal the password.".into(),
                    "Copy the 12 words and paste them into \"Open your vault with its key\"."
                        .into(),
                ],
                entry_name,
                account: None,
                script: None,
            }
        }
        RecoverySystem::Windows => {
            let entry_name = windows_credential_target(account);
            KeyRecoveryGuide {
                system,
                place: "Windows · Credential Manager".into(),
                stored_in: "Windows Credentials, Generic Credentials".into(),
                steps: vec![
                    "Open Windows PowerShell from the Start menu.".into(),
                    "Copy the script below.".into(),
                    format!("Paste it into PowerShell and press Enter. It reads only {entry_name} and shows your 12 words."),
                    "Copy the 12 words and paste them into \"Open your vault with its key\".".into(),
                    "Close the PowerShell window.".into(),
                ],
                script: Some(windows_recovery_script(&entry_name)),
                entry_name,
                account: None,
            }
        }
        RecoverySystem::LinuxKde | RecoverySystem::LinuxOther => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAVED_AS: &str = "central.account.phrase.0123456789abcdef";

    #[test]
    fn cntrl_f_240_steps_name_the_saved_entry() {
        for (system, entry, account) in [
            (RecoverySystem::MacOs, "central", Some(SAVED_AS)),
            (
                RecoverySystem::LinuxGnome,
                "central:central.account.phrase.0123456789abcdef",
                None,
            ),
            (
                RecoverySystem::Windows,
                "central.account.phrase.0123456789abcdef.central",
                None,
            ),
        ] {
            let KeyRecovery::Steps(guide) =
                key_recovery_for(system, VaultKeyLocation::OsStore, SAVED_AS)
            else {
                panic!("expected steps for {system:?}");
            };
            assert_eq!(guide.entry_name, entry);
            assert_eq!(guide.account.as_deref(), account);
            assert_eq!(guide.steps.len(), 5);
            let named = account.unwrap_or(entry);
            assert!(guide.steps.iter().any(|s| s.contains(named)));
            assert_eq!(guide.script.is_some(), system == RecoverySystem::Windows);
            if let Some(script) = &guide.script {
                assert!(script.contains(&format!("$target = '{entry}'")));
            }
            assert_eq!(
                key_recovery_for(system, VaultKeyLocation::OsStoreUnavailable, SAVED_AS),
                KeyRecovery::CouldNotCheck(guide)
            );
        }
    }

    #[test]
    fn cntrl_f_240_says_when_the_key_is_not_in_the_key_store() {
        for system in [
            RecoverySystem::MacOs,
            RecoverySystem::LinuxGnome,
            RecoverySystem::LinuxKde,
            RecoverySystem::LinuxOther,
            RecoverySystem::Windows,
        ] {
            for (location, reason) in [
                (
                    VaultKeyLocation::SealedFile,
                    NotInKeyStoreReason::KeptInCentralsFile,
                ),
                (VaultKeyLocation::NotSaved, NotInKeyStoreReason::NoSavedKey),
            ] {
                let result = key_recovery_for(system, location, SAVED_AS);
                assert_eq!(result, KeyRecovery::NotInKeyStore(reason));
                assert!(result.message().contains("not in this system's key store"));
            }
        }
    }

    #[test]
    fn cntrl_f_240_linux_desktops() {
        let system = RecoverySystem::from_linux_desktop;
        assert_eq!(system("ubuntu:GNOME"), RecoverySystem::LinuxGnome);
        assert_eq!(system("KDE"), RecoverySystem::LinuxKde);
        assert_eq!(system("Hyprland"), RecoverySystem::LinuxOther);
        assert_eq!(system(""), RecoverySystem::LinuxOther);
        for system in [RecoverySystem::LinuxKde, RecoverySystem::LinuxOther] {
            assert_eq!(
                key_recovery_for(system, VaultKeyLocation::OsStore, SAVED_AS),
                KeyRecovery::StepsNotAvailableYet(system)
            );
        }
    }
}
