//! Dewey: `ENG.QAH.050.101.BLD` — Release smoke test checklist per OS plus automated verify step.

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

/// Dewey: `ENG.QAH.050.101.BLD`
#[test]
fn eng_qah_050_101_release_smoke_checklist() {
    let root = repo_root();
    let smoke = read(&root, "docs/testing/release-smoke.md");
    let releases = read(&root, "docs/releases.md");
    let script = read(&root, "scripts/release.sh");

    let win_idx = smoke
        .find("## Windows 11")
        .expect("release-smoke.md must have a Windows 11 section");
    let lnx_idx = smoke
        .find("## Linux")
        .expect("release-smoke.md must have a Linux section");
    assert!(
        win_idx < lnx_idx,
        "Windows 11 section precedes Linux section"
    );

    let win_section = &smoke[win_idx..lnx_idx];
    let lnx_section = &smoke[lnx_idx..];

    for (label, section) in [("Windows 11", win_section), ("Linux", lnx_section)] {
        for needle in ["Note", "Task", "property", "Query", "restart", "kill"] {
            assert!(
                section.to_lowercase().contains(&needle.to_lowercase()),
                "{label} smoke checklist must cover {needle}"
            );
        }
    }

    for needle in ["SmartScreen", "--version", "Start menu", "Apps & features"] {
        assert!(
            win_section.contains(needle),
            "Windows 11 smoke checklist must mention {needle}"
        );
    }

    assert!(
        releases.contains("release-smoke.md"),
        "docs/releases.md must link to docs/testing/release-smoke.md"
    );

    let all_idx = script
        .find("  all)")
        .expect("scripts/release.sh must have an `all)` branch");
    let all_branch = &script[all_idx..];
    let verify_pos = all_branch
        .find("step_verify")
        .expect("scripts/release.sh `all` must run step_verify");
    let draft_pos = all_branch
        .find("step_draft")
        .expect("scripts/release.sh `all` must run step_draft");
    assert!(
        verify_pos < draft_pos,
        "scripts/release.sh `all` must run step_verify before step_draft"
    );
}
