//! Linux (Omarchy / Arch) host helpers: XDG dirs, Wayland preference, single-instance,
//! legacy vault migration, crash reports, Omarchy theme following, and update notices.
//!
//! Pure path/env helpers compile on every target so unit tests can run in CI. Unix-socket
//! single-instance APIs are gated to `cfg(unix)`.

use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

/// Freedesktop application id (Wayland `app_id`, X11 `WM_CLASS`, desktop entry basename).
/// Locked by decision D9: package `central-desktop`, binary and app id `central`.
pub const APP_ID: &str = "central";

/// Absolute paths for the Central desktop host under the XDG Base Directory layout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppDirs {
    pub data: PathBuf,
    pub config: PathBuf,
    pub state: PathBuf,
    pub cache: PathBuf,
    pub runtime: Option<PathBuf>,
}

/// Display backend preference for the Slint/winit shell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backend {
    Wayland,
    X11,
}

/// Outcome of claiming the single-instance Unix socket.
#[cfg(unix)]
pub enum InstanceRole {
    Primary(std::os::unix::net::UnixListener),
    Secondary,
}

fn env_nonempty(env: &dyn Fn(&str) -> Option<String>, key: &str) -> Option<String> {
    env(key).and_then(|value| {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_string())
        }
    })
}

/// XDG Base Directory Spec: overrides must be absolute, meaning they start with `/`.
///
/// Do not use [`Path::is_absolute`]: on Windows that rejects Unix-style paths such as
/// `/xdg/data`, which made sprint 37 acceptance tests fail on Windows CI while the
/// injectable env still described a Linux layout. Omarchy/Linux behaviour is unchanged
/// because a leading `/` is exactly what `Path::is_absolute` accepts there.
fn is_xdg_absolute(path: &Path) -> bool {
    path.to_string_lossy().starts_with('/')
}

fn absolute_dir(env: &dyn Fn(&str) -> Option<String>, key: &str) -> Option<PathBuf> {
    env_nonempty(env, key)
        .map(PathBuf::from)
        .filter(|path| is_xdg_absolute(path))
}

fn home_dir(env: &dyn Fn(&str) -> Option<String>) -> PathBuf {
    env_nonempty(env, "HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

/// Which directory layout [`app_dirs_for`] resolves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostOs {
    /// XDG Base Directory layout (Linux, Omarchy, other Unix).
    Unix,
    /// Windows known folders (`SHL.HST.030.002.WIN`).
    Windows,
}

impl HostOs {
    /// The layout for the OS this binary was built for.
    pub fn current() -> Self {
        if cfg!(windows) {
            HostOs::Windows
        } else {
            HostOs::Unix
        }
    }
}

/// Folder name under the Windows known folders (`%APPDATA%\Central`, `%LOCALAPPDATA%\Central`).
pub const WINDOWS_DIR_NAME: &str = "Central";

/// Resolve Central's directories for the running OS from an injectable environment map.
///
/// Unix: XDG layout ([`app_dirs_for`] with [`HostOs::Unix`]). Windows: known folders
/// ([`HostOs::Windows`]).
pub fn app_dirs(env: &dyn Fn(&str) -> Option<String>) -> AppDirs {
    app_dirs_for(HostOs::current(), env)
}

/// Resolve Central's directories for `os` from an injectable environment map.
///
/// A pure function of (OS, env), so the Windows layout is tested on Linux and the
/// XDG layout on Windows.
pub fn app_dirs_for(os: HostOs, env: &dyn Fn(&str) -> Option<String>) -> AppDirs {
    match os {
        HostOs::Unix => xdg_app_dirs(env),
        HostOs::Windows => windows_app_dirs(env),
    }
}

/// `SHL.HST.030.002.WIN`: vault root in the roaming profile (`%APPDATA%\Central`, the
/// existing vault location); config, state and cache in the local profile
/// (`%LOCALAPPDATA%\Central\config`, `\state`, `\cache`); no runtime dir.
///
/// When `APPDATA` or `LOCALAPPDATA` is missing, falls back to the default folders
/// under `USERPROFILE` (`AppData\Roaming`, `AppData\Local`), then to the temp folder,
/// never to the working folder.
fn windows_app_dirs(env: &dyn Fn(&str) -> Option<String>) -> AppDirs {
    let profile = || {
        env_nonempty(env, "USERPROFILE")
            .map(|p| win_join(&p, "AppData"))
            .or_else(|| env_nonempty(env, "TEMP"))
            .unwrap_or_else(|| std::env::temp_dir().to_string_lossy().into_owned())
    };
    let roaming = env_nonempty(env, "APPDATA").unwrap_or_else(|| win_join(&profile(), "Roaming"));
    let local = env_nonempty(env, "LOCALAPPDATA").unwrap_or_else(|| win_join(&profile(), "Local"));
    let local_root = win_join(&local, WINDOWS_DIR_NAME);
    AppDirs {
        data: PathBuf::from(win_join(&roaming, WINDOWS_DIR_NAME)),
        config: PathBuf::from(win_join(&local_root, "config")),
        state: PathBuf::from(win_join(&local_root, "state")),
        cache: PathBuf::from(win_join(&local_root, "cache")),
        runtime: None,
    }
}

/// Join with `\` whatever OS runs the code, so the Windows layout reads the same in
/// tests on Linux as on Windows.
fn win_join(base: &str, child: &str) -> String {
    format!("{}\\{child}", base.trim_end_matches(['\\', '/']))
}

/// Resolve Central's XDG directories from an injectable environment map.
///
/// Empty or relative `XDG_*` values are ignored (XDG Base Directory Spec).
fn xdg_app_dirs(env: &dyn Fn(&str) -> Option<String>) -> AppDirs {
    let home = home_dir(env);
    let data = absolute_dir(env, "XDG_DATA_HOME")
        .unwrap_or_else(|| home.join(".local").join("share"))
        .join(APP_ID);
    let config = absolute_dir(env, "XDG_CONFIG_HOME")
        .unwrap_or_else(|| home.join(".config"))
        .join(APP_ID);
    let state = absolute_dir(env, "XDG_STATE_HOME")
        .unwrap_or_else(|| home.join(".local").join("state"))
        .join(APP_ID);
    let cache = absolute_dir(env, "XDG_CACHE_HOME")
        .unwrap_or_else(|| home.join(".cache"))
        .join(APP_ID);
    let runtime = absolute_dir(env, "XDG_RUNTIME_DIR").map(|dir| dir.join(APP_ID));
    AppDirs {
        data,
        config,
        state,
        cache,
        runtime,
    }
}

/// Prefer native Wayland when `WAYLAND_DISPLAY` is set; otherwise X11.
///
/// When Wayland is chosen and `SLINT_BACKEND` is unset, set it to `winit` so the
/// winit backend (with Wayland) is used instead of an accidental software-only pick.
pub fn pick_backend(env: &dyn Fn(&str) -> Option<String>) -> Backend {
    if env_nonempty(env, "WAYLAND_DISPLAY").is_some() {
        if env_nonempty(env, "SLINT_BACKEND").is_none()
            && std::env::var_os("SLINT_BACKEND").is_none()
        {
            // Process-global: required so winit picks Wayland before the first window.
            // SAFETY: called once during process startup before other threads read the var.
            unsafe {
                std::env::set_var("SLINT_BACKEND", "winit");
            }
        }
        Backend::Wayland
    } else {
        Backend::X11
    }
}

/// Tag every shell window with [`APP_ID`].
///
/// Call after the Slint platform is initialized (after the first
/// `ComponentHandle::new()`). Calling earlier fails with "No default Slint
/// platform was selected" and leaves Wayland `app_id` unset.
pub fn apply_xdg_app_id() {
    if let Err(err) = slint::set_xdg_app_id(APP_ID) {
        tracing::warn!("could not set the desktop application id: {err}");
    }
}

/// Move a legacy `~/.local/share/central-vault` vault into `dirs.data/vault` once.
///
/// Returns `Ok(true)` when a rename happened. If both paths exist, leaves them alone
/// and returns `Ok(false)` after logging. Writes `MOVED.txt` at the old path.
pub fn migrate_legacy_data_dir(dirs: &AppDirs, home: &Path) -> io::Result<bool> {
    let legacy = home.join(".local").join("share").join("central-vault");
    let destination = dirs.data.join("vault");
    if !legacy.exists() {
        return Ok(false);
    }
    if destination.exists() {
        tracing::warn!(
            "legacy vault at {} and new vault at {} both exist; leaving both in place",
            legacy.display(),
            destination.display()
        );
        return Ok(false);
    }
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::rename(&legacy, &destination)?;
    if let Some(parent) = legacy.parent() {
        fs::create_dir_all(parent)?;
    }
    // Recreate the old directory solely to hold the move notice.
    fs::create_dir_all(&legacy)?;
    let notice = format!(
        "This Central vault was moved to:\n{}\n",
        destination.display()
    );
    fs::write(legacy.join("MOVED.txt"), notice)?;
    Ok(true)
}

fn unix_ms_now() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

/// Install a panic hook that writes a report (no object content) under `state/crash/`.
/// On the next start, logs the path of any report newer than the previous start stamp.
pub fn install_panic_report(dirs: &AppDirs) {
    let crash_dir = dirs.state.join("crash");
    if let Err(err) = fs::create_dir_all(&crash_dir) {
        tracing::warn!("could not create crash report directory: {err}");
        return;
    }

    let stamp_path = dirs.state.join("last-start.txt");
    let last_start_ms = fs::read_to_string(&stamp_path)
        .ok()
        .and_then(|s| s.trim().parse::<u128>().ok())
        .unwrap_or(0);
    let start_ms = unix_ms_now();
    if let Err(err) = fs::write(&stamp_path, start_ms.to_string()) {
        tracing::warn!("could not write last-start stamp: {err}");
    }

    if let Ok(entries) = fs::read_dir(&crash_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            let Ok(report_ms) = stem.parse::<u128>() else {
                continue;
            };
            if report_ms > last_start_ms {
                tracing::error!("previous crash report found at {}", path.display());
            }
        }
    }

    let dirs_for_hook = dirs.clone();
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let thread = std::thread::current()
            .name()
            .unwrap_or("unnamed")
            .to_string();
        let message = if let Some(s) = info.payload().downcast_ref::<&str>() {
            (*s).to_string()
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "Box<dyn Any>".to_string()
        };
        let location = info
            .location()
            .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()))
            .unwrap_or_else(|| "unknown".to_string());
        match write_crash_report(&dirs_for_hook, &thread, &location, &message) {
            Ok(path) => eprintln!("central: crash report written to {}", path.display()),
            Err(err) => eprintln!("central: failed to write crash report: {err}"),
        }
        previous(info);
    }));
}

/// Write a crash report file (used by the panic hook and by acceptance tests).
pub fn write_crash_report(
    dirs: &AppDirs,
    thread: &str,
    location: &str,
    message: &str,
) -> io::Result<PathBuf> {
    let crash_dir = dirs.state.join("crash");
    fs::create_dir_all(&crash_dir)?;
    let backtrace = std::backtrace::Backtrace::force_capture();
    let body = format!(
        "time_unix_ms={}\nversion={}\nthread={thread}\nlocation={location}\nmessage={message}\n\n{backtrace:#}\n",
        unix_ms_now(),
        crate::build_info::settings_version_label(),
    );
    let path = crash_dir.join(format!("{}.txt", unix_ms_now()));
    fs::write(&path, body)?;
    Ok(path)
}

#[cfg(unix)]
fn socket_path(dirs: &AppDirs) -> PathBuf {
    dirs.runtime
        .as_ref()
        .map(|runtime| runtime.join("central.sock"))
        .unwrap_or_else(|| dirs.state.join("central.sock"))
}

/// Claim the single-instance socket, or forward `forward_arg` to the live primary and exit role.
#[cfg(unix)]
pub fn claim_single_instance(
    dirs: &AppDirs,
    forward_arg: Option<&str>,
) -> io::Result<InstanceRole> {
    use std::os::unix::net::UnixListener;

    let path = socket_path(dirs);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    // Live primary first: connect succeeds → we are secondary.
    if path.exists() && forward_to_primary(&path, forward_arg).is_ok() {
        return Ok(InstanceRole::Secondary);
    }

    // Stale socket path (connect failed) or first launch: bind a fresh listener.
    let _ = fs::remove_file(&path);
    match UnixListener::bind(&path) {
        Ok(listener) => Ok(InstanceRole::Primary(listener)),
        Err(err) => {
            // Race: another process bound between our connect miss and bind.
            if forward_to_primary(&path, forward_arg).is_ok() {
                Ok(InstanceRole::Secondary)
            } else {
                Err(err)
            }
        }
    }
}

#[cfg(unix)]
fn forward_to_primary(path: &Path, forward_arg: Option<&str>) -> io::Result<()> {
    use std::os::unix::net::UnixStream;

    let mut stream = UnixStream::connect(path)?;
    let payload = forward_arg.unwrap_or("");
    stream.write_all(payload.as_bytes())?;
    stream.write_all(b"\n")?;
    Ok(())
}

/// Accept one forwarded link from a secondary instance (used by tests and the shell).
#[cfg(unix)]
pub fn recv_forwarded_link(listener: &std::os::unix::net::UnixListener) -> io::Result<String> {
    let (mut stream, _) = listener.accept()?;
    let mut buf = String::new();
    stream.read_to_string(&mut buf)?;
    Ok(buf.trim_end_matches(['\r', '\n']).to_string())
}

/// Spawn a background accept loop that delivers each forwarded line to `on_link`.
#[cfg(unix)]
pub fn spawn_instance_forwarder(
    listener: std::os::unix::net::UnixListener,
    on_link: impl Fn(String) + Send + 'static,
) {
    std::thread::spawn(move || {
        listener.set_nonblocking(false).ok();
        loop {
            match recv_forwarded_link(&listener) {
                Ok(text) => on_link(text),
                Err(err) => {
                    tracing::warn!("single-instance socket accept failed: {err}");
                    break;
                }
            }
        }
    });
}

/// Open a file through the desktop portal (`rfd` + `xdg-portal` on Linux).
pub fn pick_file_via_portal() -> Option<PathBuf> {
    rfd::FileDialog::new().pick_file()
}

/// Save-as through the desktop portal.
pub fn save_file_via_portal(default_name: &str) -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_file_name(default_name)
        .save_file()
}

// ---------------------------------------------------------------------------
// Sprint 58 — Omarchy theme following (D12) + update notice
// ---------------------------------------------------------------------------

/// Central dark brand defaults used when theme following is off or the file is invalid.
pub const CENTRAL_DARK_BG: &str = "#09090B";
pub const CENTRAL_DARK_FG: &str = "#F4F4F6";
pub const CENTRAL_DARK_ACCENT: &str = "#3B82F6";

/// Relative path under `$HOME` / `$XDG_CONFIG_HOME` parent for the active Omarchy theme.
pub const OMARCHY_THEME_REL: &str = "omarchy/current/theme/colors.toml";

/// Appearance preferences persisted under the Central config directory (not the vault).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppearancePrefs {
    /// D12 option 1: Omarchy theme following is off by default.
    #[serde(default)]
    pub omarchy_theme_follow: bool,
}

impl Default for AppearancePrefs {
    fn default() -> Self {
        Self {
            omarchy_theme_follow: false,
        }
    }
}

/// Colours mapped from an Omarchy `colors.toml` onto Central token hooks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MappedTheme {
    pub mode: String,
    pub accent: String,
    pub background: String,
    pub foreground: String,
    pub used_fallback: bool,
}

impl MappedTheme {
    pub fn central_dark() -> Self {
        Self {
            mode: "dark".to_string(),
            accent: CENTRAL_DARK_ACCENT.to_string(),
            background: CENTRAL_DARK_BG.to_string(),
            foreground: CENTRAL_DARK_FG.to_string(),
            used_fallback: true,
        }
    }
}

#[derive(Debug, Deserialize)]
struct OmarchyColorsFile {
    mode: Option<String>,
    accent: Option<String>,
    background: Option<String>,
    foreground: Option<String>,
}

fn normalize_hex(raw: &str) -> Option<String> {
    let trimmed = raw.trim().trim_matches('"').trim_matches('\'');
    let hex = trimmed.trim_start_matches('#');
    if hex.len() != 6 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    Some(format!("#{}", hex.to_ascii_uppercase()))
}

/// Resolve the Omarchy theme colours.toml path from an injectable HOME / XDG_CONFIG_HOME.
pub fn omarchy_theme_path(env: &dyn Fn(&str) -> Option<String>) -> PathBuf {
    let rel = PathBuf::from(OMARCHY_THEME_REL);
    if let Some(xdg) = absolute_dir(env, "XDG_CONFIG_HOME") {
        return xdg.join(rel);
    }
    home_dir(env).join(".config").join(rel)
}

/// Parse Omarchy `colors.toml`. Invalid or incomplete files fall back to Central dark.
pub fn map_omarchy_colors_toml(body: &str) -> MappedTheme {
    let parsed: Result<OmarchyColorsFile, _> = toml::from_str(body);
    let Ok(file) = parsed else {
        return MappedTheme::central_dark();
    };
    let Some(accent) = file.accent.as_deref().and_then(normalize_hex) else {
        return MappedTheme::central_dark();
    };
    let Some(background) = file.background.as_deref().and_then(normalize_hex) else {
        return MappedTheme::central_dark();
    };
    let Some(foreground) = file.foreground.as_deref().and_then(normalize_hex) else {
        return MappedTheme::central_dark();
    };
    let mode = file
        .mode
        .as_deref()
        .unwrap_or("dark")
        .trim()
        .to_ascii_lowercase();
    if mode != "dark" && mode != "light" {
        return MappedTheme::central_dark();
    }
    MappedTheme {
        mode,
        accent,
        background,
        foreground,
        used_fallback: false,
    }
}

/// Load and map the Omarchy theme file when it exists; otherwise Central dark.
pub fn load_omarchy_theme(path: &Path) -> MappedTheme {
    match fs::read_to_string(path) {
        Ok(body) => map_omarchy_colors_toml(&body),
        Err(_) => MappedTheme::central_dark(),
    }
}

fn appearance_prefs_path(dirs: &AppDirs) -> PathBuf {
    dirs.config.join("appearance.toml")
}

/// Load appearance preferences. Missing file → defaults (theme follow off).
pub fn load_appearance_prefs(dirs: &AppDirs) -> AppearancePrefs {
    let path = appearance_prefs_path(dirs);
    match fs::read_to_string(&path) {
        Ok(body) => toml::from_str(&body).unwrap_or_default(),
        Err(_) => AppearancePrefs::default(),
    }
}

/// Persist appearance preferences under the Central config directory (never the vault).
pub fn save_appearance_prefs(dirs: &AppDirs, prefs: &AppearancePrefs) -> io::Result<()> {
    fs::create_dir_all(&dirs.config)?;
    let body =
        toml::to_string_pretty(prefs).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    fs::write(appearance_prefs_path(dirs), body)
}

/// Toggle Omarchy theme following (appearance settings). Returns the new value.
pub fn set_omarchy_theme_follow(dirs: &AppDirs, enabled: bool) -> io::Result<bool> {
    let mut prefs = load_appearance_prefs(dirs);
    prefs.omarchy_theme_follow = enabled;
    save_appearance_prefs(dirs, &prefs)?;
    Ok(prefs.omarchy_theme_follow)
}

/// Resolve the theme that should be applied for this start.
///
/// When following is disabled, always returns Central dark without reading the file.
pub fn resolve_startup_theme(dirs: &AppDirs, env: &dyn Fn(&str) -> Option<String>) -> MappedTheme {
    let prefs = load_appearance_prefs(dirs);
    if !prefs.omarchy_theme_follow {
        return MappedTheme::central_dark();
    }
    load_omarchy_theme(&omarchy_theme_path(env))
}

/// Non-blocking update notice. Never writes into the vault.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateNotice {
    pub running_version: String,
    pub latest_version: String,
    pub source: String,
}

/// Compare `running` to `latest` using build-stamp + SemVer rules (versioning.md §0–§1b).
pub fn version_is_newer(latest: &str, running: &str) -> bool {
    db_core::release_stamp::release_is_newer(latest, running)
}

/// Read the installed pacman version for `central-desktop` when pacman is available.
pub fn read_pacman_package_version(package: &str) -> Option<String> {
    let output = std::process::Command::new("pacman")
        .args(["-Qi", package])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    for line in stdout.lines() {
        if let Some(rest) = line.strip_prefix("Version") {
            let mut value = rest
                .trim()
                .trim_start_matches(':')
                .trim()
                .split('-')
                .next()
                .unwrap_or("")
                .trim()
                .to_string();
            if let Some((_, ver)) = value.split_once(':') {
                value = ver.to_string();
            }
            let value = value.as_str();
            if !value.is_empty() {
                return Some(value.to_string());
            }
        }
    }
    None
}

/// Fetch the latest GitHub release tag for PoweredUpLabs/Central when network is allowed.
pub fn read_github_latest_release_tag() -> Option<String> {
    let body = ureq::get("https://api.github.com/repos/PoweredUpLabs/Central/releases/latest")
        .set("User-Agent", "central-desktop")
        .set("Accept", "application/vnd.github+json")
        .call()
        .ok()?
        .into_string()
        .ok()?;
    let json: serde_json::Value = serde_json::from_str(&body).ok()?;
    json.get("tag_name")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

/// Build an update notice when a newer package/release is known.
///
/// `latest_override` lets tests inject a version without touching the network or pacman.
/// When `None`, tries pacman then GitHub releases. Writes nothing into `vault_dir`.
pub fn check_update_notice(
    running_version: &str,
    vault_dir: &Path,
    latest_override: Option<&str>,
) -> Option<UpdateNotice> {
    let _ = vault_dir; // intentionally unused: update path must not touch the vault
    let (latest, source) = if let Some(v) = latest_override {
        (v.to_string(), "override".to_string())
    } else if let Some(v) = read_pacman_package_version("central-desktop") {
        (v, "pacman".to_string())
    } else {
        let v = read_github_latest_release_tag()?;
        (v, "github-releases".to_string())
    };
    if !version_is_newer(&latest, running_version) {
        return None;
    }
    Some(UpdateNotice {
        running_version: running_version.to_string(),
        latest_version: latest,
        source,
    })
}

/// Persist a non-blocking update notice under the state directory (not the vault).
pub fn write_update_notice_state(dirs: &AppDirs, notice: &UpdateNotice) -> io::Result<PathBuf> {
    fs::create_dir_all(&dirs.state)?;
    let path = dirs.state.join("update-notice.txt");
    let body = format!(
        "running={}\nlatest={}\nsource={}\nmessage=A newer central-desktop package is available. Upgrade with pacman/yay; Central will not write into the vault.\n",
        notice.running_version, notice.latest_version, notice.source
    );
    fs::write(&path, body)?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn env_map<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
        let map: HashMap<&str, &str> = pairs.iter().copied().collect();
        move |key| map.get(key).map(|v| (*v).to_string())
    }

    #[test]
    fn app_id_is_central() {
        assert_eq!(APP_ID, "central");
    }

    #[test]
    fn xdg_dirs_default_under_home() {
        let env = env_map(&[("HOME", "/home/joshua")]);
        let dirs = app_dirs_for(HostOs::Unix, &env);
        assert_eq!(
            dirs.data,
            PathBuf::from("/home/joshua/.local/share/central")
        );
        assert_eq!(dirs.config, PathBuf::from("/home/joshua/.config/central"));
        assert_eq!(
            dirs.state,
            PathBuf::from("/home/joshua/.local/state/central")
        );
        assert_eq!(dirs.cache, PathBuf::from("/home/joshua/.cache/central"));
        assert!(dirs.runtime.is_none());
    }

    #[test]
    fn xdg_dirs_honour_unix_absolute_overrides() {
        // Must pass on Windows CI too: XDG absolute means leading `/`, not Path::is_absolute.
        let env = env_map(&[
            ("HOME", "/home/joshua"),
            ("XDG_DATA_HOME", "/xdg/data"),
            ("XDG_CONFIG_HOME", "/xdg/config"),
            ("XDG_STATE_HOME", "/xdg/state"),
            ("XDG_CACHE_HOME", "/xdg/cache"),
            ("XDG_RUNTIME_DIR", "/run/user/1000"),
        ]);
        let dirs = app_dirs_for(HostOs::Unix, &env);
        assert_eq!(dirs.data, PathBuf::from("/xdg/data/central"));
        assert_eq!(dirs.config, PathBuf::from("/xdg/config/central"));
        assert_eq!(dirs.state, PathBuf::from("/xdg/state/central"));
        assert_eq!(dirs.cache, PathBuf::from("/xdg/cache/central"));
        assert_eq!(dirs.runtime, Some(PathBuf::from("/run/user/1000/central")));
    }

    #[test]
    fn xdg_dirs_ignore_relative_overrides() {
        let env = env_map(&[
            ("HOME", "/home/joshua"),
            ("XDG_DATA_HOME", "relative/data"),
            ("XDG_CACHE_HOME", "./cache"),
        ]);
        let dirs = app_dirs_for(HostOs::Unix, &env);
        assert_eq!(
            dirs.data,
            PathBuf::from("/home/joshua/.local/share/central")
        );
        assert_eq!(dirs.cache, PathBuf::from("/home/joshua/.cache/central"));
    }
}
