//! Dewey: `SHL.HST.030.001.WIN` — Windows 11 native shell packaging, no WebView2.

use std::fs;
use std::path::PathBuf;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("workspace root")
}

/// Dewey: `SHL.HST.030.001.WIN`
pub fn shl_hst_030_001_win11_native_exe_without_webview2() {
    let root = workspace_root();
    let release_sh =
        fs::read_to_string(root.join("scripts/release.sh")).expect("scripts/release.sh");
    let shell_manifest = fs::read_to_string(root.join("apps/central-shell/Cargo.toml"))
        .expect("central-shell manifest");
    let main_rs = fs::read_to_string(root.join("apps/central-shell/src/main.rs")).expect("main.rs");
    let build_rs = fs::read_to_string(root.join("apps/central-shell/build.rs")).expect("build.rs");
    let cargo_cfg =
        fs::read_to_string(root.join(".cargo/config.toml")).expect(".cargo/config.toml");

    assert!(
        release_sh.contains("x86_64-pc-windows-msvc") && release_sh.contains("central-shell.exe"),
        "scripts/release.sh must build the native Windows central-shell.exe"
    );

    let banned = ["webview2", "wry", "tauri"];
    for needle in banned {
        assert!(
            !shell_manifest.to_lowercase().contains(needle),
            "central-shell manifest references {needle}"
        );
    }

    assert!(
        cargo_cfg.contains("[target.x86_64-pc-windows-msvc]") && cargo_cfg.contains("+crt-static"),
        ".cargo/config.toml must link the C runtime statically for x86_64-pc-windows-msvc"
    );
    assert!(
        build_rs.contains("embed_resource"),
        "apps/central-shell/build.rs must embed Windows icon and VERSIONINFO via embed_resource"
    );
    assert!(
        root.join("packaging/windows/central.ico").is_file(),
        "packaging/windows/central.ico must exist"
    );
    assert!(
        main_rs.contains("windows_subsystem = \"windows\""),
        "release Windows build hides the console subsystem"
    );
    assert!(
        main_rs.contains("AttachConsole") && main_rs.contains("ATTACH_PARENT_PROCESS"),
        "main.rs must attach the parent console when CLI flags are passed on Windows"
    );
    assert!(
        shell_manifest.contains("slint"),
        "shell renders with Slint, not a web view"
    );
}
