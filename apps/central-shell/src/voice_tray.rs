//! Omarchy / Linux toolbar tray wrapper for Central Talk (optional `talk-tray` feature).

use std::net::SocketAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use crate::voice::embedded_listen_addr;
use crate::voice_status::{fetch_voice_status_json, tray_health_label};
use crate::voice_tray_icon::{raster_tray_icon, tray_svg_bytes};
use crate::voice_ui::run_voice_tray_popup;

static POPUP_OPEN: AtomicBool = AtomicBool::new(false);

/// Run tray icon loop when built with `--features talk-tray`; otherwise popup-only.
pub fn run_tray_application() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(feature = "talk-tray")]
    {
        return run_with_tray_icon();
    }
    #[cfg(not(feature = "talk-tray"))]
    {
        tracing::warn!(
            "central-talk-tray built without `talk-tray` feature; opening popup only (see handoff for tray deps)"
        );
        run_voice_tray_popup()
    }
}

#[cfg(feature = "talk-tray")]
fn run_with_tray_icon() -> Result<(), Box<dyn std::error::Error>> {
    use tray_icon::menu::{Menu, MenuEvent, MenuItem};
    use tray_icon::{Icon, TrayIcon, TrayIconBuilder, TrayIconEvent};

    let tray_menu = Menu::new();
    let open_i = MenuItem::new("Open Central Talk", true, None);
    let quit_i = MenuItem::new("Quit", true, None);
    tray_menu.append(&open_i)?;
    tray_menu.append(&quit_i)?;

    let icon = tray_icon_for_health("unknown")?;
    let tray: Arc<Mutex<TrayIcon>> = Arc::new(Mutex::new(
        TrayIconBuilder::new()
            .with_menu(Box::new(tray_menu))
            .with_tooltip("Central Talk: unknown")
            .with_icon(icon)
            .build()?,
    ));

    let poll_addr = embedded_listen_addr();
    let tray_poll = tray.clone();
    thread::spawn(move || poll_tray_health(poll_addr, tray_poll));

    let menu_channel = MenuEvent::receiver();
    let open_id = open_i.id().clone();
    let quit_id = quit_i.id().clone();

    TrayIconEvent::set_event_handler(Some(move |event| {
        if let TrayIconEvent::Click {
            button: tray_icon::MouseButton::Left,
            button_state: tray_icon::MouseButtonState::Up,
            ..
        } = event
        {
            let _ = slint::invoke_from_event_loop(open_popup);
        }
    }));

    loop {
        if let Ok(event) = menu_channel.recv_timeout(Duration::from_millis(200)) {
            if event.id == open_id {
                let _ = slint::invoke_from_event_loop(open_popup);
            } else if event.id == quit_id {
                break;
            }
        }
        thread::sleep(Duration::from_millis(50));
    }
    Ok(())
}

#[cfg(feature = "talk-tray")]
fn poll_tray_health(poll_addr: Option<SocketAddr>, tray: Arc<Mutex<TrayIcon>>) {
    loop {
        let label = match fetch_voice_status_json(poll_addr) {
            Ok(json) => tray_health_label(Some(&json)).to_string(),
            Err(_) => "unknown".to_string(),
        };
        if let Ok(icon) = tray_icon_for_health(&label) {
            if let Ok(t) = tray.lock() {
                let _ = t.set_icon(Some(icon));
                let _ = t.set_tooltip(Some(format!("Central Talk: {label}")));
            }
        }
        thread::sleep(Duration::from_secs(5));
    }
}

#[cfg(feature = "talk-tray")]
fn open_popup() {
    if POPUP_OPEN.swap(true, Ordering::SeqCst) {
        return;
    }
    let result = run_voice_tray_popup();
    POPUP_OPEN.store(false, Ordering::SeqCst);
    if let Err(err) = result {
        tracing::error!(error = %err, "Central Talk popup failed");
    }
}

#[cfg(feature = "talk-tray")]
fn tray_icon_for_health(health: &str) -> Result<tray_icon::Icon, Box<dyn std::error::Error>> {
    let _canonical_svg = tray_svg_bytes(health);
    let (rgba, w, h) = raster_tray_icon(health);
    Ok(tray_icon::Icon::from_rgba(rgba, w, h)?)
}

#[cfg(not(feature = "talk-tray"))]
pub fn tray_icon_documentation_path(health: &str) -> &'static str {
    crate::voice_tray_icon::tray_svg_path(health)
}
