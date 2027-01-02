//! Dewey: `SHL.SET.240.202.DSK`: choosing the vault folder and moving a vault (CNTRL-F-167).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Once;

use db_core::vault_location::{
    check_new_vault_folder, is_unfinished_copy, move_vault, move_vault_with, save_vault_dir,
    saved_vault_dir, MoveHooks, MoveStep, MoveStop,
};
use db_core::{ObjectType, VaultError, VaultManager};
use vault_keys::{
    default_host_state_dir, host_device_secrets_path, PartitionedSecretStore, SecretStore,
};

const PERSONAL: &str = "space-personal-vault";

/// Keeps the vault key in a file in the temp folder, never in the real credential store.
fn use_file_keys() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| std::env::set_var("CENTRAL_VAULT_KEY_FILE_ONLY", "1"));
}

struct Setup {
    root: tempfile::TempDir,
    default_dir: PathBuf,
    vault: VaultManager,
}

impl Setup {
    fn new() -> Self {
        use_file_keys();
        let root = tempfile::tempdir().unwrap();
        let default_dir = root.path().join("home").join("vault");
        let vault = VaultManager::init_or_load(&default_dir).unwrap();
        vault
            .create_object_with_id("kept-note", PERSONAL, ObjectType::Note, "Kept", None)
            .unwrap();
        vault.set_owner_picture(b"\x89PNG\r\n\x1a\nfake").unwrap();
        store(&default_dir)
            .put("central.app.pin.salt", b"pin")
            .unwrap();
        Self {
            root,
            default_dir,
            vault,
        }
    }

    fn folder(&self, name: &str) -> PathBuf {
        self.root.path().join("other").join(name)
    }

    fn refuse(&self, folder: &Path, part: &str) {
        let before = files(self.root.path());
        for result in [
            move_vault(&self.vault, folder, &self.default_dir).map(|_| ()),
            check_new_vault_folder(&self.default_dir, folder),
        ] {
            match result {
                Err(VaultError::UnsafeVaultFolder(message)) => {
                    assert!(message.contains(part), "{message}")
                }
                other => panic!("expected a refusal for {}: {other:?}", folder.display()),
            }
        }
        assert_eq!(files(self.root.path()), before);
        self.still_in_use();
    }

    /// The original is the saved vault and still takes edits.
    fn still_in_use(&self) {
        assert_eq!(
            saved_vault_dir(&self.default_dir).unwrap(),
            self.default_dir
        );
        self.vault.update_object_title("kept-note", "Kept").unwrap();
    }
}

fn store(vault_dir: &Path) -> PartitionedSecretStore {
    PartitionedSecretStore::open(vault_dir, &default_host_state_dir(vault_dir)).unwrap()
}

/// Every file but an open vault's working files, with its bytes.
fn files(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut out = BTreeMap::new();
    for entry in fs::read_dir(root).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_str().unwrap();
        if path.is_dir() {
            out.extend(files(&path));
        } else if name != "central.lock" && !name.starts_with("vault.sqlite") {
            out.insert(path.clone(), fs::read(&path).unwrap());
        }
    }
    out
}

fn plenty(_: &Path) -> std::io::Result<u64> {
    Ok(u64::MAX)
}

fn move_stopping(
    setup: &Setup,
    folder: &Path,
    at: &dyn Fn(MoveStep) -> Result<(), MoveStop>,
) -> Result<VaultManager, VaultError> {
    let hooks = MoveHooks {
        at,
        available_space: &plenty,
    };
    move_vault_with(&setup.vault, folder, &setup.default_dir, &hooks)
}

fn assert_moved(setup: &Setup, folder: &Path, moved: &VaultManager) {
    assert_eq!(moved.data_dir(), folder);
    assert_eq!(saved_vault_dir(&setup.default_dir).unwrap(), folder);
    assert_eq!(
        moved.get_object("kept-note").unwrap().unwrap().title(),
        "Kept"
    );
    assert_eq!(moved.public_key_hex(), setup.vault.public_key_hex());
    assert_eq!(
        moved.crypto().unwrap().device_public_hex(),
        setup.vault.crypto().unwrap().device_public_hex()
    );
}

#[test]
fn shl_set_240_202_move_keeps_vault_keys_and_original() {
    let setup = Setup::new();
    let folder = setup.folder("My Vault");
    let words = setup.vault.recovery_phrase_words().unwrap();
    let before = files(setup.default_dir.parent().unwrap());

    let moved = move_vault(&setup.vault, &folder, &setup.default_dir).unwrap();
    assert_moved(&setup, &folder, &moved);
    assert_eq!(
        moved.owner_picture_bytes().unwrap().unwrap(),
        b"\x89PNG\r\n\x1a\nfake"
    );
    assert_eq!(moved.recovery_phrase_words().unwrap(), words);
    assert_eq!(
        store(&folder).get("central.app.pin.salt").unwrap().unwrap(),
        b"pin"
    );

    // The old handle can't take an edit that would be lost.
    assert!(setup
        .vault
        .update_object_title("kept-note", "Lost")
        .is_err());

    // The original folder and its keys are as they were, apart from the saved location.
    let mut after = files(setup.default_dir.parent().unwrap());
    after.retain(|path, _| !path.ends_with("vault-location.json"));
    assert_eq!(after, before);

    // It survives a restart, and can move again from there.
    moved.update_object_title("kept-note", "Edited").unwrap();
    drop(moved);
    let reopened =
        VaultManager::init_or_load(saved_vault_dir(&setup.default_dir).unwrap()).unwrap();
    assert_eq!(
        reopened.get_object("kept-note").unwrap().unwrap().title(),
        "Edited"
    );
    let second = setup.folder("second");
    let again = move_vault(&reopened, &second, &setup.default_dir).unwrap();
    assert_eq!(again.data_dir(), second);
    assert_eq!(saved_vault_dir(&setup.default_dir).unwrap(), second);

    let Setup {
        vault, default_dir, ..
    } = &setup;
    assert_eq!(vault.data_dir(), default_dir);
    drop(setup.vault);
    let original = VaultManager::init_or_load(&setup.default_dir).unwrap();
    assert_eq!(
        original.get_object("kept-note").unwrap().unwrap().title(),
        "Kept"
    );
}

#[test]
fn shl_set_240_202_unsafe_folders_are_refused() {
    let setup = Setup::new();
    let busy = setup.folder("busy");
    fs::create_dir_all(&busy).unwrap();
    fs::write(busy.join("mine.txt"), "mine").unwrap();
    setup.refuse(&busy, "isn't empty");
    setup.refuse(&busy.join("mine.txt"), "is a file");
    setup.refuse(
        &setup.default_dir.join("inner").join("deep"),
        "inside a vault",
    );
    setup.refuse(Path::new("relative"), "full path");
    setup.refuse(&setup.folder("x").join("..").join("y"), "full path");
    setup.refuse(setup.root.path().ancestors().last().unwrap(), "whole drive");
    // A folder can't be made under a file, which stands in for one we may not write to.
    setup.refuse(&busy.join("mine.txt").join("sub"), "can't write");

    match move_vault(&setup.vault, &setup.default_dir, &setup.default_dir) {
        Err(VaultError::UnsafeVaultFolder(message)) => assert!(message.contains("already in")),
        _ => panic!("moving a vault onto itself must be refused"),
    }

    // Another vault's folder, and a folder whose key files belong to another vault.
    let other = setup.folder("other-vault");
    drop(VaultManager::init_or_load(&other).unwrap());
    setup.refuse(&other, "already has a vault");
    fs::rename(&other, setup.folder("renamed")).unwrap();
    setup.refuse(&other, "Keys for another vault");
}

#[test]
fn shl_set_240_202_read_only_folder_is_refused() {
    let setup = Setup::new();
    let folder = setup.folder("read-only");
    fs::create_dir_all(&folder).unwrap();
    let deny = |on: bool| {
        #[cfg(windows)]
        {
            let user = std::env::var("USERNAME").unwrap();
            let mut command = std::process::Command::new("icacls");
            command.arg(&folder);
            if on {
                command.args(["/deny", &format!("{user}:(WD,AD)")]);
            } else {
                command.args(["/remove:d", &user]);
            }
            assert!(command.output().unwrap().status.success());
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = if on { 0o555 } else { 0o755 };
            fs::set_permissions(&folder, fs::Permissions::from_mode(mode)).unwrap();
        }
    };
    deny(true);
    let writable = fs::write(folder.join("probe"), "x").is_ok();
    let result = move_vault(&setup.vault, &folder, &setup.default_dir).map(|_| ());
    deny(false);
    if writable {
        // Root ignores folder permissions, so there is nothing to refuse.
        return;
    }
    match result {
        Err(VaultError::UnsafeVaultFolder(message)) => assert!(message.contains("can't write")),
        other => panic!("expected a refusal: {other:?}"),
    }
    setup.still_in_use();
}

#[test]
fn shl_set_240_202_full_drive_is_refused() {
    let setup = Setup::new();
    let folder = setup.folder("small");
    let hooks = MoveHooks {
        at: &|_| panic!("nothing may be copied"),
        available_space: &|_| Ok(1024),
    };
    match move_vault_with(&setup.vault, &folder, &setup.default_dir, &hooks) {
        Err(VaultError::UnsafeVaultFolder(message)) => assert!(message.contains("enough space")),
        _ => panic!("a full drive must be refused"),
    }
    assert!(!folder.exists());
    setup.still_in_use();

    // The drive fills up while copying.
    let result = move_stopping(&setup, &folder, &|step| match step {
        MoveStep::FirstFileCopied => Err(MoveStop::Failed(VaultError::DiskFull)),
        _ => Ok(()),
    });
    assert!(matches!(result, Err(VaultError::DiskFull)));
    assert!(!folder.exists());
    setup.still_in_use();
}

#[test]
fn shl_set_240_202_bad_copy_is_not_used() {
    let setup = Setup::new();
    let folder = setup.folder("damaged");
    let damage: [&dyn Fn(); 3] = [
        // Same size, different bytes.
        &|| {
            let db = folder.join("vault.sqlite");
            let mut bytes = fs::read(&db).unwrap();
            let last = bytes.len() - 1;
            bytes[last] ^= 0xff;
            fs::write(&db, bytes).unwrap();
        },
        &|| fs::remove_file(folder.join("automerge_actor.json")).unwrap(),
        // The original changes under the copy.
        &|| fs::write(setup.default_dir.join("late.txt"), "late").unwrap(),
    ];
    for spoil in damage {
        let result = move_stopping(&setup, &folder, &|step| {
            if step == MoveStep::FilesCopied {
                spoil();
            }
            Ok(())
        });
        match result {
            Err(VaultError::InvalidInput(message)) => {
                assert!(message.contains("doesn't match"), "{message}")
            }
            _ => panic!("a copy that doesn't match must not be used"),
        }
        assert!(!folder.exists());
        assert!(!host_device_secrets_path(&default_host_state_dir(&folder)).exists());
        setup.still_in_use();
    }
}

#[test]
fn shl_set_240_202_failure_after_open_keeps_original() {
    let setup = Setup::new();
    let folder = setup.folder("late");
    let result = move_stopping(&setup, &folder, &|step| match step {
        MoveStep::Opened => Err(MoveStop::Failed(VaultError::DiskFull)),
        _ => Ok(()),
    });
    assert!(result.is_err());
    setup.still_in_use();
    // The folder can be used again straight away.
    let moved = move_vault(&setup.vault, &folder, &setup.default_dir).unwrap();
    assert_moved(&setup, &folder, &moved);
}

#[test]
fn shl_set_240_202_interrupted_move_recovers() {
    for stop in [
        MoveStep::Marked,
        MoveStep::SecretsCopied,
        MoveStep::FirstFileCopied,
        MoveStep::FilesCopied,
    ] {
        let setup = Setup::new();
        let folder = setup.folder("target");
        let crash = |step| {
            if step == stop {
                Err(MoveStop::Crash)
            } else {
                Ok(())
            }
        };
        assert!(move_stopping(&setup, &folder, &crash).is_err());
        assert!(is_unfinished_copy(&folder), "{stop:?}");
        assert!(matches!(
            VaultManager::init_or_load(&folder),
            Err(VaultError::UnfinishedVaultCopy)
        ));
        setup.still_in_use();

        // Something the owner put there meanwhile is never deleted.
        fs::write(folder.join("mine.txt"), "mine").unwrap();
        assert!(move_vault(&setup.vault, &folder, &setup.default_dir).is_err());
        assert_eq!(fs::read_to_string(folder.join("mine.txt")).unwrap(), "mine");
        fs::remove_file(folder.join("mine.txt")).unwrap();

        let moved = move_vault(&setup.vault, &folder, &setup.default_dir).unwrap();
        assert_moved(&setup, &folder, &moved);
    }

    // Past the checks but before the location is saved: a whole copy nobody uses yet. It
    // could have been opened by hand since, so it is refused rather than cleared.
    for stop in [MoveStep::Verified, MoveStep::Opened] {
        let setup = Setup::new();
        let folder = setup.folder("target");
        let crash = |step| {
            if step == stop {
                Err(MoveStop::Crash)
            } else {
                Ok(())
            }
        };
        assert!(move_stopping(&setup, &folder, &crash).is_err());
        setup.still_in_use();
        setup.refuse(&folder, "already has a vault");
        let elsewhere = setup.folder("elsewhere");
        let moved = move_vault(&setup.vault, &elsewhere, &setup.default_dir).unwrap();
        assert_moved(&setup, &elsewhere, &moved);
    }

    // After the location is saved the move is done, whatever stops next.
    let setup = Setup::new();
    let folder = setup.folder("target");
    let _ = move_stopping(&setup, &folder, &|step| match step {
        MoveStep::LocationSaved => Err(MoveStop::Crash),
        _ => Ok(()),
    });
    assert_eq!(saved_vault_dir(&setup.default_dir).unwrap(), folder);
    let moved = VaultManager::init_or_load(&folder).unwrap();
    assert_moved(&setup, &folder, &moved);
}

#[test]
fn shl_set_240_202_forged_marker_deletes_nothing_outside() {
    let setup = Setup::new();
    let folder = setup.folder("forged");
    fs::create_dir_all(&folder).unwrap();
    let outside = setup.folder("outside.txt");
    fs::write(&outside, "keep").unwrap();
    let marker = serde_json::json!({
        "version": 1,
        "source": "",
        "files": ["../outside.txt", outside.to_str().unwrap()],
        "dirs": [".."],
        "secrets": [outside.to_str().unwrap()],
    });
    fs::write(
        folder.join(db_core::vault_location::UNFINISHED_COPY_FILE),
        marker.to_string(),
    )
    .unwrap();
    let moved = move_vault(&setup.vault, &folder, &setup.default_dir).unwrap();
    assert_moved(&setup, &folder, &moved);
    assert_eq!(fs::read_to_string(&outside).unwrap(), "keep");
}

#[test]
fn shl_set_240_202_missing_saved_folder_is_reported() {
    let setup = Setup::new();
    let gone = setup.folder("unplugged");
    save_vault_dir(&setup.default_dir, &gone).unwrap();
    match saved_vault_dir(&setup.default_dir) {
        Err(VaultError::VaultFolderMissing(path)) => assert!(path.contains("unplugged")),
        other => panic!("must not fall back to the default folder: {other:?}"),
    }
}

/// The key file is only used where there is no OS credential store, and must move too.
#[test]
fn shl_set_240_202_key_file_moves_with_the_vault() {
    let setup = Setup::new();
    let folder = setup.folder("vault");
    let moved = move_vault(&setup.vault, &folder, &setup.default_dir).unwrap();
    assert_moved(&setup, &folder, &moved);
    for (from, to) in [setup.default_dir.as_path(), folder.as_path()]
        .map(default_host_state_dir)
        .map(|state| {
            (
                host_device_secrets_path(&state),
                state.join("vault-key.secrets"),
            )
        })
    {
        assert!(from.is_file() && to.is_file());
    }
}

#[test]
fn migrate_vault_to_default_copies_verifies_and_keeps_original() {
    let setup = Setup::new();
    let custom = setup.folder("custom");
    let moved = move_vault(&setup.vault, &custom, &setup.default_dir).unwrap();
    drop(setup.vault);
    assert_eq!(saved_vault_dir(&setup.default_dir).unwrap(), custom);

    // Put a distinct default_dir beside custom that is empty (simulate a fresh built-in target).
    let target_root = tempfile::tempdir().unwrap();
    let target_default = target_root.path().join("home").join("vault");
    save_vault_dir(&target_default, &custom).unwrap();
    let outcome = db_core::vault_location::migrate_vault_to_default(moved, &target_default);
    assert_eq!(outcome.migrated_from.as_deref(), Some(custom.as_path()));
    assert!(outcome.kept_old_reason.is_none());
    assert_eq!(outcome.vault.data_dir(), target_default);
    assert_eq!(saved_vault_dir(&target_default).unwrap(), target_default);
    assert_eq!(
        outcome
            .vault
            .get_object("kept-note")
            .unwrap()
            .unwrap()
            .title(),
        "Kept"
    );
    assert!(custom.join("vault.sqlite").is_file(), "original must stay");
}

#[test]
fn migrate_vault_to_default_noop_when_already_in_default() {
    let setup = Setup::new();
    let outcome =
        db_core::vault_location::migrate_vault_to_default(setup.vault, &setup.default_dir);
    assert!(outcome.migrated_from.is_none());
    assert!(outcome.kept_old_reason.is_none());
    assert_eq!(outcome.vault.data_dir(), setup.default_dir);
}

#[test]
fn migrate_vault_to_default_keeps_old_folder_when_default_not_empty() {
    let setup = Setup::new();
    let custom = setup.folder("custom");
    let moved = move_vault(&setup.vault, &custom, &setup.default_dir).unwrap();
    drop(setup.vault);

    // `setup.default_dir` still holds the old copy, so it is not empty.
    let outcome = db_core::vault_location::migrate_vault_to_default(moved, &setup.default_dir);
    assert!(outcome.migrated_from.is_none());
    assert!(outcome.kept_old_reason.is_some());
    assert_eq!(outcome.vault.data_dir(), custom);
    assert_eq!(saved_vault_dir(&setup.default_dir).unwrap(), custom);
    outcome
        .vault
        .create_object(
            "space-personal-vault",
            db_core::ObjectType::Note,
            "Still writable",
            None,
        )
        .unwrap();
}
