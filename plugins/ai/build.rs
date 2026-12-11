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

    let mut config = slint_build::CompilerConfiguration::new().with_style("fluent-dark".into());
    if emit_debug {
        config = config.with_debug_info(true);
    }
    slint_build::compile_with_config("ui/agt/workspace.slint", config.clone())
        .expect("compile ui/agt/workspace.slint");
    slint_build::compile_with_config("ui/voice/voice-hosts.slint", config)
        .expect("compile ui/voice/voice-hosts.slint");
}
