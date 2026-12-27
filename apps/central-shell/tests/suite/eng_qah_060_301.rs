// Dewey: `ENG.QAH.060.301.BLD` — Figma export script & fixture manifest (CNTRL-T-030).

use std::fs;
use std::path::PathBuf;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("workspace root")
}

/// Dewey: `ENG.QAH.060.301.BLD`
pub fn eng_qah_060_301_export_script_and_manifest_present() {
    let root = workspace_root();
    let script = root.join("scripts/export-figma-visual-fixtures.sh");
    assert!(
        script.is_file(),
        "missing Figma export script at {}",
        script.display()
    );
    let script_text = fs::read_to_string(&script).expect("read export script");
    assert!(
        script_text.contains("FIGMA_ACCESS_TOKEN"),
        "export script must read FIGMA_ACCESS_TOKEN from the environment"
    );
    let manifest = root.join("testing/fixtures/visual/figma-frames.json");
    assert!(manifest.is_file(), "missing {}", manifest.display());
    let _: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&manifest).expect("read manifest"))
            .expect("figma-frames.json must be valid JSON");
}
