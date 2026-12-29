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
        .embed_resources(slint_build::EmbedResourcesKind::EmbedFiles)
        .with_library_paths(std::collections::HashMap::from([(
            "ai".to_string(),
            ai_ui_dir(),
        )]));

    println!("cargo:rerun-if-changed=assets/fonts/JetBrainsMonoNerdFont-Regular.ttf");
    println!("cargo:rerun-if-changed=assets/fonts/Inter-VariableFont.ttf");
    println!("cargo:rerun-if-changed=assets/fonts/Roboto-VariableFont.ttf");
    println!("cargo:rerun-if-changed=ui/central-fonts.slint");

    slint_build::compile_with_config("ui/central.slint", config)
        .expect("failed to compile ui/central.slint");

    embed_windows_resources(&batch);
}

/// The agent pages the shell shows on its canvas (#948). They live in the AI plugin; a shell
/// built without it gets an empty stand-in, so no agent UI is compiled in.
fn ai_ui_dir() -> std::path::PathBuf {
    let shell =
        std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    if std::env::var_os("CARGO_FEATURE_PLUGIN_AI").is_none() {
        return shell.join("ui-without-ai");
    }
    let repo = shell
        .ancestors()
        .nth(2)
        .expect("the shell sits in apps/ of the repo");
    repo.join("plugins/ai/ui/agt/shell-host")
}

/// CNTRL-F-001 decision 6: icon and VERSIONINFO in `Central.exe`.
///
/// Checks the *target* OS (`CARGO_CFG_TARGET_OS`), not the host, so a cargo-xwin
/// cross-build from Linux embeds the same resources as a native Windows build.
fn embed_windows_resources(batch: &str) {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let manifest_dir =
        std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let windows_dir = manifest_dir.join("../../packaging/windows");
    let rc = windows_dir.join("central.rc");
    let icon = windows_dir.join("central.ico");
    println!("cargo:rerun-if-changed={}", rc.display());
    println!("cargo:rerun-if-changed={}", icon.display());

    let version = std::env::var("CARGO_PKG_VERSION").expect("CARGO_PKG_VERSION");
    let part = |key: &str| std::env::var(key).unwrap_or_else(|_| "0".into());
    // rc accepts forward slashes, which avoids escaping backslashes in the string.
    let icon_path = icon
        .canonicalize()
        .unwrap_or(icon)
        .to_string_lossy()
        .replace('\\', "/");
    let icon_path = icon_path.trim_start_matches("//?/");
    let macros = [
        format!("CENTRAL_ICON_PATH=\"{icon_path}\""),
        format!("CENTRAL_VER_MAJOR={}", part("CARGO_PKG_VERSION_MAJOR")),
        format!("CENTRAL_VER_MINOR={}", part("CARGO_PKG_VERSION_MINOR")),
        format!("CENTRAL_VER_PATCH={}", part("CARGO_PKG_VERSION_PATCH")),
        format!("CENTRAL_VERSION_STR=\"{version}\""),
        format!("CENTRAL_BATCH_STR=\"batch {batch}\""),
    ];
    embed_resource::compile(&rc, &macros)
        .manifest_optional()
        .expect("failed to compile packaging/windows/central.rc");
}
