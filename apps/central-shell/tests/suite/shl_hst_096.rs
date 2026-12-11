//! Sprint 58 — Omarchy release candidate host IDs (`SHL.HST.096.*.LNX`).

use central_shell::{
    check_update_notice, load_omarchy_theme, map_omarchy_colors_toml, omarchy_theme_path,
    resolve_startup_theme, set_omarchy_theme_follow, write_update_notice_state, AppDirs,
    MappedTheme, CENTRAL_DARK_ACCENT, CENTRAL_DARK_BG, CENTRAL_DARK_FG,
};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

fn env_map<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
    let map: HashMap<&str, &str> = pairs.iter().copied().collect();
    move |key| map.get(key).map(|v| (*v).to_string())
}

fn temp_dirs(root: &Path) -> AppDirs {
    AppDirs {
        data: root.join("data"),
        config: root.join("config"),
        state: root.join("state"),
        cache: root.join("cache"),
        runtime: None,
    }
}

/// Dewey: `SHL.HST.096.201.LNX`
pub fn shl_hst_096_201_theme_follow_maps_and_falls_back() {
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().join("home");
    let theme_dir = home.join(".config/omarchy/current/theme");
    fs::create_dir_all(&theme_dir).unwrap();
    let theme_path = theme_dir.join("colors.toml");
    fs::write(
        &theme_path,
        r##"
mode = "dark"
accent = "#7aa2f7"
background = "#1a1b26"
foreground = "#a9b1d6"
"##,
    )
    .unwrap();

    let home_str = home.to_str().unwrap().to_string();
    let env_pairs = [("HOME", home_str.as_str())];
    let env = env_map(&env_pairs);
    assert_eq!(omarchy_theme_path(&env), theme_path);

    let mapped = load_omarchy_theme(&theme_path);
    assert!(!mapped.used_fallback);
    assert_eq!(mapped.accent, "#7AA2F7");
    assert_eq!(mapped.background, "#1A1B26");
    assert_eq!(mapped.foreground, "#A9B1D6");
    assert_eq!(mapped.mode, "dark");

    let invalid = map_omarchy_colors_toml("not = [valid\n");
    assert!(invalid.used_fallback);
    assert_eq!(invalid.accent, CENTRAL_DARK_ACCENT);
    assert_eq!(invalid.background, CENTRAL_DARK_BG);
    assert_eq!(invalid.foreground, CENTRAL_DARK_FG);

    let dirs = temp_dirs(tmp.path());
    // Default off: resolve does not apply Omarchy colours even when the file exists.
    let off = resolve_startup_theme(&dirs, &env);
    assert!(off.used_fallback);

    set_omarchy_theme_follow(&dirs, true).unwrap();
    let on = resolve_startup_theme(&dirs, &env);
    assert!(!on.used_fallback);
    assert_eq!(on.accent, "#7AA2F7");

    // Invalid file while follow is on → Central dark.
    fs::write(&theme_path, "accent = \"nope\"\n").unwrap();
    let fallback = resolve_startup_theme(&dirs, &env);
    assert!(fallback.used_fallback);
    assert_eq!(fallback, MappedTheme::central_dark());
}

/// Dewey: `SHL.HST.096.202.LNX`
pub fn shl_hst_096_202_update_notice_does_not_touch_vault() {
    let tmp = tempfile::tempdir().unwrap();
    let dirs = temp_dirs(tmp.path());
    let vault = dirs.data.join("vault");
    fs::create_dir_all(&vault).unwrap();
    let marker = vault.join("vault.sqlite");
    fs::write(&marker, b"vault-bytes-must-stay").unwrap();
    let before = fs::read(&marker).unwrap();
    let meta_before = fs::metadata(&marker).unwrap();

    let notice = check_update_notice("26.12.03b1", &vault, Some("26.12.04b2"))
        .expect("newer batch override must produce a notice");
    assert_eq!(notice.latest_version, "26.12.04b2");
    assert_eq!(notice.running_version, "26.12.03b1");

    assert!(
        check_update_notice("0.0.2", &vault, Some("0.0.2-nightly.20261203.3")).is_none(),
        "nightly must not rank newer than the release it leads to"
    );

    let state_path = write_update_notice_state(&dirs, &notice).unwrap();
    assert!(state_path.starts_with(&dirs.state));
    assert!(!state_path.starts_with(&vault));

    let after = fs::read(&marker).unwrap();
    assert_eq!(before, after, "update notice must not rewrite vault files");
    let meta_after = fs::metadata(&marker).unwrap();
    assert_eq!(
        meta_before.modified().ok(),
        meta_after.modified().ok(),
        "vault mtime must be unchanged"
    );
    // Running ahead of the latest batch gives no notice. Both sides are batch stamps:
    // a batch stamp against a plain SemVer is ranked by db_core::release_stamp
    // (`release_is_newer("v26.12.02b2", "0.0.2")` is true, CNTRL-B-001).
    assert!(
        check_update_notice("26.12.05b1", &vault, Some("26.12.02b2")).is_none(),
        "running ahead of latest must not notice"
    );
}

/// Dewey: `SHL.HST.096.101.LNX`
pub fn shl_hst_096_101_no_super_shortcuts() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut hits = Vec::new();
    scan_for_super(manifest.join("ui").as_path(), &mut hits);
    scan_for_super(manifest.join("src").as_path(), &mut hits);
    hits.sort();
    hits.dedup();
    assert!(
        hits.is_empty(),
        "no shortcut binding may use Super/Meta (Omarchy owns Super): {hits:?}"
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
