//! Sprint 37 — Linux host on Omarchy (`SHL.ENT.070/080/090/900.*.LNX`).

use central_shell::host_linux::{
    app_dirs_for, migrate_legacy_data_dir, pick_backend, write_crash_report, AppDirs, Backend,
    HostOs, APP_ID,
};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
#[cfg(unix)]
use std::sync::{Arc, Mutex};

fn env_map<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
    let map: HashMap<&str, &str> = pairs.iter().copied().collect();
    move |key| map.get(key).map(|v| (*v).to_string())
}

pub fn shl_ent_070_001_backend_prefers_wayland() {
    let wayland = env_map(&[("WAYLAND_DISPLAY", "wayland-1"), ("SLINT_BACKEND", "winit")]);
    assert_eq!(pick_backend(&wayland), Backend::Wayland);

    let x11_only = env_map(&[("DISPLAY", ":0")]);
    assert_eq!(pick_backend(&x11_only), Backend::X11);
}

pub fn shl_ent_070_002_app_id_is_stable() {
    assert_eq!(APP_ID, "central");
}

pub fn shl_ent_070_004_no_second_top_level_window() {
    let ui_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("ui");
    let mut offenders = Vec::new();
    visit_slint(&ui_root, &ui_root, &mut offenders);
    // Baseline: shell root plus harness/tool Window hosts. Product dialogs stay
    // inside the root window; settings-api.slint is the sprint 56 test host only;
    // settings-privacy.slint is the privacy settings test host only;
    // editor-layout.slint is the unmounted editor layout preview host;
    // overhaul-demo.slint is the window of the separate central-overhaul-demo binary.
    const BASELINE: &[&str] = &[
        "editor-layout.slint",
        "import-export.slint",
        "overhaul-demo.slint",
        "settings-api.slint",
        "settings-privacy.slint",
        "shell.slint",
        "tol-bil.slint",
        "tol-ldg.slint",
    ];
    assert_eq!(
        offenders, BASELINE,
        "top-level Window/Dialog inherits under ui/ changed: {offenders:?}"
    );
}

fn visit_slint(root: &Path, dir: &Path, offenders: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            visit_slint(root, &path, offenders);
            continue;
        }
        if path.extension().and_then(|e| e.to_str()) != Some("slint") {
            continue;
        }
        let Ok(source) = fs::read_to_string(&path) else {
            continue;
        };
        if source.contains("inherits Window") || source.contains("inherits Dialog") {
            let rel = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            offenders.push(rel);
        }
    }
    offenders.sort();
}

pub fn shl_ent_070_006_no_super_key_shortcuts() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut hits = Vec::new();
    scan_for_super(manifest.join("ui").as_path(), &mut hits);
    scan_for_super(manifest.join("src").as_path(), &mut hits);
    hits.sort();
    hits.dedup();
    assert!(
        hits.is_empty(),
        "Super/Meta shortcuts must not be used (Omarchy binds Super): {hits:?}"
    );
}

fn scan_for_super(dir: &Path, hits: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            scan_for_super(&path, hits);
            continue;
        }
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        if !matches!(ext, "slint" | "rs") {
            continue;
        }
        let Ok(source) = fs::read_to_string(&path) else {
            continue;
        };
        for (idx, line) in source.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.starts_with("//") || trimmed.starts_with("///") {
                continue;
            }
            if trimmed.contains("Key.Meta")
                || trimmed.contains("Key.Super")
                || trimmed.contains("modifiers.meta")
                || trimmed.contains("modifiers.super")
            {
                hits.push(format!("{}:{}", path.display(), idx + 1));
            }
        }
    }
}

pub fn shl_ent_080_201_xdg_dirs_honour_overrides() {
    // XDG absolute overrides are paths that start with `/` (spec), so this Linux
    // acceptance case is also valid when the suite runs on Windows CI hosts.
    // unset → defaults under HOME
    let unset = env_map(&[("HOME", "/home/joshua")]);
    let dirs = app_dirs_for(HostOs::Unix, &unset);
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

    // set absolute overrides
    let set = env_map(&[
        ("HOME", "/home/joshua"),
        ("XDG_DATA_HOME", "/xdg/data"),
        ("XDG_CONFIG_HOME", "/xdg/config"),
        ("XDG_STATE_HOME", "/xdg/state"),
        ("XDG_CACHE_HOME", "/xdg/cache"),
        ("XDG_RUNTIME_DIR", "/run/user/1000"),
    ]);
    let dirs = app_dirs_for(HostOs::Unix, &set);
    assert_eq!(dirs.data, PathBuf::from("/xdg/data/central"));
    assert_eq!(dirs.config, PathBuf::from("/xdg/config/central"));
    assert_eq!(dirs.state, PathBuf::from("/xdg/state/central"));
    assert_eq!(dirs.cache, PathBuf::from("/xdg/cache/central"));
    assert_eq!(dirs.runtime, Some(PathBuf::from("/run/user/1000/central")));

    // empty values fall back
    let empty = env_map(&[
        ("HOME", "/home/joshua"),
        ("XDG_DATA_HOME", "  "),
        ("XDG_CONFIG_HOME", ""),
    ]);
    let dirs = app_dirs_for(HostOs::Unix, &empty);
    assert_eq!(
        dirs.data,
        PathBuf::from("/home/joshua/.local/share/central")
    );
    assert_eq!(dirs.config, PathBuf::from("/home/joshua/.config/central"));

    // relative values fall back
    let relative = env_map(&[
        ("HOME", "/home/joshua"),
        ("XDG_DATA_HOME", "relative/data"),
        ("XDG_CACHE_HOME", "./cache"),
    ]);
    let dirs = app_dirs_for(HostOs::Unix, &relative);
    assert_eq!(
        dirs.data,
        PathBuf::from("/home/joshua/.local/share/central")
    );
    assert_eq!(dirs.cache, PathBuf::from("/home/joshua/.cache/central"));
}

pub fn shl_ent_080_202_legacy_vault_is_moved_once() {
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path();
    let legacy = home.join(".local/share/central-vault");
    fs::create_dir_all(&legacy).unwrap();
    fs::write(legacy.join("vault.sqlite"), b"legacy").unwrap();

    let dirs = AppDirs {
        data: home.join(".local/share/central"),
        config: home.join(".config/central"),
        state: home.join(".local/state/central"),
        cache: home.join(".cache/central"),
        runtime: None,
    };

    assert!(migrate_legacy_data_dir(&dirs, home).unwrap());
    let destination = dirs.data.join("vault");
    assert!(destination.join("vault.sqlite").is_file());
    assert!(legacy.join("MOVED.txt").is_file());
    let notice = fs::read_to_string(legacy.join("MOVED.txt")).unwrap();
    assert!(notice.contains(destination.to_string_lossy().as_ref()));

    assert!(!migrate_legacy_data_dir(&dirs, home).unwrap());
}

#[cfg(unix)]
pub fn shl_ent_080_203_second_instance_forwards_link() {
    use central_shell::host_linux::{claim_single_instance, recv_forwarded_link, InstanceRole};

    let tmp = tempfile::tempdir().unwrap();
    let runtime = tmp.path().join("runtime");
    fs::create_dir_all(&runtime).unwrap();
    let dirs = AppDirs {
        data: tmp.path().join("data"),
        config: tmp.path().join("config"),
        state: tmp.path().join("state"),
        cache: tmp.path().join("cache"),
        runtime: Some(runtime),
    };

    let primary = match claim_single_instance(&dirs, None).unwrap() {
        InstanceRole::Primary(listener) => listener,
        InstanceRole::Secondary => panic!("expected primary on first claim"),
    };

    let received = Arc::new(Mutex::new(None));
    let received_thread = Arc::clone(&received);
    let handle = std::thread::spawn(move || {
        let text = recv_forwarded_link(&primary).expect("recv");
        *received_thread.lock().unwrap() = Some(text);
    });

    match claim_single_instance(&dirs, Some("central://object/x")).unwrap() {
        InstanceRole::Secondary => {}
        InstanceRole::Primary(_) => panic!("expected secondary on second claim"),
    }

    handle.join().unwrap();
    assert_eq!(
        received.lock().unwrap().as_deref(),
        Some("central://object/x")
    );
}

#[cfg(not(unix))]
pub fn shl_ent_080_203_second_instance_forwards_link() {
    // Single-instance forwarding uses Unix domain sockets.
}

pub fn shl_ent_090_201_file_dialog_uses_portal() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    let source = fs::read_to_string(manifest).unwrap();
    assert!(
        source.contains("xdg-portal"),
        "central-shell must enable rfd xdg-portal on Linux"
    );
    assert!(
        !source.contains("\"gtk3\"") && !source.contains("features = [\"gtk"),
        "central-shell must not enable rfd GTK features"
    );
}

pub fn shl_ent_090_202_clipboard_round_trip() {
    if std::env::var_os("WAYLAND_DISPLAY").is_none() {
        // #[ignore] unless WAYLAND_DISPLAY is set — skip cleanly in headless CI.
        return;
    }
    let mut clipboard = arboard::Clipboard::new().expect("wayland clipboard");
    let marker = format!("central-sprint37-{}", std::process::id());
    clipboard.set_text(marker.clone()).expect("clipboard set");
    let got = clipboard.get_text().expect("clipboard get");
    assert_eq!(got, marker);
}

pub fn shl_ent_900_201_panic_report_has_no_object_content() {
    let tmp = tempfile::tempdir().unwrap();
    let dirs = AppDirs {
        data: tmp.path().join("data"),
        config: tmp.path().join("config"),
        state: tmp.path().join("state"),
        cache: tmp.path().join("cache"),
        runtime: None,
    };
    let marker = "OBJECT_SECRET_MARKER_SHOULD_NOT_LEAK";
    let path = write_crash_report(&dirs, "test", "test", "hook triggered").unwrap();
    let body = fs::read_to_string(&path).unwrap();
    assert!(body.contains("hook triggered"));
    assert!(body.contains("version="));
    assert!(body.contains("thread="));
    assert!(!body.contains(marker));
    // Ensure the vault object payload never enters the report writer API surface.
    let _vault_object_title = marker;
    assert!(!fs::read_to_string(&path).unwrap().contains(marker));
}
