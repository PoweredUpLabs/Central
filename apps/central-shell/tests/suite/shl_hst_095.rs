//! Sprint 41 — Omarchy package desktop entry, icons, and host CLI (`SHL.HST.095.*.LNX`).

use central_shell::host_cli::HostCli;
use central_shell::host_linux::APP_ID;
use std::fs;
use std::path::Path;

fn workspace_root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("workspace root")
}

fn desktop_entry() -> String {
    fs::read_to_string(workspace_root().join("packaging/linux/central.desktop"))
        .expect("central.desktop")
}

fn desktop_field<'a>(body: &'a str, key: &str) -> Option<&'a str> {
    body.lines().find_map(|line| {
        line.strip_prefix(key)
            .and_then(|rest| rest.strip_prefix('='))
            .map(str::trim)
    })
}

/// Dewey: `SHL.HST.095.001.LNX`
pub fn shl_hst_095_001_desktop_entry_matches_app_id() {
    let body = desktop_entry();
    assert_eq!(desktop_field(&body, "Name"), Some("Central"));
    assert_eq!(desktop_field(&body, "StartupWMClass"), Some(APP_ID));
    let exec = desktop_field(&body, "Exec").expect("Exec");
    assert!(
        exec.starts_with("central"),
        "Exec must start with central, got {exec}"
    );
}

/// Dewey: `SHL.HST.095.002.LNX`
pub fn shl_hst_095_002_icons_exist_and_are_valid() {
    let root = workspace_root();
    let svg = fs::read_to_string(root.join("packaging/linux/icons/central.svg")).expect("svg");
    assert!(
        svg.contains("<svg") && (svg.contains("</svg>") || svg.trim_end().ends_with("/>")),
        "central.svg must parse as SVG XML"
    );

    let png = fs::read(root.join("packaging/linux/icons/central-256.png")).expect("png");
    assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"), "PNG signature");
    assert!(png.len() > 24, "PNG too short for IHDR");
    let width = u32::from_be_bytes(png[16..20].try_into().unwrap());
    let height = u32::from_be_bytes(png[20..24].try_into().unwrap());
    assert_eq!((width, height), (256, 256), "PNG must be 256x256");
}

/// Dewey: `SHL.HST.095.201.LNX`
pub fn shl_hst_095_201_scheme_handler_declared() {
    let body = desktop_entry();
    let mime = desktop_field(&body, "MimeType").unwrap_or("");
    assert!(
        mime.contains("x-scheme-handler/central"),
        "MimeType must register central://, got {mime}"
    );
}

/// Dewey: `SHL.HST.095.202.LNX`
pub fn shl_hst_095_202_cli_flags() {
    let version = HostCli::parse(["--version"]);
    assert!(version.print_version);
    assert!(!version.print_paths);
    assert!(version.data_dir.is_none());

    let paths = HostCli::parse(["--print-paths"]);
    assert!(paths.print_paths);
    assert!(!paths.print_version);

    let data = HostCli::parse(["--data-dir", "/tmp/central-data"]);
    assert_eq!(
        data.data_dir.as_deref(),
        Some(Path::new("/tmp/central-data"))
    );
    assert!(!data.print_version);
    assert!(!data.print_paths);

    let combined = HostCli::parse([
        "--version",
        "--print-paths",
        "--data-dir=/srv/vault",
        "central://object/x",
    ]);
    assert!(combined.print_version);
    assert!(combined.print_paths);
    assert_eq!(combined.data_dir.as_deref(), Some(Path::new("/srv/vault")));
    assert_eq!(combined.forward_link.as_deref(), Some("central://object/x"));
}
