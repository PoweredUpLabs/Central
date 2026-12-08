#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use central_shell::{
    bind_snapshot_to_slint, resolve_vault_data_dir, spawn_backend_bridge_actor,
    wire_ui_callbacks_to_bridge, CentralWin11Shell,
};
use db_core::{QueryCapability, VaultManager};
use slint::ComponentHandle;
use tracing::info;
use ui_bridge::create_ui_bridge_channels;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();
    central_shell::apply_voice_env_file_if_present();
    central_shell::spawn_embedded_voice_if_enabled();

    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--voice-dashboard") {
        return central_shell::run_voice_dashboard();
    }
    if args.iter().any(|a| a == "--voice-settings") {
        return central_shell::run_voice_settings();
    }
    let should_reset_vault = args.iter().any(|a| a == "--reset-vault");

    let data_dir = resolve_vault_data_dir();
    if args.iter().any(|arg| arg == "--installed") {
        info!(
            "Opening Central packs, plugins, and custom hubs against {:?}",
            data_dir
        );
        return central_shell::run_installed_surface(&data_dir);
    }
    let mut vault = VaultManager::init_or_load(&data_dir)?;
    if should_reset_vault {
        info!(
            "--reset-vault flag detected; wiping and re-seeding clean local vault at {:?}",
            data_dir
        );
        vault.reset_vault()?;
    }
    let sprint21_collections = central_shell::collection_titles(
        &vault,
        "space-personal-vault",
        Some(&QueryCapability::Owner),
    );

    let window = CentralWin11Shell::new()?;
    let _ = central_shell::publish_sprint17(&window, &vault);
    let (ui_handle, backend_handle) = create_ui_bridge_channels(128);
    let initial_snapshot = spawn_backend_bridge_actor(vault, backend_handle);
    bind_snapshot_to_slint(&window, &initial_snapshot);
    wire_ui_callbacks_to_bridge(&window, ui_handle);
    central_shell::install_sprint21(&window, &sprint21_collections);
    central_shell::wire_tol_tools(&window);
    if let Err(err) = central_shell::wire_sprint20_shell(&window) {
        tracing::warn!("sprint 20 surface was not wired: {err}");
    }
    if let Err(err) = central_shell::wire_sprint25_shell(&window) {
        tracing::warn!("sprint 25 surface was not wired: {err}");
    }
    if let Err(err) = central_shell::wire_sprint29_shell(&window) {
        tracing::warn!("sprint 29 surface was not wired: {err}");
    }
    if let Err(err) = central_shell::wire_sprint30_shell(&window) {
        tracing::warn!("sprint 30 surface was not wired: {err}");
    }
    if let Err(err) = central_shell::wire_sprint31_shell(&window) {
        tracing::warn!("sprint 31 surface was not wired: {err}");
    }
    if let Err(err) = central_shell::wire_sprint33_shell(&window) {
        tracing::warn!("sprint 33 surface was not wired: {err}");
    }
    let catalog = central_shell::load_shell_font_catalog();
    let bridge = window.global::<central_shell::CentralUiBridge>();
    bridge.set_fonts_loaded(true);
    bridge.set_ui_font_family(catalog.ui_family.into());
    bridge.set_icon_font_family(catalog.icon_set.into());
    bridge.set_icon_count(catalog.icon_count as i32);

    info!(
        "Central Windows 11 4-Zone M3 Slint Shell initialized against live vault at {:?}",
        data_dir
    );
    window.run()?;
    Ok(())
}
