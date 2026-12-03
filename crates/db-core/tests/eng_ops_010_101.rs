//! Dewey: `ENG.OPS.010.101.BLD` — Dewey YAML validator & features↔roadmap sync gate.

use std::fs;
use std::path::{Path, PathBuf};

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("workspace root")
}

fn read_doc(root: &Path, relative: &str) -> String {
    let path = root.join(relative);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

fn assert_contains(haystack: &str, needle: &str, file: &str) {
    assert!(
        haystack.contains(needle),
        "{file} missing expected marker: {needle}"
    );
}

/// Extract Dewey v4 IDs like `ENG.VLT.220.101.COR` from markdown.
fn extract_dewey_ids(text: &str) -> Vec<String> {
    let mut ids = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while i + 14 < bytes.len() {
        // Look for backtick-wrapped IDs: `LLL.MMM.SSS.FFF.PPP`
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

/// Dewey: `ENG.OPS.010.101.BLD`
#[test]
fn eng_ops_010_101_dewey_yaml_validator_and_features_roadmap_sync_gate() {
    let root = workspace_root();

    let yaml_files = [
        "docs/taxonomy/v4-layers.yaml",
        "docs/taxonomy/v4-modules.yaml",
        "docs/taxonomy/v4-platforms.yaml",
        "docs/taxonomy/v4-sss-core.yaml",
        "docs/taxonomy/v4-sss-mount.yaml",
        "docs/taxonomy/v4-fff.yaml",
    ];

    for rel in yaml_files {
        let body = read_doc(&root, rel);
        assert_contains(&body, "schemaVersion: 4", rel);
        assert_contains(&body, "segment:", rel);
    }

    let platforms = read_doc(&root, "docs/taxonomy/v4-platforms.yaml");
    for code in ["COR", "DSK", "SVR", "BLD", "WEB", "MOB"] {
        assert_contains(
            &platforms,
            &format!("code: {code}"),
            "docs/taxonomy/v4-platforms.yaml",
        );
    }
    assert_contains(
        &platforms,
        "modules: [VLT, SYN, CAS, VEC, XRT]",
        "docs/taxonomy/v4-platforms.yaml",
    );
    assert_contains(
        &platforms,
        "modules: [QAH, OPS]",
        "docs/taxonomy/v4-platforms.yaml",
    );

    let layers = read_doc(&root, "docs/taxonomy/v4-layers.yaml");
    for code in [
        "SHL", "CVS", "AGT", "MKT", "TOL", "PCK", "PLG", "HUB", "ENG",
    ] {
        assert_contains(
            &layers,
            &format!("code: {code}"),
            "docs/taxonomy/v4-layers.yaml",
        );
    }

    let modules = read_doc(&root, "docs/taxonomy/v4-modules.yaml");
    for code in ["VLT", "SYN", "CAS", "VEC", "XRT", "SRV", "QAH", "OPS"] {
        assert_contains(
            &modules,
            &format!("code: {code}"),
            "docs/taxonomy/v4-modules.yaml",
        );
    }

    // features↔roadmap sync: promoted (✅) IDs must not remain unchecked on the roadmap.
    let features = read_doc(&root, "docs/features.md");
    let roadmap = read_doc(&root, "docs/roadmap.md");
    let feature_ids = extract_dewey_ids(&features);
    let mut collisions = Vec::new();
    for id in &feature_ids {
        // Only treat Features rows that look promoted (contain the ID near ✅).
        let promoted = features.lines().any(|line| {
            line.contains(id.as_str())
                && (line.contains("✅") || line.contains("[x]") || line.contains("[X]"))
        });
        if !promoted {
            continue;
        }
        let still_open = roadmap.lines().any(|line| {
            line.contains(id.as_str()) && (line.contains("- [ ]") || line.contains("* [ ]"))
        });
        if still_open {
            collisions.push(id.clone());
        }
    }
    assert!(
        collisions.is_empty(),
        "features↔roadmap sync gate failed; still open on roadmap: {collisions:?}"
    );

    // Sanity: Sprint 1 engine IDs remain listed on the roadmap (not silently dropped).
    for id in [
        "ENG.VLT.210.201.COR",
        "ENG.SYN.210.401.COR",
        "ENG.CAS.210.201.COR",
        "ENG.VEC.210.101.COR",
        "ENG.XRT.210.201.COR",
        "ENG.SRV.010.201.SVR",
        "ENG.QAH.010.101.BLD",
        "ENG.OPS.010.101.BLD",
    ] {
        assert_contains(&roadmap, id, "docs/roadmap.md");
    }
}
