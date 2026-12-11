fn main() {
    let profile = std::env::var("PROFILE").unwrap_or_default();
    let emit_debug = profile != "release" || std::env::var_os("SLINT_EMIT_DEBUG_INFO").is_some();
    if emit_debug {
        println!("cargo:rustc-env=SLINT_EMIT_DEBUG_INFO=1");
    }
    let repo_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root");
    println!("cargo:rustc-env=SLINT_INCLUDE_PATH={}", repo_root.display());
    println!("cargo:rerun-if-changed=ui/voice/");
    println!("cargo:rerun-if-changed=ui/agt/");
    println!("cargo:rerun-if-changed=../../apps/central-shell/ui/design-tokens.slint");
    println!("cargo:rerun-if-changed=../../apps/central-shell/ui/central-fonts.slint");
}
