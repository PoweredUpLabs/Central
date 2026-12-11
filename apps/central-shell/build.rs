fn main() {
    let batch = std::env::var("CENTRAL_RELEASE_STAMP").unwrap_or_else(|_| "dev".into());
    println!("cargo:rerun-if-env-changed=CENTRAL_RELEASE_STAMP");
    println!("cargo:rustc-env=CENTRAL_RELEASE_STAMP={batch}");

    // ElementHandle (i-slint-backend-testing) requires Slint compiler debug info.
    // Always on for debug/test builds; for release set SLINT_EMIT_DEBUG_INFO=1.
    let profile = std::env::var("PROFILE").unwrap_or_default();
    let emit_debug = profile != "release" || std::env::var_os("SLINT_EMIT_DEBUG_INFO").is_some();

    // `slint!` macros (Sprint 14 host) read this env; keep them aligned with
    // `compile_with_config(... with_debug_info)`.
    if emit_debug {
        println!("cargo:rustc-env=SLINT_EMIT_DEBUG_INFO=1");
    }

    // fluent-dark, never Material. ui/sprint-21-editor.slint imports `Palette`
    // from std-widgets, so an unset style would follow the OS light/dark theme.
    let config = slint_build::CompilerConfiguration::new()
        .with_style("fluent-dark".into())
        .with_debug_info(emit_debug)
        .embed_resources(slint_build::EmbedResourcesKind::EmbedFiles);

    println!("cargo:rerun-if-changed=assets/fonts/JetBrainsMonoNerdFont-Regular.ttf");
    println!("cargo:rerun-if-changed=ui/central-fonts.slint");

    slint_build::compile_with_config("ui/central.slint", config)
        .expect("failed to compile ui/central.slint");
}
