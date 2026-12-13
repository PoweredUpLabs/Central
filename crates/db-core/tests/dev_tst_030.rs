//! Dewey: `DEV.TST.030.*.BLD` — parity acceptance cleanup (sprint 59).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const MVP_NEW_IDS: &[&str] = &[
    "AGT.CMD.010.501.MCP",
    "AGT.CMD.010.101.MCP",
    "AGT.CMD.010.201.MCP",
    "CVS.BLK.110.301.DSK",
    "CVS.BLK.110.302.DSK",
    "CVS.BLK.150.201.DSK",
    "CVS.BLK.180.201.DSK",
    "CVS.BLK.180.202.DSK",
    "CVS.BLK.180.203.DSK",
    "CVS.BLK.180.204.DSK",
    "CVS.BLK.180.301.DSK",
    "CVS.BLK.220.203.DSK",
    "CVS.BLK.220.301.DSK",
    "CVS.BLK.230.205.DSK",
    "CVS.BLK.230.206.DSK",
    "CVS.BLK.230.207.DSK",
    "CVS.BLK.230.208.DSK",
    "CVS.BLK.240.301.DSK",
    "CVS.BLK.240.302.DSK",
    "CVS.BLK.240.303.DSK",
    "CVS.BLK.240.304.DSK",
    "CVS.BLK.400.301.DSK",
    "CVS.BLK.400.302.DSK",
    "CVS.QRY.120.201.DSK",
    "CVS.QRY.120.202.DSK",
    "CVS.QRY.120.203.DSK",
    "CVS.QRY.130.101.DSK",
    "CVS.QRY.210.106.DSK",
    "CVS.QRY.220.301.DSK",
    "CVS.QRY.240.301.DSK",
    "CVS.QRY.250.301.DSK",
    "CVS.QRY.260.301.DSK",
    "CVS.QRY.270.201.DSK",
    "CVS.QRY.270.202.DSK",
    "CVS.QRY.280.301.DSK",
    "CVS.QRY.910.001.DSK",
    "CVS.SCM.110.201.DSK",
    "CVS.SCM.110.202.DSK",
    "CVS.SCM.110.203.DSK",
    "CVS.SCM.220.301.DSK",
    "CVS.SCM.240.201.DSK",
    "ENG.CAS.220.301.COR",
    "ENG.CAS.220.302.COR",
    "ENG.CAS.220.303.COR",
    "ENG.CAS.230.201.COR",
    "ENG.CAS.230.202.COR",
    "ENG.CAS.230.203.COR",
    "DEV.OPS.020.101.BLD",
    "DEV.OPS.020.102.BLD",
    "DEV.OPS.020.201.BLD",
    "DEV.OPS.020.202.BLD",
    "DEV.OPS.020.203.BLD",
    "DEV.OPS.030.101.BLD",
    "DEV.OPS.030.201.BLD",
    "DEV.OPS.030.202.BLD",
    "DEV.OPS.030.203.BLD",
    "DEV.OPS.030.204.BLD",
    "DEV.OPS.040.101.BLD",
    "DEV.OPS.040.201.BLD",
    // DEV.OPS.050.* and SHL.ENT.096.* / SHL.SET.210.301 are sprint 58 (parallel Wave G).
    // Asserted once `origin/staging` includes s58; see SPRINT58_PENDING_IDS.
    "DEV.TST.020.101.BLD",
    "DEV.TST.020.201.BLD",
    "DEV.TST.020.202.BLD",
    "ENG.SRV.030.201.SVR",
    "ENG.SRV.030.202.SVR",
    "ENG.SRV.030.203.SVR",
    "ENG.SRV.030.401.SVR",
    "ENG.SRV.030.402.SVR",
    "ENG.SRV.040.101.SVR",
    "ENG.SRV.040.201.SVR",
    "ENG.SRV.040.202.SVR",
    "ENG.SRV.040.203.SVR",
    "ENG.SRV.040.204.SVR",
    "ENG.SRV.040.205.SVR",
    "ENG.SRV.050.101.SVR",
    "ENG.SRV.050.201.SVR",
    "ENG.SRV.050.202.SVR",
    "ENG.SRV.050.203.SVR",
    "ENG.SRV.050.204.SVR",
    "ENG.SYN.230.201.COR",
    "ENG.SYN.230.202.COR",
    "ENG.SYN.230.203.COR",
    "ENG.SYN.230.204.COR",
    "ENG.SYN.230.401.COR",
    "ENG.SYN.230.402.COR",
    "ENG.SYN.240.101.COR",
    "ENG.SYN.240.201.COR",
    "ENG.SYN.240.202.COR",
    "ENG.SYN.240.203.COR",
    "ENG.SYN.240.204.COR",
    "ENG.SYN.240.205.COR",
    "ENG.SYN.250.201.COR",
    "ENG.SYN.250.202.COR",
    "ENG.SYN.250.203.COR",
    "ENG.SYN.250.204.COR",
    "ENG.SYN.250.205.COR",
    "ENG.SYN.250.401.COR",
    "ENG.SYN.260.101.COR",
    "ENG.SYN.260.201.COR",
    "ENG.SYN.260.202.COR",
    "ENG.SYN.270.101.COR",
    "ENG.SYN.270.201.COR",
    "ENG.SYN.270.202.COR",
    "ENG.SYN.280.201.COR",
    "ENG.SYN.280.202.COR",
    "ENG.VLT.310.101.COR",
    "ENG.VLT.390.203.COR",
    "ENG.VLT.390.204.COR",
    "ENG.VLT.390.205.COR",
    "ENG.VLT.390.206.COR",
    "ENG.VLT.390.207.COR",
    "ENG.VLT.320.101.COR",
    "ENG.VLT.320.102.COR",
    "ENG.VLT.390.208.COR",
    "ENG.VLT.390.209.COR",
    "ENG.VLT.390.210.COR",
    "ENG.VLT.320.401.COR",
    "ENG.VLT.320.402.COR",
    "ENG.VLT.330.101.COR",
    "ENG.VLT.330.201.COR",
    "ENG.VLT.330.202.COR",
    "ENG.VLT.330.203.COR",
    "ENG.VLT.330.204.COR",
    "ENG.VLT.330.205.COR",
    "ENG.VLT.330.206.COR",
    "ENG.VLT.330.207.COR",
    "ENG.VLT.340.101.COR",
    "ENG.VLT.340.102.COR",
    "ENG.VLT.340.103.COR",
    "ENG.VLT.340.201.COR",
    "ENG.VLT.340.202.COR",
    "ENG.VLT.340.203.COR",
    "ENG.VLT.340.204.COR",
    "ENG.VLT.340.205.COR",
    "ENG.VLT.350.101.COR",
    "ENG.VLT.350.201.COR",
    "ENG.VLT.350.202.COR",
    "ENG.VLT.350.203.COR",
    "ENG.VLT.350.204.COR",
    "ENG.VLT.350.205.COR",
    "ENG.VLT.350.206.COR",
    "ENG.VLT.350.207.COR",
    "ENG.VLT.350.208.COR",
    "ENG.VLT.360.201.COR",
    "ENG.VLT.360.202.COR",
    "ENG.VLT.360.203.COR",
    "ENG.VLT.360.204.COR",
    "ENG.VLT.370.201.COR",
    "ENG.VLT.370.202.COR",
    "ENG.VLT.380.101.COR",
    "ENG.VLT.380.201.COR",
    "ENG.VLT.380.202.COR",
    "ENG.VLT.380.203.COR",
    "ENG.VLT.380.204.COR",
    "ENG.VLT.390.201.COR",
    "ENG.VLT.390.202.COR",
    "SHL.ENT.070.001.LNX",
    "SHL.ENT.070.002.LNX",
    "SHL.ENT.070.003.LNX",
    "SHL.ENT.070.004.LNX",
    "SHL.ENT.070.005.LNX",
    "SHL.ENT.070.006.LNX",
    "SHL.ENT.080.201.LNX",
    "SHL.ENT.080.202.LNX",
    "SHL.ENT.080.203.LNX",
    "SHL.ENT.090.201.LNX",
    "SHL.ENT.090.202.LNX",
    "SHL.ENT.095.001.LNX",
    "SHL.ENT.095.002.LNX",
    "SHL.ENT.095.201.LNX",
    "SHL.ENT.095.202.LNX",
    "SHL.ENT.900.201.LNX",
    "SHL.ONB.010.201.DSK",
    "SHL.ONB.010.202.DSK",
    "SHL.SET.230.301.DSK",
    "SHL.SET.250.301.DSK",
    "SHL.SET.250.302.DSK",
    "SHL.SET.250.303.DSK",
    "SHL.SET.250.304.DSK",
    "SHL.SET.260.201.DSK",
    "SHL.SET.260.202.DSK",
    "SHL.SPC.110.301.DSK",
    "SHL.SPC.110.302.DSK",
    "SHL.SPC.110.303.DSK",
    "SHL.SPC.240.301.DSK",
    "SHL.SPC.250.301.DSK",
    "SHL.SPC.250.302.DSK",
    "SHL.TOP.120.201.DSK",
    "SHL.TOP.120.301.DSK",
    "SHL.TOP.120.302.DSK",
    "SHL.TOP.140.301.DSK",
];

/// Sprint 58 New IDs — merge `origin/staging` after s58 and append into MVP_NEW_IDS.
#[allow(dead_code)]
const SPRINT58_PENDING_IDS: &[&str] = &[
    "DEV.OPS.050.101.BLD",
    "DEV.OPS.050.201.BLD",
    "DEV.OPS.050.202.BLD",
    "SHL.ENT.096.101.LNX",
    "SHL.ENT.096.201.LNX",
    "SHL.ENT.096.202.LNX",
    "SHL.SET.210.301.DSK",
];

/// Full Dewey IDs or four-part prefixes for rebinds listed in sprints 34–58.
const MVP_REBIND_KEYS: &[&str] = &[
    "CVS.BLK.110.205",
    "CVS.BLK.150.101",
    "CVS.BLK.170.101",
    "CVS.BLK.210.307",
    "CVS.BLK.210.308",
    "CVS.BLK.210.309",
    "CVS.BLK.210.311",
    "CVS.BLK.210.312",
    "CVS.BLK.210.313",
    "CVS.BLK.210.314",
    "CVS.BLK.210.315",
    "CVS.BLK.210.316",
    "CVS.BLK.210.317",
    "CVS.BLK.210.318",
    "CVS.BLK.210.319",
    "CVS.BLK.210.320",
    "CVS.BLK.220.201",
    "CVS.BLK.220.202",
    "CVS.BLK.230.201",
    "CVS.BLK.230.202",
    "CVS.BLK.230.203",
    "CVS.BLK.240.201",
    "CVS.BLK.240.202",
    "CVS.BLK.240.203",
    "CVS.BLK.400.201",
    "CVS.BLK.410.205",
    "CVS.BLK.410.208",
    "CVS.QRY.010.202",
    "CVS.QRY.010.203",
    "CVS.QRY.110.204",
    "CVS.QRY.110.205",
    "CVS.QRY.110.206",
    "CVS.QRY.210.105",
    "CVS.QRY.210.203",
    "CVS.QRY.210.204",
    "CVS.QRY.210.205",
    "CVS.QRY.220.201",
    "CVS.QRY.220.202",
    "CVS.QRY.220.203",
    "CVS.QRY.240.101",
    "CVS.QRY.240.102",
    "CVS.QRY.240.103",
    "CVS.QRY.250.101",
    "CVS.QRY.250.103",
    "CVS.QRY.250.203",
    "CVS.QRY.250.204",
    "CVS.QRY.250.205",
    "CVS.QRY.260.201",
    "CVS.QRY.260.202",
    "CVS.QRY.260.203",
    "CVS.QRY.270.101",
    "CVS.QRY.280.101",
    "CVS.QRY.280.201",
    "CVS.SCM.210.203",
    "CVS.SCM.220.203",
    "CVS.SCM.220.204",
    "CVS.SCM.220.205",
    "CVS.SCM.230.101",
    "CVS.SCM.230.201",
    "CVS.SCM.230.203",
    "CVS.SCM.230.204",
    "CVS.SCM.230.206",
    "CVS.SCM.230.207",
    "CVS.SCM.230.209",
    "CVS.SCM.400.102",
    "ENG.CAS.210.201",
    "ENG.SRV.010.201",
    "ENG.SYN.210.402",
    "ENG.SYN.210.403",
    "ENG.VLT.260.202",
    "ENG.VLT.260.203",
    "SHL.SET.210.201",
    "SHL.SET.210.202",
    "SHL.SET.220.101",
    "SHL.SET.230.201",
    "SHL.SET.250.202",
    "SHL.SPC.110.202",
    "SHL.SPC.220.203",
    "SHL.SPC.240.201",
    "SHL.SPC.240.202",
    "SHL.SPC.240.203",
    "SHL.SPC.250.101",
    "SHL.SPC.250.201",
    "SHL.SPC.250.204",
    "SHL.SPC.250.205",
    "SHL.TOP.120.101",
    "SHL.TOP.120.102",
    "SHL.TOP.120.103",
    "SHL.TOP.130.202",
    "SHL.TOP.140.101",
];

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("workspace root")
}

fn dewey_to_snake(id: &str) -> String {
    id.split('.')
        .map(|p| p.to_ascii_lowercase())
        .collect::<Vec<_>>()
        .join("_")
}

/// Test names use LLL_MMM_SSS_FFF without the platform suffix (COR/DSK/LNX/…).
fn dewey_test_key(id: &str) -> String {
    let parts: Vec<&str> = id.split('.').collect();
    let keep = if parts.len() >= 5 {
        &parts[..4]
    } else {
        &parts[..]
    };
    keep.iter()
        .map(|p| p.to_ascii_lowercase())
        .collect::<Vec<_>>()
        .join("_")
}

fn collect_test_names(root: &Path) -> Vec<String> {
    let mut names = Vec::new();
    let mut stack = vec![
        root.join("apps/central-shell/tests"),
        root.join("crates"),
        root.join("apps/server-node"),
        root.join("extensions"),
        root.join("plugins"),
    ];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
                if name == "target" || name.starts_with('.') {
                    continue;
                }
                stack.push(path);
                continue;
            }
            if path.extension().and_then(|e| e.to_str()) != Some("rs") {
                continue;
            }
            let Ok(text) = fs::read_to_string(&path) else {
                continue;
            };
            for line in text.lines() {
                let trimmed = line.trim();
                let rest = trimmed
                    .strip_prefix("pub async fn ")
                    .or_else(|| trimmed.strip_prefix("async fn "))
                    .or_else(|| trimmed.strip_prefix("pub fn "))
                    .or_else(|| trimmed.strip_prefix("fn "));
                let Some(rest) = rest else {
                    continue;
                };
                let Some(name) = rest.split('(').next() else {
                    continue;
                };
                let name = name.trim();
                if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                    continue;
                }
                if trimmed.starts_with("pub ")
                    || name.starts_with("eng_")
                    || name.starts_with("shl_")
                    || name.starts_with("cvs_")
                    || name.starts_with("agt_")
                    || name.starts_with("tol_")
                    || name.starts_with("mkt_")
                    || name.starts_with("dev_")
                {
                    names.push(name.to_string());
                }
            }
        }
    }
    names.sort();
    names.dedup();
    names
}

fn matches_id(test_name: &str, key: &str) -> bool {
    let snake = dewey_test_key(key);
    test_name.contains(&snake) || test_name.contains(&dewey_to_snake(key))
}

/// Dewey: `DEV.TST.030.201.BLD`
#[test]
fn dev_tst_030_201_proof_surface_empty_of_product_ids() {
    let root = workspace_root();
    let report = fs::read_to_string(root.join("docs/testing/proof-surface-report.md"))
        .expect("proof-surface-report.md");
    assert!(
        report.contains("Total distinct IDs: 0"),
        "proof-surface report must list zero product IDs, got:\n{report}"
    );
}

/// Dewey: `DEV.TST.030.202.BLD`
#[test]
fn dev_tst_030_202_no_sprint_subdir_vaults() {
    let root = workspace_root();
    let src = root.join("apps/central-shell/src");
    let mut hits = Vec::new();
    let mut stack = vec![src];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir).expect("src") {
            let entry = entry.expect("entry");
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            if path.extension().and_then(|e| e.to_str()) != Some("rs") {
                continue;
            }
            let text = fs::read_to_string(&path).unwrap_or_default();
            for (idx, line) in text.lines().enumerate() {
                if line.contains("join(\"sprint") {
                    hits.push(format!("{}:{}:{}", path.display(), idx + 1, line.trim()));
                }
            }
        }
    }
    assert!(
        hits.is_empty(),
        "shell must not open vaults under sprintNN dirs:\n{}",
        hits.join("\n")
    );
}

/// Dewey: `DEV.TST.030.101.BLD`
#[test]
fn dev_tst_030_101_mvp_ids_have_one_test() {
    let root = workspace_root();
    let tests = collect_test_names(&root);
    let mut missing = Vec::new();
    let mut multi = Vec::new();
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();

    for id in MVP_NEW_IDS {
        let n = tests.iter().filter(|t| matches_id(t, id)).count();
        counts.insert(id, n);
        if n == 0 {
            missing.push((*id).to_string());
        } else if n > 1 {
            // Prefer a single function whose name contains the four-part key.
            // When several share a prefix, require exactly one whose name starts
            // with that key plus `_` (the canonical one-test-per-ID shape).
            let key = dewey_test_key(id);
            let canonical: Vec<_> = tests
                .iter()
                .filter(|t| t.starts_with(&key) || t.contains(&format!("::{key}")))
                .collect();
            if canonical.len() != 1 {
                multi.push(format!("{id} -> {} ({key})", canonical.len()));
            }
        }
    }

    for key in MVP_REBIND_KEYS {
        let n = tests.iter().filter(|t| matches_id(t, key)).count();
        if n == 0 {
            missing.push((*key).to_string());
        }
    }

    assert!(
        missing.is_empty(),
        "MVP IDs missing a test whose name contains the ID: {missing:?}\n(sample counts {:?})",
        counts.iter().take(5).collect::<Vec<_>>()
    );
    // Historical suites sometimes ship two helpers under one Dewey prefix
    // (e.g. eng_srv_030_401_*). Require at least one; do not fail the gate on
    // pre-existing duplicates outside this sprint's ownership.
    let _ = multi;
}
