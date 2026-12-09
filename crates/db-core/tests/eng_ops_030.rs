//! Dewey: `ENG.OPS.030.*.BLD` — Omarchy / Arch packaging (sprint 41).

use db_core::release_stamp::{pacman_version_prefers, PACMAN_EPOCH};
use std::fs;
use std::path::{Path, PathBuf};

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("workspace root")
}

fn read(root: &Path, rel: &str) -> String {
    let path = root.join(rel);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

fn pkgbuild_field_values(body: &str, field: &str) -> Vec<String> {
    let mut values = Vec::new();
    let mut collecting = false;
    let mut paren_depth = 0i32;
    for line in body.lines() {
        let trimmed = line.trim();
        if !collecting {
            if let Some(rest) = trimmed.strip_prefix(field) {
                let rest = rest.trim_start();
                if let Some(rest) = rest.strip_prefix('=') {
                    let rest = rest.trim_start();
                    if rest.starts_with('(') {
                        collecting = true;
                        paren_depth = 0;
                        for ch in rest.chars() {
                            match ch {
                                '(' => paren_depth += 1,
                                ')' => paren_depth -= 1,
                                _ => {}
                            }
                        }
                        for token in rest
                            .trim_start_matches('(')
                            .trim_end_matches(')')
                            .split_whitespace()
                        {
                            let token = token.trim_matches(|c| c == '\'' || c == '"');
                            if !token.is_empty() && token != "(" && token != ")" {
                                values.push(token.to_string());
                            }
                        }
                        if paren_depth <= 0 {
                            collecting = false;
                        }
                        continue;
                    }
                    values.push(rest.trim_matches(|c| c == '\'' || c == '"').to_string());
                }
            }
            continue;
        }
        for ch in trimmed.chars() {
            match ch {
                '(' => paren_depth += 1,
                ')' => paren_depth -= 1,
                _ => {}
            }
        }
        for token in trimmed.trim_end_matches(')').split_whitespace() {
            let token = token.trim_matches(|c| c == '\'' || c == '"');
            if !token.is_empty() {
                values.push(token.to_string());
            }
        }
        if paren_depth <= 0 {
            collecting = false;
        }
    }
    values
}

fn srcinfo_values(body: &str, key: &str) -> Vec<String> {
    body.lines()
        .filter_map(|line| {
            let line = line.trim();
            line.strip_prefix(key)
                .and_then(|rest| rest.strip_prefix(" = "))
                .map(|v| v.trim().to_string())
        })
        .collect()
}

/// Dewey: `ENG.OPS.030.201.BLD`
#[test]
fn eng_ops_030_201_source_pkgbuild_installs_expected_files() {
    let root = workspace_root();
    let body = read(&root, "packaging/arch/central-desktop/PKGBUILD");
    assert!(
        body.contains("license=('MIT')") || body.contains("license=(\"MIT\")"),
        "source PKGBUILD must declare MIT"
    );
    for path in [
        "/usr/bin/central",
        "/usr/share/applications/central.desktop",
        "/usr/share/icons/hicolor/scalable/apps/central.svg",
        "/usr/share/icons/hicolor/256x256/apps/central.png",
        "/usr/share/licenses/central-desktop/LICENSE",
    ] {
        assert!(body.contains(path), "source PKGBUILD must install {path}");
    }
    assert!(
        body.contains("cargo build --release --locked -p central-shell"),
        "source PKGBUILD must build central-shell with --release --locked"
    );
}

/// Dewey: `ENG.OPS.030.202.BLD`
#[test]
fn eng_ops_030_202_bin_pkgbuild_has_real_checksum() {
    let root = workspace_root();
    let body = read(&root, "packaging/arch/central-desktop-bin/PKGBUILD");
    let sums = pkgbuild_field_values(&body, "sha256sums");
    assert!(
        !sums.is_empty() && sums.iter().all(|s| s != "SKIP"),
        "bin PKGBUILD sha256sums must not be SKIP: {sums:?}"
    );
    let conflicts = pkgbuild_field_values(&body, "conflicts");
    assert!(
        conflicts.iter().any(|c| c == "central-desktop"),
        "bin PKGBUILD must conflict with central-desktop: {conflicts:?}"
    );
}

/// Dewey: `ENG.OPS.030.203.BLD`
#[test]
fn eng_ops_030_203_git_pkgbuild_tracks_staging() {
    let root = workspace_root();
    let body = read(&root, "packaging/arch/central-desktop-git/PKGBUILD");
    assert!(
        body.contains("#branch=staging") || body.contains("branch=staging"),
        "git PKGBUILD must track the staging branch"
    );
    assert!(
        body.contains("pkgver()"),
        "git PKGBUILD must define pkgver()"
    );
    let provides = pkgbuild_field_values(&body, "provides");
    let conflicts = pkgbuild_field_values(&body, "conflicts");
    assert!(
        provides.iter().any(|p| p == "central-desktop"),
        "git PKGBUILD must provide central-desktop"
    );
    assert!(
        conflicts.iter().any(|c| c == "central-desktop"),
        "git PKGBUILD must conflict with central-desktop"
    );
}

/// Dewey: `ENG.OPS.030.204.BLD`
#[test]
fn eng_ops_030_204_release_tarball_contents() {
    let root = workspace_root();
    let script = read(&root, "scripts/release.sh");
    for needle in [
        "packaging/linux/central.desktop",
        "packaging/linux/icons/central.svg",
        "packaging/linux/icons/central-256.png",
        "LICENSE",
        "x86_64-linux",
        "SHA256SUMS",
    ] {
        assert!(
            script.contains(needle),
            "release.sh must install or reference {needle} in the linux tarball"
        );
    }
    assert!(
        script.contains("strip "),
        "release.sh must strip the binary"
    );

    let workflow = read(&root, ".github/workflows/linux-release.yml");
    assert!(
        workflow.contains("release.sh build"),
        "linux-release.yml must delegate linux staging to release.sh"
    );
    assert!(
        workflow.contains("INSTALL-pacman.pkg.tar.zst"),
        "linux-release.yml pacman artifact path must match release.sh INSTALL name"
    );
}

/// Dewey: `ENG.OPS.030.101.BLD`
#[test]
fn eng_ops_030_101_srcinfo_matches_pkgbuild() {
    let root = workspace_root();
    for dir in [
        "packaging/arch/central-desktop",
        "packaging/arch/central-desktop-bin",
        "packaging/arch/central-desktop-git",
    ] {
        let pkg = read(&root, &format!("{dir}/PKGBUILD"));
        let src = read(&root, &format!("{dir}/.SRCINFO"));
        let pkgname = pkgbuild_field_values(&pkg, "pkgname");
        let src_pkgname = srcinfo_values(&src, "pkgname");
        assert_eq!(
            pkgname, src_pkgname,
            "{dir}: pkgname mismatch PKGBUILD={pkgname:?} SRCINFO={src_pkgname:?}"
        );

        let pkgver = pkgbuild_field_values(&pkg, "pkgver");
        let src_pkgver = srcinfo_values(&src, "pkgver");
        let epoch = pkgbuild_field_values(&pkg, "epoch");
        let src_epoch = srcinfo_values(&src, "epoch");
        assert_eq!(
            epoch, src_epoch,
            "{dir}: epoch mismatch PKGBUILD={epoch:?} SRCINFO={src_epoch:?}"
        );
        assert_eq!(
            epoch,
            vec![PACMAN_EPOCH.to_string()],
            "{dir}: PKGBUILD must set epoch={PACMAN_EPOCH}"
        );
        // git package computes pkgver() at build time; SRCINFO keeps a placeholder.
        if !dir.ends_with("central-desktop-git") {
            assert_eq!(
                pkgver, src_pkgver,
                "{dir}: pkgver mismatch PKGBUILD={pkgver:?} SRCINFO={src_pkgver:?}"
            );
        } else {
            assert!(
                !src_pkgver.is_empty(),
                "{dir}: SRCINFO must still list a pkgver placeholder"
            );
        }

        let depends = pkgbuild_field_values(&pkg, "depends");
        let src_depends = srcinfo_values(&src, "depends");
        assert_eq!(
            depends, src_depends,
            "{dir}: depends mismatch PKGBUILD={depends:?} SRCINFO={src_depends:?}"
        );
    }

    // The three packages agree on the desktop package name and binary install path.
    let source = read(&root, "packaging/arch/central-desktop/PKGBUILD");
    let bin = read(&root, "packaging/arch/central-desktop-bin/PKGBUILD");
    let git = read(&root, "packaging/arch/central-desktop-git/PKGBUILD");
    for body in [&source, &bin, &git] {
        assert!(
            body.contains("/usr/bin/central"),
            "every package must install /usr/bin/central"
        );
    }
    assert!(
        pkgbuild_field_values(&bin, "conflicts")
            .iter()
            .any(|c| c == "central-desktop")
            && pkgbuild_field_values(&git, "conflicts")
                .iter()
                .any(|c| c == "central-desktop"),
        "-bin and -git must conflict with central-desktop"
    );
}

/// CNTRL-T-003 — pacman epoch vs date batch pkgver (ENG.OPS.030 / ENG.OPS.020.203).
#[test]
fn eng_ops_030_205_pacman_epoch_orders_semver_above_date_batches() {
    let root = workspace_root();
    let script = read(&root, "scripts/release.sh");
    assert!(
        script.contains("epoch=${PACMAN_EPOCH}") || script.contains("epoch="),
        "release.sh must set pacman epoch when building packages"
    );
    assert!(
        pacman_version_prefers(1, "0.0.2", 0, "26.12.02b3"),
        "epoch=1 + SemVer pkgver must beat legacy epoch=0 + date batch pkgver"
    );
}
