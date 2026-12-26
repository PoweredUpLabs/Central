//! Central Talk toolbar / tray entry (Omarchy-friendly compact popup).
//!
//! Default: open the tabbed Slint popup (Settings + Dashboard).
//! With `--features talk-tray`: pass `--tray` to keep a status icon in the panel.

use central_plugin_ai::voice::ui::{
    apply_voice_env_file_if_present, run_tray_application, run_voice_tray_popup,
    spawn_embedded_voice_if_enabled,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    vault_keys::use_real_profile();
    tracing_subscriber::fmt::init();
    apply_voice_env_file_if_present();
    spawn_embedded_voice_if_enabled();

    let args: Vec<String> = std::env::args().collect();
    let want_tray = args.iter().any(|a| a == "--tray");

    #[cfg(feature = "talk-tray")]
    if want_tray {
        return run_tray_application();
    }

    if want_tray {
        tracing::warn!("--tray requested but binary lacks `talk-tray` feature; opening popup");
    }
    run_voice_tray_popup()
}
