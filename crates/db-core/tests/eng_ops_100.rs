//! Dewey: `ENG.OPS.100.101.BLD`, `ENG.OPS.100.102.BLD`, `ENG.OPS.100.201.BLD`
//! — local Windows release builds, NSIS installer, and byte-for-byte production promotion.

use std::fs;
use std::path::{Path, PathBuf};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("workspace root")
}

fn read(root: &Path, rel: &str) -> String {
    fs::read_to_string(root.join(rel)).unwrap_or_else(|e| panic!("failed to read {rel}: {e}"))
}

/// Dewey: `ENG.OPS.100.101.BLD`
#[test]
fn eng_ops_100_101_release_script_builds_windows() {
    let root = repo_root();
    let script = read(&root, "scripts/release.sh");

    for step in ["step_windows()", "step_upload()", "step_verify()"] {
        assert!(
            script.contains(step),
            "scripts/release.sh must define {step}"
        );
    }
    assert!(
        script.contains("cargo xwin build") && script.contains("--target x86_64-pc-windows-msvc"),
        "scripts/release.sh must have the cargo-xwin cross-compile branch for x86_64-pc-windows-msvc"
    );
    assert!(
        script.contains("HOST_IS_WINDOWS")
            && script.contains("cargo build --release --locked --target x86_64-pc-windows-msvc"),
        "scripts/release.sh must have the native Windows build branch"
    );
    for name in [
        "INSTALL-win11-x64.exe",
        "PORTABLE-win11-x64.zip",
        "SMOKE-win11-x64.exe",
    ] {
        assert!(
            script.contains(name),
            "scripts/release.sh must stage {name}"
        );
    }
    assert!(
        script.contains("bsdtar"),
        "scripts/release.sh must build the Windows portable zip with bsdtar"
    );
    assert!(
        script.contains("--no-windows"),
        "scripts/release.sh must support --no-windows for split-host builds"
    );
    assert!(
        script.contains("--no-upload") && script.contains("maybe_upload_after_windows"),
        "scripts/release.sh must support --no-upload and upload Windows artifacts after the windows step"
    );
    assert!(
        script.contains("gh auth status") && script.contains("gh_auth_ok"),
        "scripts/release.sh must check gh authentication before draft upload"
    );
}

/// Dewey: `ENG.OPS.100.102.BLD`
#[test]
fn eng_ops_100_102_windows_installer_script() {
    let root = repo_root();
    let nsi = read(&root, "packaging/windows/central.nsi");
    let script = read(&root, "scripts/release.sh");

    assert!(
        nsi.contains("RequestExecutionLevel user"),
        "central.nsi must install per-user without an admin prompt"
    );
    assert!(
        nsi.contains(r#"InstallDir "$LOCALAPPDATA\Programs\Central""#),
        "central.nsi must install to $LOCALAPPDATA\\Programs\\Central"
    );
    assert!(
        nsi.contains("$SMPROGRAMS"),
        "central.nsi must create a Start menu shortcut"
    );
    assert!(
        nsi.contains("Section /o") && nsi.contains("$DESKTOP"),
        "central.nsi must keep the desktop shortcut in an optional (/o) section off by default"
    );
    assert!(
        nsi.contains("HKCU") && nsi.contains("Uninstall\\Central"),
        "central.nsi must register its uninstall entry under HKCU"
    );

    let uninstall_start = nsi
        .find("Section \"Uninstall\"")
        .expect("central.nsi must have an Uninstall section");
    let uninstall_section = &nsi[uninstall_start..];
    assert!(
        !uninstall_section.contains("$APPDATA"),
        "uninstall section must never touch $APPDATA"
    );
    assert!(
        !uninstall_section.contains(r"$LOCALAPPDATA\Central"),
        "uninstall section must never touch $LOCALAPPDATA\\Central"
    );

    assert!(
        script.contains("makensis")
            && script.contains("packaging/windows/central.nsi")
            && script.contains("${WIN_INSTALL}"),
        "scripts/release.sh must call makensis on packaging/windows/central.nsi to produce WIN_INSTALL"
    );
}

/// Dewey: `ENG.OPS.100.201.BLD`
#[cfg(unix)]
#[test]
fn eng_ops_100_201_promote_copies_tested_batch() {
    use std::os::unix::fs::PermissionsExt;
    use std::process::Command;

    let root = repo_root();
    let fixture = tempfile::tempdir().expect("tempdir");
    let batch = "v26.12.20b1";

    let smoke_name = format!("Central-{batch}-SMOKE-binary");
    let win_inst_name = format!("Central-{batch}-INSTALL-win11-x64.exe");
    let smoke_path = fixture.path().join(&smoke_name);
    let win_inst_path = fixture.path().join(&win_inst_name);

    fs::write(
        &smoke_path,
        format!("#!/usr/bin/env sh\necho \"central 0.1.0 (batch {batch})\"\n"),
    )
    .expect("write fake smoke");
    fs::set_permissions(&smoke_path, fs::Permissions::from_mode(0o755)).expect("chmod");
    fs::write(&win_inst_path, b"MZfake-installer-bytes").expect("write fake installer");

    let sha_out = Command::new("sha256sum")
        .current_dir(fixture.path())
        .args([&smoke_name, &win_inst_name])
        .output()
        .expect("sha256sum");
    assert!(sha_out.status.success(), "sha256sum fixture failed");
    fs::write(fixture.path().join("SHA256SUMS"), &sha_out.stdout).expect("write SHA256SUMS");

    let out_dir = root.join("releases/v0.1.0");
    let _ = fs::remove_dir_all(&out_dir);

    let ok = Command::new("bash")
        .current_dir(&root)
        .env("RELEASE_PROMOTE_FROM", fixture.path())
        .args([
            "scripts/release.sh",
            "promote",
            "v0.1.0",
            "--build-stamp",
            batch,
            "--dry-run",
        ])
        .output()
        .expect("run promote");
    assert!(
        ok.status.success(),
        "promote should succeed; stderr:\n{}",
        String::from_utf8_lossy(&ok.stderr)
    );

    let promoted_smoke = out_dir.join("arch/Central-v0.1.0-SMOKE-binary");
    let promoted_win = out_dir.join("windows/Central-v0.1.0-INSTALL-win11-x64.exe");
    assert!(
        promoted_smoke.is_file(),
        "promoted Linux smoke file missing"
    );
    assert!(promoted_win.is_file(), "promoted Windows installer missing");
    assert_eq!(
        fs::read(&promoted_smoke).unwrap(),
        fs::read(&smoke_path).unwrap(),
        "promoted smoke binary must match batch byte-for-byte"
    );
    assert_eq!(
        fs::read(&promoted_win).unwrap(),
        fs::read(&win_inst_path).unwrap(),
        "promoted Windows installer must match batch byte-for-byte"
    );

    let promoted_sums =
        fs::read_to_string(out_dir.join("SHA256SUMS")).expect("promoted SHA256SUMS");
    let orig_sums = String::from_utf8(sha_out.stdout).unwrap();
    let orig_win_hash = orig_sums
        .lines()
        .find(|l| l.contains(&win_inst_name))
        .unwrap()
        .split_whitespace()
        .next()
        .unwrap();
    assert!(
        promoted_sums.contains(orig_win_hash)
            && promoted_sums.contains("Central-v0.1.0-INSTALL-win11-x64.exe"),
        "promoted SHA256SUMS must preserve hash with new filename"
    );

    // Refusal when the batch smoke binary reports the wrong app version (0.0.2).
    fs::write(
        &smoke_path,
        format!("#!/usr/bin/env sh\necho \"central 0.0.2 (batch {batch})\"\n"),
    )
    .expect("rewrite wrong-version smoke");
    let bad_sha = Command::new("sha256sum")
        .current_dir(fixture.path())
        .args([&smoke_name, &win_inst_name])
        .output()
        .expect("sha256sum bad");
    fs::write(fixture.path().join("SHA256SUMS"), &bad_sha.stdout).expect("write bad SHA256SUMS");

    let bad = Command::new("bash")
        .current_dir(&root)
        .env("RELEASE_PROMOTE_FROM", fixture.path())
        .args([
            "scripts/release.sh",
            "promote",
            "v0.1.0",
            "--build-stamp",
            batch,
            "--dry-run",
        ])
        .output()
        .expect("run bad promote");
    assert!(
        !bad.status.success(),
        "promote must refuse when batch binary prints 0.0.2 instead of 0.1.0"
    );

    let _ = fs::remove_dir_all(&out_dir);
}
