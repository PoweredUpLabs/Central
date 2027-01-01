#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use central_shell::{
    format_print_paths, needs_onboarding, resolve_vault_data_dir_with_override, wire_live_vault,
    wire_onboarding, CentralShell, HostCli,
};
use db_core::{VaultError, VaultManager};
use slint::{ComponentHandle, SharedString};
use std::sync::{Arc, Mutex};
use tracing::info;

#[tokio::main]
async fn main() -> std::process::ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // CNTRL-F-001 decision 7: the release exe is a GUI app, so CLI flags would print
    // nowhere. With any flag, attach to the parent console first; a double-click
    // (no flags) still opens no console window.
    #[cfg(windows)]
    if !args.is_empty() {
        attach_parent_console();
    }

    match run(&args).await {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(err) => {
            let msg = err.to_string();
            let dirs = central_shell::app_dirs(&|key| std::env::var(key).ok());
            report_startup_error(&dirs, &msg);
            std::process::ExitCode::FAILURE
        }
    }
}

fn report_startup_error(dirs: &central_shell::AppDirs, message: &str) {
    eprintln!("Error: {message}");
    let log_dir = &dirs.state;
    let _ = std::fs::create_dir_all(log_dir);
    let log_path = log_dir.join("startup-error.log");
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let body = format!(
        "Central failed to start (unix={ts}, version={})\n\n{message}\n",
        central_shell::build_info::settings_version_label()
    );
    let _ = std::fs::write(&log_path, body);

    let has_gui = if cfg!(windows) {
        true
    } else {
        std::env::var_os("DISPLAY").is_some() || std::env::var_os("WAYLAND_DISPLAY").is_some()
    };
    if has_gui {
        let detail = format!(
            "{message}\n\nDetails were saved to:\n{}",
            log_path.display()
        );
        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title("Central failed to start")
            .set_description(detail)
            .show();
    }
}

async fn run(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    vault_keys::use_real_profile();
    tracing_subscriber::fmt::init();
    let cli = HostCli::parse(args);

    if cli.print_version {
        println!("{}", central_shell::build_info::cli_version_line());
        return Ok(());
    }

    if cli.print_paths {
        let dirs = central_shell::app_dirs(&|key| std::env::var(key).ok());
        let vault = resolve_vault_data_dir_with_override(cli.data_dir.as_deref());
        print!("{}", format_print_paths(&dirs, &vault));
        return Ok(());
    }

    let forward_link = cli.forward_link.clone();

    // Crash reports on every OS (SHL.ENT.030.002.WIN on Windows: %LOCALAPPDATA%\Central\state\crash).
    let host_dirs = central_shell::app_dirs(&|key| std::env::var(key).ok());
    central_shell::install_panic_report(&host_dirs);

    #[cfg(unix)]
    let linux_dirs = {
        let dirs = host_dirs.clone();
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
        // No single-instance lock on Windows in 0.1.0 (CNTRL-F-001 decision 9): a second
        // launch fails on the vault lock and exits.
        let _ = &forward_link;
    }

    // The vault may have been made in a folder picked during setup. A saved folder that is
    // missing stops here: opening the default one instead would offer a second vault.
    let default_dir = resolve_vault_data_dir_with_override(cli.data_dir.as_deref());
    let data_dir = db_core::vault_location::saved_vault_dir(&default_dir)?;
    if cli.installed {
        // This surface has no lock screen, so it stays shut while the app lock is on.
        let mut state = ui_bridge::SettingsState::new(&data_dir);
        ui_bridge::lock_for_startup(&mut state);
        if state.pin_set {
            return Err("Central is locked. Open it without --installed and unlock it.".into());
        }
        info!(
            "Opening Central packs, plugins, and custom hubs against {:?}",
            data_dir
        );
        return central_shell::run_installed_surface(&data_dir);
    }
    let window = CentralShell::new()?;
    central_shell::apply_shell_initial_window_size(&window);
    central_shell::wire_title_bar(&window);
    // Slint requires a platform before set_xdg_app_id; call after the first window.
    central_shell::apply_xdg_app_id();

    // Sprint 58 — appearance theme follow (D12 off by default) + non-blocking update notice.
    {
        let dirs = central_shell::app_dirs(&|key| std::env::var(key).ok());
        let prefs = central_shell::load_appearance_prefs(&dirs);
        let theme = central_shell::resolve_startup_theme(&dirs, &|key| std::env::var(key).ok());
        central_shell::apply_mapped_theme(&window, &theme, prefs.omarchy_theme_follow);
        let settings = window.global::<central_shell::SettingsUiBridge>();
        settings.set_app_version(central_shell::build_info::settings_version_label().into());
        if let Some(notice) = central_shell::check_update_notice(
            &central_shell::build_info::running_release_identity(),
            &data_dir,
            None,
        ) {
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
        wire_onboarding(&window, default_dir.clone(), slot);
        let catalog = central_shell::load_shell_font_catalog();
        let bridge = window.global::<central_shell::CentralUiBridge>();
        bridge.set_fonts_loaded(true);
        bridge.set_ui_font_family(catalog.ui_family.into());
        bridge.set_icon_font_family(catalog.icon_set.into());
        bridge.set_icon_count(catalog.icon_count as i32);
        info!("Central first-run onboarding at {:?}", data_dir);
        window.run()?;
        central_shell::flush_pending_edits().await;
        return Ok(());
    }

    let loaded = match VaultManager::init_or_load(&data_dir) {
        // The saved vault key is kept under the owner's PIN or password: ask for it before
        // anything of the vault opens (CNTRL-B-027).
        Err(VaultError::KeyLocked) => {
            let catalog = central_shell::load_shell_font_catalog();
            let bridge = window.global::<central_shell::CentralUiBridge>();
            bridge.set_fonts_loaded(true);
            bridge.set_ui_font_family(catalog.ui_family.into());
            bridge.set_icon_font_family(catalog.icon_set.into());
            bridge.set_icon_count(catalog.icon_count as i32);
            match central_shell::launch_unlock::unlock_at_launch(&window, &data_dir) {
                central_shell::launch_unlock::LaunchUnlock::Opened(vault) => Ok(*vault),
                central_shell::launch_unlock::LaunchUnlock::Closed => {
                    central_shell::flush_pending_edits().await;
                    return Ok(());
                }
                central_shell::launch_unlock::LaunchUnlock::UseVaultKey => {
                    // Typing the vault key proves it is theirs, so the lock does not ask again
                    // right after.
                    window
                        .global::<central_shell::SettingsUiBridge>()
                        .set_pin_locked(false);
                    ui_bridge::mark_unlocked_at_launch();
                    Err(VaultError::MissingVaultKey)
                }
            }
        }
        other => other,
    };
    let mut vault = match loaded {
        Ok(vault) => vault,
        Err(VaultError::MissingVaultKey) => {
            let slot = Arc::new(Mutex::new(None));
            wire_onboarding(&window, default_dir.clone(), slot);
            let onboarding = window.global::<central_shell::OnboardingUiBridge>();
            onboarding.set_onboarding_open(true);
            onboarding.set_step("restore".into());
            onboarding.set_last_error(
                "Your vault is on this device, but the saved vault key is missing. Enter your 12-word vault key. Central cannot recover it.".into(),
            );
            let catalog = central_shell::load_shell_font_catalog();
            let bridge = window.global::<central_shell::CentralUiBridge>();
            bridge.set_fonts_loaded(true);
            bridge.set_ui_font_family(catalog.ui_family.into());
            bridge.set_icon_font_family(catalog.icon_set.into());
            bridge.set_icon_count(catalog.icon_count as i32);
            info!(
                "Vault data at {:?} needs the vault key; showing restore entry",
                data_dir
            );
            window.run()?;
            central_shell::flush_pending_edits().await;
            return Ok(());
        }
        Err(err) => return Err(err.into()),
    };
    if cli.reset_vault {
        info!(
            "--reset-vault flag detected; wiping and re-seeding clean local vault at {:?}",
            data_dir
        );
        vault.reset_vault()?;
    }
    let vault = Arc::new(Mutex::new(vault));

    // Same wiring the first-run path uses once a vault is created (SHL.ONB.010.201).
    wire_live_vault(&window, vault.clone());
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
        wire_onboarding(&window, default_dir.clone(), mirrored);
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
                    bridge.set_notice_phrase(SharedString::from(words.as_str()));
                    bridge.set_notice_blur_image(
                        central_shell::vault_key_blur::blur_image_for_phrase(&words),
                    );
                    bridge.set_notice_key_revealed(false);
                }
            }
        }
    }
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
    central_shell::flush_pending_edits().await;
    Ok(())
}

/// Attach to the console of the shell that started Central (PowerShell, cmd), so
/// `Central.exe --version` and `--print-paths` print there. No-op when there is no
/// parent console (Explorer, Start menu).
#[cfg(windows)]
fn attach_parent_console() {
    use windows_sys::Win32::System::Console::{AttachConsole, ATTACH_PARENT_PROCESS};
    // SAFETY: plain Win32 call with a constant argument, made once at startup before
    // anything writes to stdout or stderr.
    unsafe {
        AttachConsole(ATTACH_PARENT_PROCESS);
    }
}
