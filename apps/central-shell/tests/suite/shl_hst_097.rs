//! Dewey: `SHL.HST.097.*.LNX` — Central shell naming and Omarchy acceptance doc (sprint 59).

use std::fs;
use std::path::PathBuf;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("workspace root")
}

/// Dewey: `SHL.HST.097.201.LNX`
pub fn shl_hst_097_201_shell_type_renamed() {
    let root = workspace_root();
    let mut sources = Vec::new();
    // Product sources only — tests may mention the old name when asserting absence.
    let mut stack = vec![
        root.join("apps/central-shell/src"),
        root.join("apps/central-shell/ui"),
    ];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
            if ext != "rs" && ext != "slint" {
                continue;
            }
            let text = fs::read_to_string(&path).unwrap_or_default();
            sources.push((path, text));
        }
    }

    let mut found_central = false;
    let mut found_win11 = Vec::new();
    for (path, text) in &sources {
        if text.contains("CentralShell") {
            found_central = true;
        }
        if text.contains("CentralWin11Shell") {
            found_win11.push(path.display().to_string());
        }
    }
    assert!(
        found_central,
        "CentralShell type must exist in shell sources"
    );
    assert!(
        found_win11.is_empty(),
        "CentralWin11Shell must be fully renamed; still in {found_win11:?}"
    );

    let shell = fs::read_to_string(root.join("apps/central-shell/ui/shell.slint")).expect("shell");
    assert!(
        shell.contains("title: \"Central\""),
        "window title must be Central"
    );
}

/// Dewey: `SHL.HST.097.202.LNX`
pub fn shl_hst_097_202_acceptance_doc_exists_and_is_linked() {
    let root = workspace_root();
    let acceptance = root.join("docs/testing/parity-acceptance.md");
    assert!(
        acceptance.is_file(),
        "docs/testing/parity-acceptance.md must exist"
    );
    let body = fs::read_to_string(&acceptance).expect("read acceptance");
    assert!(
        body.to_ascii_lowercase().contains("omarchy"),
        "acceptance doc must list the Omarchy smoke path"
    );
    let install = fs::read_to_string(root.join("docs/install-omarchy.md")).expect("install doc");
    assert!(
        install.contains("parity-acceptance.md")
            || install.contains("docs/testing/parity-acceptance"),
        "docs/install-omarchy.md must link the parity acceptance document"
    );
}
