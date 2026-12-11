//! Dewey: `ENG.OPS.020.*.BLD` — CI, toolchain, and licence harness (sprint 34).

use db_core::release_stamp::{
    is_build_number_stamp, is_semver_release_tag, production_traceability_note,
    validate_release_tag, ReleaseChannel,
};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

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

fn is_dewey_v4_id(s: &str) -> bool {
    let parts: Vec<&str> = s.split('.').collect();
    if parts.len() != 5 {
        return false;
    }
    let [lll, mmm, sss, fff, ppp] = [parts[0], parts[1], parts[2], parts[3], parts[4]];
    lll.len() == 3
        && lll.chars().all(|c| c.is_ascii_uppercase())
        && mmm.len() == 3
        && mmm.chars().all(|c| c.is_ascii_uppercase())
        && sss.len() == 3
        && sss.chars().all(|c| c.is_ascii_digit())
        && fff.len() == 3
        && fff.chars().all(|c| c.is_ascii_digit())
        && ppp.len() == 3
        && ppp.chars().all(|c| c.is_ascii_uppercase())
}

fn extract_dewey_ids(text: &str) -> Vec<String> {
    let mut ids = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while i + 14 < bytes.len() {
        if bytes[i] == b'`' {
            if let Some(end) = text[i + 1..].find('`') {
                let candidate = &text[i + 1..i + 1 + end];
                if is_dewey_v4_id(candidate) {
                    ids.push(candidate.to_string());
                }
                i += 1 + end + 1;
                continue;
            }
        }
        i += 1;
    }
    ids.sort();
    ids.dedup();
    ids
}

fn id_to_snake(id: &str) -> String {
    // Test names follow docs/testing/test-tags.md: LLL_MMM_SSS_FFF without the
    // platform suffix (DSK/COR/…). Full five-segment snake is also accepted.
    id.to_ascii_lowercase().replace('.', "_")
}

fn id_to_snake_no_platform(id: &str) -> String {
    let parts: Vec<&str> = id.split('.').collect();
    parts[..4]
        .iter()
        .map(|p| p.to_ascii_lowercase())
        .collect::<Vec<_>>()
        .join("_")
}

fn collect_test_fn_names(root: &Path) -> Vec<String> {
    let mut names = Vec::new();
    let mut walk = |dir: &Path| {
        let mut stack = vec![dir.to_path_buf()];
        while let Some(cur) = stack.pop() {
            let Ok(entries) = fs::read_dir(&cur) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
                    if name == "target" || name == ".git" {
                        continue;
                    }
                    stack.push(path);
                    continue;
                }
                if path.extension().and_then(|s| s.to_str()) != Some("rs") {
                    continue;
                }
                let Ok(text) = fs::read_to_string(&path) else {
                    continue;
                };
                for cap in regex_fn_names(&text) {
                    names.push(cap);
                }
            }
        }
    };
    walk(&root.join("apps"));
    walk(&root.join("crates"));
    walk(&root.join("extensions"));
    walk(&root.join("plugins"));
    names.sort();
    names.dedup();
    names
}

fn regex_fn_names(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        // Shell harnesses (sprint 34) expose cases as `pub fn` for subprocess dispatch.
        let rest = trimmed
            .strip_prefix("pub fn ")
            .or_else(|| trimmed.strip_prefix("fn "));
        if let Some(rest) = rest {
            let name: String = rest
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            if !name.is_empty() {
                out.push(name);
            }
        }
    }
    out
}

/// Dewey: `ENG.OPS.020.201.BLD`
#[test]
fn eng_ops_020_201_toolchain_file_is_pinned_and_used_by_workflows() {
    let root = workspace_root();
    let toolchain = read(&root, "rust-toolchain.toml");
    let channel = toolchain
        .lines()
        .find_map(|l| {
            l.trim()
                .strip_prefix("channel")
                .and_then(|r| r.split('=').nth(1))
                .map(|v| v.trim().trim_matches('"').to_string())
        })
        .expect("channel in rust-toolchain.toml");
    assert!(
        channel.chars().all(|c| c.is_ascii_digit() || c == '.') && channel.split('.').count() >= 3,
        "channel must be a full version, got {channel}"
    );

    for rel in [
        ".github/workflows/cargo-test.yml",
        ".github/workflows/linux-release.yml",
        ".github/workflows/win11-shell.yml",
    ] {
        let body = read(&root, rel);
        assert!(
            !body.contains("rust-toolchain@stable"),
            "{rel} must not install @stable"
        );
        assert!(
            body.contains("rust-toolchain.toml"),
            "{rel} must reference rust-toolchain.toml"
        );
        assert!(
            body.contains(&format!("toolchain: \"{channel}\""))
                || body.contains(&format!("toolchain: '{channel}'"))
                || body.contains(&format!("toolchain: {channel}")),
            "{rel} must install the pinned channel {channel}"
        );
    }
}

/// Dewey: `ENG.OPS.020.202.BLD`
///
/// CI runs on GitHub Actions again (the repo is public). Workflows start only on the
/// events below: a pull request into staging tests the crates it changed
/// (pr-checks.yml), a push to staging and the nightly schedule run the full suite
/// (cargo-test.yml), the Arch checks run weekly, and release builds start by hand or
/// on a pushed v* stamp tag.
#[test]
fn eng_ops_020_202_workflows_start_on_staging_or_by_hand() {
    let root = workspace_root();
    let dir = root.join(".github/workflows");
    let allowed = ["workflow_dispatch", "push", "pull_request", "schedule"];
    let mut triggers_by_file = std::collections::BTreeMap::new();
    for entry in fs::read_dir(&dir).expect("read .github/workflows") {
        let path = entry.expect("dir entry").path();
        if path.extension().and_then(|e| e.to_str()) != Some("yml") {
            continue;
        }
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let rel = format!(".github/workflows/{name}");
        let body = read(&root, &rel);
        // The `on:` block runs from its line to the next top-level key.
        let mut in_on = false;
        let mut triggers = Vec::new();
        let mut section = String::new();
        for line in body.lines() {
            if line.trim_start().starts_with('#') || line.trim().is_empty() {
                continue;
            }
            if !line.starts_with(' ') {
                in_on = line.trim_end() == "on:";
                continue;
            }
            if !in_on {
                continue;
            }
            if line.starts_with("  ") && !line.starts_with("   ") {
                triggers.push(line.trim().trim_end_matches(':').to_string());
                section.clear();
                continue;
            }
            // push / pull_request may name only the staging branch, never tags.
            let current = triggers.last().map(String::as_str);
            if !matches!(current, Some("push") | Some("pull_request")) {
                continue;
            }
            let item = line.trim();
            if item.ends_with(':') {
                section = item.trim_end_matches(':').to_string();
                assert!(
                    section == "branches" || (section == "tags" && current == Some("push")),
                    "{rel} {current:?} may list only branches (and push tags)"
                );
                continue;
            }
            if let Some(value) = item.strip_prefix("- ") {
                let value = value.trim_matches('"');
                let ok = match section.as_str() {
                    "branches" => value == "staging",
                    "tags" => value == "v*",
                    _ => false,
                };
                assert!(
                    ok,
                    "{rel} may start on staging or v* stamp tags only, got {value}"
                );
            }
        }
        for t in &triggers {
            assert!(
                allowed.contains(&t.as_str()),
                "{rel} starts on {t}; allowed: {allowed:?}"
            );
        }
        assert!(
            triggers.iter().any(|t| t == "workflow_dispatch"),
            "{rel} must keep a manual Run workflow"
        );
        triggers_by_file.insert(name, triggers);
    }
    let get = |f: &str| {
        triggers_by_file
            .get(f)
            .unwrap_or_else(|| panic!("missing .github/workflows/{f}"))
            .clone()
    };
    assert_eq!(
        get("linux-release.yml"),
        vec!["workflow_dispatch".to_string()],
        "linux-release.yml must start only by hand"
    );
    // Windows and Arch builds also start on a pushed v* stamp tag, as before the
    // billing pause; their bodies are checked above to name no branch.
    for tagged in ["win11-shell.yml", "omarchy.yml"] {
        assert!(
            !get(tagged).iter().any(|t| t == "pull_request"),
            "{tagged} must not run on every pull request (pr-checks.yml does)"
        );
        let body = read(&root, &format!(".github/workflows/{tagged}"));
        assert!(
            !body.contains("branches:"),
            "{tagged} must not run on every push (cargo-test.yml does)"
        );
    }
    let full = get("cargo-test.yml");
    assert!(
        full.iter().any(|t| t == "push") && full.iter().any(|t| t == "schedule"),
        "cargo-test.yml must run the full suite on push to staging and nightly"
    );
    assert!(
        !full.iter().any(|t| t == "pull_request"),
        "pull requests run only their changed crates (pr-checks.yml) until 0.1.0"
    );
    assert!(
        get("pr-checks.yml").iter().any(|t| t == "pull_request"),
        "pr-checks.yml must run on pull requests into staging"
    );
    let pr = read(&root, ".github/workflows/pr-checks.yml");
    assert!(
        pr.contains("scripts/ci/changed-crates.sh") && pr.contains("cargo fmt --all --check"),
        "pr-checks.yml must test the changed crates and check formatting"
    );
    assert!(
        root.join("scripts/ci/changed-crates.sh").is_file(),
        "scripts/ci/changed-crates.sh must exist"
    );
    let local = read(&root, "docs/testing/local-checks.md");
    assert!(
        local.contains("cargo fmt --all --check") && local.contains("pr-checks.yml"),
        "docs/testing/local-checks.md must say how checks run locally and in CI"
    );
}

/// Dewey: `ENG.OPS.020.203.BLD`
#[test]
fn eng_ops_020_203_release_workflow_builds_and_checksums() {
    let root = workspace_root();
    let workflow = read(&root, ".github/workflows/linux-release.yml");
    for step in ["release.sh build", "release.sh package", "release.sh draft"] {
        assert!(
            workflow.contains(step),
            "linux-release.yml must run {step} (packaging lives in scripts/release.sh)"
        );
    }
    assert!(
        workflow.contains("actions/upload-artifact"),
        "release workflow must upload artifacts between jobs"
    );

    let script = read(&root, "scripts/release.sh");
    assert!(
        script.contains("cargo build --release --locked"),
        "release.sh must build central-shell with --release --locked"
    );
    assert!(
        script.contains("strip "),
        "release.sh must strip the linux binary before packing"
    );
    assert!(
        script.contains("SHA256SUMS"),
        "release.sh must write SHA256SUMS for release assets"
    );
    assert!(
        script.contains("PORTABLE-tarball"),
        "release.sh must stage the portable linux tarball"
    );
    assert!(
        script.contains("PACMAN_EPOCH") && script.contains("epoch="),
        "release.sh must apply pacman epoch when packaging"
    );
    assert!(
        script.contains("CENTRAL_RELEASE_STAMP"),
        "release.sh must embed the batch stamp into release binaries"
    );
    assert!(
        script.contains("RELEASE_CHANNEL") && script.contains("--channel"),
        "release.sh must support release channel (staging|dev|production)"
    );
    assert!(
        script.contains("RELEASE_BUILD_STAMP") && script.contains("--build-stamp"),
        "release.sh must support production build-stamp traceability"
    );
    assert!(
        script.contains("release-stamp"),
        "release.sh must validate stamps via the release-stamp binary"
    );

    // CNTRL-B-001 — release stamp validation policy (same Dewey as above).
    let err = validate_release_tag(ReleaseChannel::Staging, "v0.1.0", None).unwrap_err();
    assert!(
        err.contains("production releases only"),
        "staging must reject SemVer v0.1.0: {err}"
    );
    assert!(validate_release_tag(ReleaseChannel::Staging, "v26.12.08b2", None).is_ok());
    assert!(!is_build_number_stamp("v0.1.0"));
    assert!(is_semver_release_tag("v0.1.0"));

    let prod =
        validate_release_tag(ReleaseChannel::Production, "v1.0.0", Some("v26.12.08b2")).unwrap();
    assert_eq!(prod.gh_tag, "v1.0.0+build.v26.12.08b2");
    assert!(prod.gh_tag.contains("v26.12.08b2"));

    let note = production_traceability_note("v26.12.08b2");
    assert!(note.contains("v26.12.08b2"));

    let bin = root.join("target/debug/release-stamp");
    if !bin.is_file() {
        let status = Command::new("cargo")
            .args(["build", "-q", "-p", "db-core", "--bin", "release-stamp"])
            .current_dir(&root)
            .status()
            .expect("cargo build release-stamp");
        assert!(status.success());
    }
    let reproduce = Command::new(&bin)
        .args(["validate", "--channel", "staging", "--stamp", "v0.1.0"])
        .output()
        .expect("run release-stamp validate");
    assert!(!reproduce.status.success());
    let stderr = String::from_utf8_lossy(&reproduce.stderr);
    assert!(
        stderr.contains("v0.1.0"),
        "CLI should surface rejected stamp: {stderr}"
    );

    let gh = Command::new(&bin)
        .args([
            "gh-tag",
            "--channel",
            "production",
            "--stamp",
            "v1.0.0",
            "--build-stamp",
            "v26.12.08b2",
        ])
        .output()
        .expect("run release-stamp gh-tag");
    assert!(gh.status.success());
    let tag = String::from_utf8_lossy(&gh.stdout).trim().to_string();
    assert_eq!(tag, "v1.0.0+build.v26.12.08b2");

    assert!(
        script.contains("TRACE_NOTE") && script.contains("trace-note"),
        "release.sh must write production traceability into release notes"
    );
}

/// Dewey: `ENG.OPS.020.204.BLD`
#[test]
fn eng_ops_020_204_omarchy_workflow_runs_in_arch_container() {
    let root = workspace_root();
    let body = read(&root, ".github/workflows/omarchy.yml");
    assert!(
        body.contains("ENG.OPS.020.204.BLD"),
        "omarchy.yml must carry its Dewey code"
    );
    assert!(
        body.contains("container: archlinux"),
        "omarchy.yml must build inside an archlinux container"
    );
    assert!(
        body.contains("pacman -Syu"),
        "omarchy.yml must install its build deps with pacman"
    );
    assert!(
        !body.contains("windows-latest"),
        "omarchy.yml must not wait on a Windows job"
    );
    assert!(
        body.contains("rust-toolchain.toml"),
        "omarchy.yml must install the toolchain pinned in rust-toolchain.toml"
    );
    assert!(
        body.contains("cargo-test-known-failures.sh"),
        "omarchy.yml must run tests through the known-failures gate"
    );
    for step in ["release.sh build", "release.sh package", "release.sh draft"] {
        assert!(body.contains(step), "omarchy.yml must run {step}");
    }
    let known = read(&root, ".github/omarchy-known-failures.txt");
    assert!(
        !known
            .lines()
            .any(|l| l.trim() == "eng_ops_020_204_omarchy_workflow_runs_in_arch_container"),
        "this test must not be on the known-failures list"
    );
}

/// Dewey: `ENG.OPS.020.101.BLD`
#[test]
fn eng_ops_020_101_deny_config_lists_allowed_licences() {
    let root = workspace_root();
    let body = read(&root, "deny.toml");
    for lic in [
        "MIT",
        "Apache-2.0",
        "BSD-2-Clause",
        "BSD-3-Clause",
        "ISC",
        "Zlib",
        "Unicode-3.0",
        "MPL-2.0",
    ] {
        assert!(
            body.contains(&format!("\"{lic}\"")),
            "deny.toml allow list missing {lic}"
        );
    }
    for banned in ["GPL-2.0", "GPL-3.0", "AGPL-3.0", "LGPL-2.1", "LGPL-3.0"] {
        assert!(
            !body.contains(&format!("\"{banned}\"")),
            "deny.toml must not allow copyleft {banned}"
        );
    }
}

/// Dewey: `ENG.OPS.020.102.BLD`
#[test]
fn eng_ops_020_102_every_roadmap_id_has_one_test() {
    let root = workspace_root();
    let roadmap = read(&root, "docs/roadmap.md");
    let ids = extract_dewey_ids(&roadmap);
    assert!(!ids.is_empty(), "roadmap must list Dewey IDs");

    let exceptions_path = root.join("docs/testing/id-test-exceptions.txt");
    let exceptions: std::collections::BTreeSet<String> = fs::read_to_string(&exceptions_path)
        .unwrap_or_default()
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| l.split_whitespace().next().unwrap().to_string())
        .collect();

    let test_names = collect_test_fn_names(&root);
    let mut failures = Vec::new();

    for id in &ids {
        if exceptions.contains(id) {
            continue;
        }
        let snake_full = id_to_snake(id);
        let snake = id_to_snake_no_platform(id);
        let matches: Vec<_> = test_names
            .iter()
            .filter(|name| name.contains(&snake_full) || name.contains(&snake))
            .cloned()
            .collect();
        if matches.len() != 1 {
            failures.push(format!(
                "{id} snake={snake} matches={} {:?}",
                matches.len(),
                matches
            ));
        }
    }

    assert!(
        failures.is_empty(),
        "roadmap IDs must have exactly one matching test (or an exception):\n{}",
        failures.join("\n")
    );
}
