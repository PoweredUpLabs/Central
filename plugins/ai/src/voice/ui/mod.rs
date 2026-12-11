//! Shell voice UI moved from `apps/central-shell` (F-028 step 5).

mod voice;
mod voice_prefs;
mod voice_status;
mod voice_tray;
mod voice_tray_icon;
mod voice_ui;

pub use voice::{
    embedded_app_state, embedded_enabled, embedded_listen_addr, spawn_embedded_voice_if_enabled,
    spawn_embedded_voice_server,
};
pub use voice_prefs::{apply_voice_env_file_if_present, load_voice_prefs, voice_env_path};
pub use voice_tray::run_tray_application;
pub use voice_ui::{run_voice_dashboard, run_voice_settings, run_voice_tray_popup};
pub use voice_status::fetch_voice_status_http;
