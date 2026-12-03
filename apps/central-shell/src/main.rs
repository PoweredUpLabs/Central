#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use central_shell::{
    bind_snapshot_to_slint, format_print_paths, needs_onboarding,
    resolve_vault_data_dir_with_override, spawn_backend_bridge_actor, wire_import_export_shell,
    wire_onboarding, wire_schema_ui, wire_settings_api_shell, wire_settings_ui,
    wire_ui_callbacks_to_bridge, CentralShell, HostCli,
};
use db_core::VaultManager;
use slint::ComponentHandle;
use std::sync::{Arc, Mutex};
use tracing::info;
use ui_bridge::create_ui_bridge_channels;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();

    let args: Vec<String> = std::env::args().skip(1).collect();
    let cli = HostCli::parse(&args);

    if cli.print_version {
        println!("central {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }

    if cli.print_paths {
        let dirs = central_shell::app_dirs(&|key| std::env::var(key).ok());
        let vault = resolve_vault_data_dir_with_override(cli.data_dir.as_deref());
        print!("{}", format_print_paths(&dirs, &vault));
        return Ok(());
    }

    let forward_link = cli.forward_link.clone();

    #[cfg(unix)]
    let linux_dirs = {
        let dirs = central_shell::app_dirs(&|key| std::env::var(key).ok());
        central_shell::install_panic_report(&dirs);
        if let Ok(home) = std::env::var("HOME") {
            match central_shell::migrate_legacy_data_dir(&dirs, std::path::Path::new(&home)) {
                Ok(true) => info!(
                    "migrated legacy vault into {}",
                    dirs.data.join("vault").display()
                ),
                Ok(false) => {}
                Err(err) => tracing::warn!("legacy vault migration skipped: {err}"),
            }
        }
        let _ = central_shell::pick_backend(&|key| std::env::var(key).ok());
        match central_shell::claim_single_instance(&dirs, forward_link.as_deref())? {
            central_shell::InstanceRole::Secondary => {
                info!("another Central instance is running; forwarded launch and exiting");
                return Ok(());
            }
            central_shell::InstanceRole::Primary(listener) => Some((dirs, listener)),
        }
    };

    #[cfg(not(unix))]
    {
        let _ = &forward_link;
    }

    let data_dir = resolve_vault_data_dir_with_override(cli.data_dir.as_deref());
    if cli.installed {
        info!(
            "Opening Central packs, plugins, and custom hubs against {:?}",
            data_dir
        );
        return central_shell::run_installed_surface(&data_dir);
    }
    let window = CentralShell::new()?;
    // Slint requires a platform before set_xdg_app_id; call after the first window.
    central_shell::apply_xdg_app_id();

    // Sprint 58 — appearance theme follow (D12 off by default) + non-blocking update notice.
    {
        let dirs = central_shell::app_dirs(&|key| std::env::var(key).ok());
        let prefs = central_shell::load_appearance_prefs(&dirs);
        let theme = central_shell::resolve_startup_theme(&dirs, &|key| std::env::var(key).ok());
        central_shell::apply_mapped_theme(&window, &theme, prefs.omarchy_theme_follow);
        let settings = window.global::<central_shell::SettingsUiBridge>();
        settings.set_app_version(env!("CARGO_PKG_VERSION").into());
        if let Some(notice) =
            central_shell::check_update_notice(env!("CARGO_PKG_VERSION"), &data_dir, None)
        {
            settings.set_update_latest(notice.latest_version.clone().into());
            match central_shell::write_update_notice_state(&dirs, &notice) {
                Ok(path) => info!(
                    "update available: {} -> {} (notice at {})",
                    notice.running_version,
                    notice.latest_version,
                    path.display()
                ),
                Err(err) => tracing::warn!("could not write update notice: {err}"),
            }
        }
    }

    // Sprint 50: empty data dir shows create/restore before a vault is opened.
    if needs_onboarding(&data_dir) && !cli.reset_vault {
        let slot = Arc::new(Mutex::new(None));
        wire_onboarding(&window, data_dir.clone(), slot);
        let catalog = central_shell::load_shell_font_catalog();
        let bridge = window.global::<central_shell::CentralUiBridge>();
        bridge.set_fonts_loaded(true);
        bridge.set_ui_font_family(catalog.ui_family.into());
        bridge.set_icon_font_family(catalog.icon_set.into());
        bridge.set_icon_count(catalog.icon_count as i32);
        info!("Central first-run onboarding at {:?}", data_dir);
        window.run()?;
        return Ok(());
    }

    let mut vault = VaultManager::init_or_load(&data_dir)?;
    if cli.reset_vault {
        info!(
            "--reset-vault flag detected; wiping and re-seeding clean local vault at {:?}",
            data_dir
        );
        vault.reset_vault()?;
    }
    let vault = Arc::new(Mutex::new(vault));

    {
        let vault = vault.lock().expect("vault");
        let _ = central_shell::publish_sprint17(&window, &vault);
    }
    let (ui_handle, backend_handle) = create_ui_bridge_channels(128);
    let initial_snapshot = spawn_backend_bridge_actor(vault.clone(), backend_handle);
    bind_snapshot_to_slint(&window, &initial_snapshot);
    wire_ui_callbacks_to_bridge(&window, ui_handle);
    wire_schema_ui(&window, vault.clone());
    wire_settings_ui(&window, vault.clone());
    wire_import_export_shell(&window, vault.clone());
    wire_settings_api_shell(&window, vault.clone());
    // SHL.TOP.120.101 / 120.201: top bar search and Ctrl+K run full-text search.
    central_shell::wire_topbar_search(vault.clone());
    {
        let enabled = vault
            .lock()
            .ok()
            .map(|v| central_shell::local_api_host::local_api_enabled(&v))
            .unwrap_or(false);
        match central_shell::maybe_start_on_login(vault.clone(), enabled).await {
            Ok(Some(server)) => {
                info!(
                    "local API listening on {} (challenge {})",
                    server.local_addr,
                    server.challenge()
                );
                // Keep the server alive for the process lifetime.
                std::mem::forget(server);
            }
            Ok(None) => {}
            Err(err) => tracing::warn!("local API did not start: {err}"),
        }
    }
    {
        // Phrase-notice path for upgraded vaults that received a generated phrase.
        let mirrored = Arc::new(Mutex::new(
            vault.lock().ok().and_then(|_| None::<VaultManager>),
        ));
        wire_onboarding(&window, data_dir.clone(), mirrored);
        if let Ok(v) = vault.lock() {
            if v.crypto()
                .and_then(|c| c.generated_phrase_notice.clone())
                .is_some()
            {
                if let Ok(words) = v.recovery_phrase_words() {
                    let bridge = window.global::<central_shell::OnboardingUiBridge>();
                    bridge.set_onboarding_open(true);
                    bridge.set_step("notice".into());
                    bridge.set_phrase_words(central_shell::phrase_words(&words));
                    bridge.set_key_copied(false);
                    bridge.set_notice_phrase(words.into());
                }
            }
        }
    }
    central_shell::wire_tol_tools(&window);
    let catalog = central_shell::load_shell_font_catalog();
    let bridge = window.global::<central_shell::CentralUiBridge>();
    bridge.set_fonts_loaded(true);
    bridge.set_ui_font_family(catalog.ui_family.into());
    bridge.set_icon_font_family(catalog.icon_set.into());
    bridge.set_icon_count(catalog.icon_count as i32);

    #[cfg(unix)]
    if let Some((_dirs, listener)) = linux_dirs {
        let ui = window.as_weak();
        central_shell::spawn_instance_forwarder(listener, move |text| {
            let ui = ui.clone();
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(window) = ui.upgrade() {
                    let _ = window.window().show();
                    if !text.is_empty() {
                        info!("opened forwarded deep link from secondary instance: {text}");
                    }
                }
            });
        });
    }

    info!(
        "Central 4-Zone Slint Shell initialized against live vault at {:?}",
        data_dir
    );
    window.run()?;
    Ok(())
}
