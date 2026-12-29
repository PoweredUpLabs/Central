//! Access gate (#218). Dewey: `DEV.OPS.090.101.BLD`.
//!
//! Non-owner surfaces (the local API and the AI plugin's MCP tools) read objects
//! only through the access check, and nothing edits or removes the audit trail.

use std::fs;
use std::path::{Path, PathBuf};

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if path.file_name().is_some_and(|n| n == "target") {
                continue;
            }
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

#[test]
#[ignore = "Dewey 2.0.0: rewrite later"]
fn dev_ops_090_101_non_owner_reads_go_through_access_check() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut gated = Vec::new();
    for entry in ["crates/local-api/src", "plugins/ai/src"] {
        rust_files(&root.join(entry), &mut gated);
    }
    gated.push(root.join("apps/central-shell/src/plugin_host.rs"));
    assert!(!gated.is_empty(), "no non-owner sources found");
    let mut bad = Vec::new();
    for file in &gated {
        let text = fs::read_to_string(file).unwrap();
        for (n, line) in text.lines().enumerate() {
            let code = line.split("//").next().unwrap_or("");
            for banned in [
                ".get_object(",
                "QueryCapability::Owner",
                ".query_capability()",
            ] {
                if code.contains(banned) {
                    bad.push(format!("{}:{}: {banned}", file.display(), n + 1));
                }
            }
        }
    }
    assert!(
        bad.is_empty(),
        "non-owner code must read through get_object_with_capability and the ledger: {bad:#?}"
    );

    let mut all = Vec::new();
    for dir in ["crates", "apps", "extensions"] {
        rust_files(&root.join(dir), &mut all);
    }
    for file in all {
        // Tests try these statements to prove the triggers refuse them.
        if file.components().any(|c| c.as_os_str() == "tests") {
            continue;
        }
        let text = fs::read_to_string(&file).unwrap().to_uppercase();
        for banned in ["UPDATE ACCESS_LOG", "DELETE FROM ACCESS_LOG"] {
            assert!(
                !text.contains(banned),
                "{} edits the append-only access_log",
                file.display()
            );
        }
    }
}
