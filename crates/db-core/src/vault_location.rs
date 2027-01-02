//! Where the vault is stored: the saved folder, checks on a new one, and moving a vault
//! (`SHL.SET.240.202.DSK`).
//!
//! The saved location is a small file in the host state folder of the *default* vault
//! folder, never inside a vault. No file means the vault is in the default folder.
//!
//! A move copies; it never deletes or edits the original:
//!
//! 1. check the target, stop writes on the open vault, checkpoint the database
//! 2. write [`UNFINISHED_COPY_FILE`] into the target (a vault with it refuses to open)
//! 3. copy the device secrets, then the vault files
//! 4. compare file count, sizes and hashes on both sides
//! 5. remove the marker and open the copy with the same account and device keys
//! 6. save the new location
//!
//! Stopping before step 6, for any reason, leaves the original as the vault in use.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use vault_keys::{
    default_host_state_dir, host_device_secrets_path, legacy_sibling_secrets_path,
    old_host_state_dir,
};

use crate::host_state::state_dir;
use crate::key_choice::key_choice_file;
use crate::store::crash::{checkpoint_wal, map_io};
use crate::vault::{VaultError, VaultManager};

/// Saved vault location, in the host state folder of the default vault folder.
pub const LOCATION_FILE: &str = "vault-location.json";
/// Marks a folder that holds a partly copied vault, and lists what was being copied.
pub const UNFINISHED_COPY_FILE: &str = "central-unfinished-copy.json";
/// Free space kept on top of the vault's own size, for the database's working files.
pub const FREE_SPACE_MARGIN_BYTES: u64 = 64 * 1024 * 1024;

const FILE_VERSION: u32 = 1;
/// Sealed key file that `vault-keys` uses where there is no OS key store.
pub(crate) const VAULT_KEY_FILE: &str = "vault-key.secrets";
/// Working files of an open vault: rebuilt on open, so never copied.
const WORKING_FILES: [&str; 3] = ["central.lock", "vault.sqlite-wal", "vault.sqlite-shm"];

#[derive(Serialize, Deserialize)]
struct SavedLocation {
    version: u32,
    vault_dir: String,
}

#[derive(Serialize, Deserialize)]
struct UnfinishedCopy {
    version: u32,
    source: String,
    /// Vault-relative paths, `/` separated.
    files: Vec<String>,
    dirs: Vec<String>,
    /// Secret files next to the new folder that this move creates.
    secrets: Vec<String>,
}

fn unsafe_folder(message: impl Into<String>) -> VaultError {
    VaultError::UnsafeVaultFolder(message.into())
}

fn path_text(path: &Path) -> Result<String, VaultError> {
    path.to_str()
        .map(str::to_string)
        .ok_or_else(|| unsafe_folder("The folder name has characters Central can't save."))
}

fn sibling_tmp(path: &Path) -> PathBuf {
    let mut tmp = path.as_os_str().to_os_string();
    tmp.push(".tmp");
    PathBuf::from(tmp)
}

/// Replaces `path` in one step, so a crash leaves the old file or the new one.
pub(crate) fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), VaultError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(map_io)?;
    }
    let tmp = sibling_tmp(path);
    let mut file = File::create(&tmp).map_err(map_io)?;
    file.write_all(bytes).map_err(map_io)?;
    file.sync_all().map_err(map_io)?;
    drop(file);
    fs::rename(&tmp, path).map_err(map_io)
}

/// Reads only. The saved location may still be in the folder an older version used.
fn location_file(default_dir: &Path) -> PathBuf {
    let state = default_host_state_dir(default_dir);
    let old = old_host_state_dir(default_dir).filter(|_| !state.exists());
    old.map(|old| old.join(LOCATION_FILE))
        .filter(|file| file.is_file())
        .unwrap_or_else(|| state.join(LOCATION_FILE))
}

/// The folder to open at startup: the saved one, or `default_dir` when none was saved.
///
/// Fails when the saved folder has no vault in it (an unplugged drive, a renamed folder).
/// Callers must show that, not fall back to `default_dir`: after a move it still holds
/// the old copy, and edits made there would be lost.
pub fn saved_vault_dir(default_dir: &Path) -> Result<PathBuf, VaultError> {
    let raw = match fs::read(location_file(default_dir)) {
        Ok(raw) => raw,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            return Ok(default_dir.to_path_buf())
        }
        Err(err) => return Err(err.into()),
    };
    let saved: SavedLocation = serde_json::from_slice(&raw)?;
    let dir = PathBuf::from(saved.vault_dir);
    if dir == default_dir || dir.join("vault.sqlite").is_file() {
        Ok(dir)
    } else {
        Err(VaultError::VaultFolderMissing(dir.display().to_string()))
    }
}

/// Saves `vault_dir` as the folder to open from now on.
pub fn save_vault_dir(default_dir: &Path, vault_dir: &Path) -> Result<(), VaultError> {
    let saved = SavedLocation {
        version: FILE_VERSION,
        vault_dir: path_text(vault_dir)?,
    };
    write_atomic(
        &state_dir(default_dir)?.join(LOCATION_FILE),
        &serde_json::to_vec_pretty(&saved)?,
    )
}

/// True when a move into `dir` stopped partway. The vault it came from is untouched.
pub fn is_unfinished_copy(dir: &Path) -> bool {
    dir.join(UNFINISHED_COPY_FILE).exists()
}

/// Host files with this vault's keys and the choice to save them. Their paths come from the vault's path, so a
/// moved vault looks for them somewhere else.
fn secret_files(vault_dir: &Path) -> [PathBuf; 4] {
    let state = default_host_state_dir(vault_dir);
    [
        host_device_secrets_path(&state),
        state.join(VAULT_KEY_FILE),
        key_choice_file(vault_dir),
        legacy_sibling_secrets_path(vault_dir),
    ]
}

/// Checks a folder for a new vault. Leaves nothing behind.
pub fn check_new_vault_folder(default_dir: &Path, folder: &Path) -> Result<(), VaultError> {
    check_folder_name(folder)?;
    check_not_inside_vault(folder)?;
    check_empty(folder)?;
    let shared = secret_files(default_dir);
    for file in secret_files(folder) {
        if !shared.contains(&file) && file.exists() {
            return Err(other_vault_keys(&file));
        }
    }
    let created = prepare_folder(folder)?;
    let result = check_space(folder, FREE_SPACE_MARGIN_BYTES, &available_space);
    remove_created(&created);
    result
}

fn other_vault_keys(file: &Path) -> VaultError {
    unsafe_folder(format!(
        "Keys for another vault are already saved for this folder ({}). Choose a different folder.",
        file.display()
    ))
}

fn check_folder_name(folder: &Path) -> Result<(), VaultError> {
    path_text(folder)?;
    if !folder.is_absolute() || folder.components().any(|c| c == Component::ParentDir) {
        return Err(unsafe_folder("Choose a folder by its full path."));
    }
    // The key files sit beside the vault folder, and a drive has no "beside".
    if folder.file_name().is_none() {
        return Err(unsafe_folder("Choose a folder, not a whole drive."));
    }
    Ok(())
}

/// `path` with its existing part resolved, so links and letter case can't hide a match.
fn resolved(path: &Path) -> PathBuf {
    for base in path.ancestors() {
        if let Ok(real) = base.canonicalize() {
            return match path.strip_prefix(base) {
                Ok(rest) if !rest.as_os_str().is_empty() => real.join(rest),
                _ => real,
            };
        }
    }
    path.to_path_buf()
}

fn check_not_inside_vault(folder: &Path) -> Result<(), VaultError> {
    let real = resolved(folder);
    for parent in real.ancestors().skip(1) {
        if parent.join("vault.sqlite").exists() {
            return Err(unsafe_folder(
                "That folder is inside a vault. Choose a folder outside it.",
            ));
        }
    }
    Ok(())
}

fn cant_open(err: std::io::Error) -> VaultError {
    unsafe_folder(format!(
        "Central can't open that folder ({err}). Choose a different folder."
    ))
}

fn check_empty(folder: &Path) -> Result<(), VaultError> {
    match fs::metadata(folder) {
        // Nothing there yet. Linux says "not a directory" for a path under a file;
        // `prepare_folder` then reports that it can't write there.
        Err(err)
            if matches!(
                err.kind(),
                std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
            ) =>
        {
            return Ok(())
        }
        Err(err) => return Err(cant_open(err)),
        Ok(meta) if !meta.is_dir() => {
            return Err(unsafe_folder("That is a file. Choose a folder."));
        }
        Ok(_) => {}
    }
    if folder.join("vault.sqlite").exists() {
        return Err(unsafe_folder(
            "That folder already has a vault in it. Choose an empty folder.",
        ));
    }
    if fs::read_dir(folder).map_err(cant_open)?.next().is_some() {
        return Err(unsafe_folder(
            "That folder isn't empty. Choose an empty folder.",
        ));
    }
    Ok(())
}

/// Makes the folder and proves it takes files. Returns the folders this call made.
fn prepare_folder(folder: &Path) -> Result<Vec<PathBuf>, VaultError> {
    let created: Vec<PathBuf> = folder
        .ancestors()
        .take_while(|dir| !dir.exists())
        .map(Path::to_path_buf)
        .collect();
    let probe = folder.join(format!(".central-write-test-{}", uuid::Uuid::new_v4()));
    let result = fs::create_dir_all(folder)
        .and_then(|()| OpenOptions::new().write(true).create_new(true).open(&probe))
        .and_then(|mut file| file.write_all(b"central"));
    let _ = fs::remove_file(&probe);
    match result {
        Ok(()) => Ok(created),
        Err(err) => {
            remove_created(&created);
            match map_io(err) {
                VaultError::Io(err) => Err(unsafe_folder(format!(
                    "Central can't write to that folder ({err}). Choose a different folder."
                ))),
                full => Err(full),
            }
        }
    }
}

/// Removes folders this code made, deepest first. `remove_dir` only takes empty ones.
fn remove_created(created: &[PathBuf]) {
    for dir in created {
        let _ = fs::remove_dir(dir);
    }
}

fn check_space(
    folder: &Path,
    needed: u64,
    available: &dyn Fn(&Path) -> std::io::Result<u64>,
) -> Result<(), VaultError> {
    let free = available(folder)?;
    if free < needed {
        const MIB: u64 = 1024 * 1024;
        return Err(unsafe_folder(format!(
            "There isn't enough space there: {} MB needed, {} MB free.",
            needed.div_ceil(MIB),
            free / MIB
        )));
    }
    Ok(())
}

/// Bytes this user can still write on the drive that holds `dir`.
#[cfg(windows)]
fn available_space(dir: &Path) -> std::io::Result<u64> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    let wide: Vec<u16> = dir.as_os_str().encode_wide().chain([0]).collect();
    let mut free = 0u64;
    // SAFETY: `wide` is NUL-terminated and outlives the call, `free` is a valid u64, and
    // the two outputs we don't need may be null.
    let ok = unsafe {
        GetDiskFreeSpaceExW(
            wide.as_ptr(),
            &mut free,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };
    if ok == 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(free)
}

/// Bytes this user can still write on the drive that holds `dir`.
#[cfg(unix)]
fn available_space(dir: &Path) -> std::io::Result<u64> {
    let stat = rustix::fs::statvfs(dir)?;
    Ok(stat.f_bavail.saturating_mul(stat.f_frsize))
}

#[derive(Default)]
struct Tree {
    /// Vault-relative path to size.
    files: BTreeMap<String, u64>,
    dirs: BTreeSet<String>,
}

fn read_tree(root: &Path) -> Result<Tree, VaultError> {
    fn walk(dir: &Path, prefix: &str, tree: &mut Tree) -> Result<(), VaultError> {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let name = entry.file_name();
            let name = name.to_str().ok_or_else(|| {
                VaultError::InvalidInput(format!(
                    "The vault has a file name Central can't copy: {}",
                    entry.path().display()
                ))
            })?;
            if prefix.is_empty() && (WORKING_FILES.contains(&name) || name == UNFINISHED_COPY_FILE)
            {
                continue;
            }
            let rel = format!("{prefix}{name}");
            let kind = entry.file_type()?;
            if kind.is_dir() {
                walk(&entry.path(), &format!("{rel}/"), tree)?;
                tree.dirs.insert(rel);
            } else if kind.is_file() {
                tree.files.insert(rel, entry.metadata()?.len());
            } else {
                return Err(VaultError::InvalidInput(format!(
                    "The vault has a link in it that Central can't copy: {}",
                    entry.path().display()
                )));
            }
        }
        Ok(())
    }
    let mut tree = Tree::default();
    walk(root, "", &mut tree)?;
    Ok(tree)
}

fn hash_file(path: &Path) -> Result<blake3::Hash, VaultError> {
    let mut file = File::open(path)?;
    let mut hasher = blake3::Hasher::new();
    let mut buf = vec![0u8; 256 * 1024];
    loop {
        let read = file.read(&mut buf)?;
        if read == 0 {
            return Ok(hasher.finalize());
        }
        hasher.update(&buf[..read]);
    }
}

/// Result of trying to move an existing custom-folder vault into the built-in default folder.
pub struct MigrationOutcome {
    pub vault: VaultManager,
    /// Previous custom folder if the vault was copied, verified, and switched to `default_dir`.
    pub migrated_from: Option<PathBuf>,
    /// Why the vault stayed at its previous folder when migration could not complete safely.
    pub kept_old_reason: Option<String>,
}

/// If `vault` was opened from a custom folder outside `default_dir`, safely copies and
/// verifies it into `default_dir` (reusing [`move_vault`]) without deleting the original.
/// On any error, keeps using `vault` at its old folder and returns the reason; never opens
/// an empty vault.
pub fn migrate_vault_to_default(vault: VaultManager, default_dir: &Path) -> MigrationOutcome {
    if resolved(vault.data_dir()) == resolved(default_dir) {
        return MigrationOutcome {
            vault,
            migrated_from: None,
            kept_old_reason: None,
        };
    }
    let old_dir = vault.data_dir().to_path_buf();
    match move_vault(&vault, default_dir, default_dir) {
        Ok(moved) => {
            drop(vault);
            MigrationOutcome {
                vault: moved,
                migrated_from: Some(old_dir),
                kept_old_reason: None,
            }
        }
        Err(err) => MigrationOutcome {
            vault,
            migrated_from: None,
            kept_old_reason: Some(format!(
                "Kept your vault at {} because moving it into {} failed: {err}",
                old_dir.display(),
                default_dir.display()
            )),
        },
    }
}

/// Copies to a file that must not exist yet, and hashes what was read.
pub(crate) fn copy_file(from: &Path, to: &Path) -> Result<blake3::Hash, VaultError> {
    let mut source = File::open(from)?;
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
        options.mode(source.metadata()?.permissions().mode() & 0o777);
    }
    let mut dest = options.open(to).map_err(map_io)?;
    let mut hasher = blake3::Hasher::new();
    let mut buf = vec![0u8; 256 * 1024];
    loop {
        let read = source.read(&mut buf)?;
        if read == 0 {
            break;
        }
        hasher.update(&buf[..read]);
        dest.write_all(&buf[..read]).map_err(map_io)?;
    }
    dest.sync_all().map_err(map_io)?;
    Ok(hasher.finalize())
}

/// Clears what an interrupted move left in `folder`. Deletes only files the marker lists,
/// and a marked folder refuses to open, so nothing here can be the only copy.
fn clear_unfinished_copy(folder: &Path) -> Result<(), VaultError> {
    let marker = folder.join(UNFINISHED_COPY_FILE);
    let _ = fs::remove_file(sibling_tmp(&marker));
    if !marker.exists() {
        return Ok(());
    }
    let listed: UnfinishedCopy = serde_json::from_slice(&fs::read(&marker)?)?;
    let inside = |rel: &String| {
        Path::new(rel)
            .components()
            .all(|c| matches!(c, Component::Normal(_)))
    };
    let remove = |path: &Path| match fs::remove_file(path) {
        Err(err) if err.kind() != std::io::ErrorKind::NotFound => Err(VaultError::Io(err)),
        _ => Ok(()),
    };
    for rel in listed.files.iter().filter(|rel| inside(rel)) {
        remove(&folder.join(rel))?;
    }
    for name in WORKING_FILES {
        remove(&folder.join(name))?;
    }
    let mut dirs: Vec<&String> = listed.dirs.iter().filter(|rel| inside(rel)).collect();
    dirs.sort_by_key(|rel| std::cmp::Reverse(rel.matches('/').count()));
    for rel in dirs {
        let _ = fs::remove_dir(folder.join(rel));
    }
    for file in secret_files(folder) {
        if listed.secrets.contains(&path_text(&file)?) {
            remove(&file)?;
        }
    }
    remove(&marker)
}

/// Points in a move where tests can stop it.
#[doc(hidden)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveStep {
    Marked,
    SecretsCopied,
    FirstFileCopied,
    FilesCopied,
    Verified,
    Opened,
    LocationSaved,
}

/// How a move stops early.
#[doc(hidden)]
#[derive(Debug)]
pub enum MoveStop {
    /// As if the process died: nothing after this point runs, cleanup included.
    Crash,
    Failed(VaultError),
}

impl From<VaultError> for MoveStop {
    fn from(err: VaultError) -> Self {
        Self::Failed(err)
    }
}

impl From<std::io::Error> for MoveStop {
    fn from(err: std::io::Error) -> Self {
        Self::Failed(map_io(err))
    }
}

/// Test seams for [`move_vault_with`].
#[doc(hidden)]
pub struct MoveHooks<'a> {
    pub at: &'a dyn Fn(MoveStep) -> Result<(), MoveStop>,
    pub available_space: &'a dyn Fn(&Path) -> std::io::Result<u64>,
}

/// Moves the open vault into `folder` and saves that as its location.
///
/// Returns the vault opened at the new folder. The caller must switch to it: `vault` still
/// reads the old folder and refuses writes, so no edit can land in the copy left behind.
/// The original folder and its key files stay where they are; deleting them is up to the
/// owner. On an error `vault` works as before and the saved location is unchanged.
pub fn move_vault(
    vault: &VaultManager,
    folder: &Path,
    default_dir: &Path,
) -> Result<VaultManager, VaultError> {
    let hooks = MoveHooks {
        at: &|_| Ok(()),
        available_space: &available_space,
    };
    move_vault_with(vault, folder, default_dir, &hooks)
}

/// Stops writes on a vault's database until dropped, or for good once `keep` is set.
struct WritePause<'a> {
    vault: &'a VaultManager,
    keep: bool,
}

impl<'a> WritePause<'a> {
    fn start(vault: &'a VaultManager) -> Result<Self, VaultError> {
        set_query_only(vault, true)?;
        Ok(Self { vault, keep: false })
    }
}

impl Drop for WritePause<'_> {
    fn drop(&mut self) {
        if !self.keep {
            if let Err(err) = set_query_only(self.vault, false) {
                tracing::error!("vault stays read-only after a stopped move: {err}");
            }
        }
    }
}

fn set_query_only(vault: &VaultManager, on: bool) -> Result<(), VaultError> {
    vault
        .indexer()
        .connection()
        .pragma_update(None, "query_only", on)
        .map_err(|err| VaultError::InvalidInput(format!("pause vault writes: {err}")))
}

#[doc(hidden)]
pub fn move_vault_with(
    vault: &VaultManager,
    folder: &Path,
    default_dir: &Path,
    hooks: &MoveHooks<'_>,
) -> Result<VaultManager, VaultError> {
    let source = vault.data_dir();
    check_folder_name(folder)?;
    if resolved(folder) == resolved(source) {
        return Err(unsafe_folder("The vault is already in that folder."));
    }
    check_not_inside_vault(folder)?;
    clear_unfinished_copy(folder)?;
    check_empty(folder)?;

    let mut pause = WritePause::start(vault)?;
    checkpoint_wal(vault.indexer().connection())?;
    let wal = source.join("vault.sqlite-wal");
    if fs::metadata(&wal).is_ok_and(|meta| meta.len() > 0) {
        return Err(VaultError::InvalidInput(
            "The vault is still saving. Try again in a moment.".into(),
        ));
    }
    let tree = read_tree(source)?;
    let secrets = plan_secrets(source, folder)?;
    let marker = UnfinishedCopy {
        version: FILE_VERSION,
        source: path_text(source)?,
        files: tree.files.keys().cloned().collect(),
        dirs: tree.dirs.iter().cloned().collect(),
        secrets: secrets
            .iter()
            .map(|(_, to)| path_text(to))
            .collect::<Result<_, _>>()?,
    };

    let created = prepare_folder(folder)?;
    let needed = tree
        .files
        .values()
        .sum::<u64>()
        .saturating_add(FREE_SPACE_MARGIN_BYTES);
    if let Err(err) = check_space(folder, needed, hooks.available_space) {
        remove_created(&created);
        return Err(err);
    }

    match copy_and_switch(vault, folder, default_dir, &tree, &secrets, &marker, hooks) {
        Ok(moved) => {
            pause.keep = true;
            Ok(moved)
        }
        Err(MoveStop::Crash) => Err(VaultError::InvalidInput("move interrupted".into())),
        Err(MoveStop::Failed(err)) => {
            // Everything in the folder came from this call, so it can go again. The marker
            // is already gone if the copy was opened.
            let cleared = if is_unfinished_copy(folder) {
                Ok(())
            } else {
                write_marker(folder, &marker)
            }
            .and_then(|()| clear_unfinished_copy(folder));
            match cleared {
                Ok(()) => remove_created(&created),
                Err(left) => tracing::warn!(
                    "could not clear the stopped copy in {}: {left}",
                    folder.display()
                ),
            }
            Err(err)
        }
    }
}

/// Key files to copy, as (from, to). A key file already there must be this vault's own.
fn plan_secrets(source: &Path, folder: &Path) -> Result<Vec<(PathBuf, PathBuf)>, VaultError> {
    let source_dir = resolved(source);
    let mut plan = Vec::new();
    for (from, to) in secret_files(source).into_iter().zip(secret_files(folder)) {
        if from == to {
            continue;
        }
        if resolved(&to).starts_with(&source_dir) {
            return Err(unsafe_folder(
                "That folder would save its keys inside the vault. Choose a different folder.",
            ));
        }
        if to.exists() {
            if !from.is_file() || fs::read(&from)? != fs::read(&to)? {
                return Err(other_vault_keys(&to));
            }
        } else if from.is_file() {
            plan.push((from, to));
        }
    }
    Ok(plan)
}

fn write_marker(folder: &Path, marker: &UnfinishedCopy) -> Result<(), VaultError> {
    write_atomic(
        &folder.join(UNFINISHED_COPY_FILE),
        &serde_json::to_vec(marker)?,
    )
}

fn copy_and_switch(
    vault: &VaultManager,
    folder: &Path,
    default_dir: &Path,
    tree: &Tree,
    secrets: &[(PathBuf, PathBuf)],
    marker: &UnfinishedCopy,
    hooks: &MoveHooks<'_>,
) -> Result<VaultManager, MoveStop> {
    let source = vault.data_dir();
    write_marker(folder, marker)?;
    (hooks.at)(MoveStep::Marked)?;

    for (from, to) in secrets {
        if let Some(parent) = to.parent() {
            fs::create_dir_all(parent)?;
        }
        if copy_file(from, to)? != hash_file(to)? {
            return Err(copy_differs(to).into());
        }
    }
    (hooks.at)(MoveStep::SecretsCopied)?;

    for rel in &tree.dirs {
        fs::create_dir_all(folder.join(rel))?;
    }
    let mut hashes = BTreeMap::new();
    for rel in tree.files.keys() {
        let hash = copy_file(&source.join(rel), &folder.join(rel))?;
        if hashes.is_empty() {
            (hooks.at)(MoveStep::FirstFileCopied)?;
        }
        hashes.insert(rel, hash);
    }
    (hooks.at)(MoveStep::FilesCopied)?;

    // The copy first, then the original again in case something wrote to it meanwhile.
    for root in [folder, source] {
        if read_tree(root)?.files != tree.files {
            return Err(copy_differs(root).into());
        }
        for (rel, hash) in &hashes {
            let path = root.join(rel);
            if hash_file(&path)? != *hash {
                return Err(copy_differs(&path).into());
            }
        }
    }
    fs::remove_file(folder.join(UNFINISHED_COPY_FILE))?;
    (hooks.at)(MoveStep::Verified)?;

    let moved = VaultManager::open_as(folder, vault.session_phrase())?;
    let device = |v: &VaultManager| v.crypto().map(|c| c.device_public_hex());
    if moved.public_key_hex() != vault.public_key_hex() || device(&moved) != device(vault) {
        return Err(VaultError::InvalidInput(
            "The copied vault opened with different keys, so the vault was not moved.".into(),
        )
        .into());
    }
    if !moved.open_integrity_report().sqlite_ok {
        return Err(VaultError::InvalidInput(
            "The copied vault failed its check, so the vault was not moved.".into(),
        )
        .into());
    }
    (hooks.at)(MoveStep::Opened)?;

    save_vault_dir(default_dir, folder)?;
    (hooks.at)(MoveStep::LocationSaved)?;
    Ok(moved)
}

fn copy_differs(path: &Path) -> VaultError {
    VaultError::InvalidInput(format!(
        "The copy doesn't match the vault, so the vault was not moved ({}).",
        path.display()
    ))
}
