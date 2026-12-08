//! Dewey: `SHL.HST.030.001.WIN` — Windows 11 native shell packaging, no WebView2.

use std::fs;
use std::path::PathBuf;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("workspace root")
}

#[test]
fn shl_hst_030_001_win11_native_exe_without_webview2() {
    let root = workspace_root();
    let workflow =
        fs::read_to_string(root.join(".github/workflows/win11-shell.yml")).expect("win11 workflow");
    let shell_manifest = fs::read_to_string(root.join("apps/central-shell/Cargo.toml"))
        .expect("central-shell manifest");
    let main_rs = fs::read_to_string(root.join("apps/central-shell/src/main.rs")).expect("main.rs");

    assert!(
        workflow.contains("cargo build --release -p central-shell"),
        "workflow must produce the native central-shell binary"
    );
    assert!(
        workflow.contains("central-shell.exe"),
        "workflow must upload the Windows exe"
    );

    let banned = ["webview2", "WebView2", "wry", "tauri", "wry"];
    for needle in banned {
        assert!(
            !workflow.to_lowercase().contains(&needle.to_lowercase()),
            "win11 workflow references {needle}"
        );
        assert!(
            !shell_manifest
                .to_lowercase()
                .contains(&needle.to_lowercase()),
            "central-shell manifest references {needle}"
        );
    }

    assert!(
        main_rs.contains("windows_subsystem = \"windows\""),
        "release Windows build hides the console subsystem"
    );
    assert!(
        shell_manifest.contains("slint"),
        "shell renders with Slint, not a web view"
    );
}
