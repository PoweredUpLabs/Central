//! CNTRL-F-240: the Windows script that shows the saved vault key.
#![cfg(windows)]

use std::process::Command;

use vault_keys::{windows_credential_target, windows_recovery_script, KeyringStore, SecretStore};

fn run(script: &str) -> String {
    let out = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .output()
        .unwrap();
    assert!(
        out.status.success() && out.stderr.is_empty(),
        "script failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

#[test]
fn cntrl_f_240_script_reads_one_entry_and_stays_local() {
    let script = windows_recovery_script("it's.central");
    assert!(script.contains("$target = 'it''s.central'"));
    assert!(!script.contains("{{"));
    for banned in [
        "Add-Type", // compiles through temp files
        "Clipboard",
        "Invoke-",
        "Net.",
        "Out-File",
        "Set-Content",
        "CredEnumerate",
    ] {
        assert!(!script.contains(banned), "script must not use {banned}");
    }
}

/// Uses a throwaway Credential Manager entry with a random name, never the vault key's.
///
/// ```text
/// cargo test -p vault-keys --test cntrl_f_240_windows_script -- --ignored
/// ```
#[test]
#[ignore = "writes a throwaway entry to the real Windows Credential Manager"]
fn cntrl_f_240_script_prints_a_throwaway_entry() {
    struct Cleanup(String);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = KeyringStore::new().delete(&self.0);
        }
    }

    let store = KeyringStore::new();
    let entry = Cleanup(format!("central-test-{:032x}", rand::random::<u128>()));
    let script = windows_recovery_script(&windows_credential_target(&entry.0));
    let missing = "No saved vault key was found for this Windows user.";
    assert_eq!(run(&script), missing);

    // Not a real key: twelve test words.
    let words = "one two three four five six seven eight nine ten eleven twelve";
    store.put(&entry.0, words.as_bytes()).unwrap();
    assert_eq!(run(&script), words);

    store.delete(&entry.0).unwrap();
    assert_eq!(store.get(&entry.0).unwrap(), None);
    assert_eq!(run(&script), missing);
}
