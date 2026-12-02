//! Linux (Omarchy / Arch) host helpers: XDG dirs, Wayland preference, single-instance,
//! legacy vault migration, and crash reports.
//!
//! Pure path/env helpers compile on every target so unit tests can run in CI. Unix-socket
//! single-instance APIs are gated to `cfg(unix)`.

use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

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

/// Resolve Central's XDG directories from an injectable environment map.
///
/// Empty or relative `XDG_*` values are ignored (XDG Base Directory Spec).
pub fn app_dirs(env: &dyn Fn(&str) -> Option<String>) -> AppDirs {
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
        env!("CARGO_PKG_VERSION"),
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
        let dirs = app_dirs(&env);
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
        let dirs = app_dirs(&env);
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
        let dirs = app_dirs(&env);
        assert_eq!(
            dirs.data,
            PathBuf::from("/home/joshua/.local/share/central")
        );
        assert_eq!(dirs.cache, PathBuf::from("/home/joshua/.cache/central"));
    }
}
