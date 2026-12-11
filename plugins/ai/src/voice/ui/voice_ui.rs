//! Central Talk Slint surfaces: settings + dashboard.

use std::net::SocketAddr;
use std::rc::Rc;
use std::time::Duration;

use super::voice::{embedded_listen_addr, restart_embedded_voice_if_enabled};
use super::voice_prefs::{
    apply_voice_prefs_to_env, load_voice_prefs, save_voice_prefs, VoicePrefs, EDGE_VOICE_OPTIONS,
};
use super::voice_status::{dash_labels_from_json, fetch_voice_status_json, VoiceDashLabels};
use slint::ComponentHandle;

slint::slint! {
    import { CentralTokens } from "apps/central-shell/ui/design-tokens.slint";
    import { CentralFonts } from "apps/central-shell/ui/central-fonts.slint";
    import { VoiceDashboardSurface, VoiceDashBridge } from "plugins/ai/ui/voice/voice-dashboard.slint";
    import { VoiceSettingsSurface, VoiceSettingsBridge } from "plugins/ai/ui/voice/voice-settings.slint";
    import { VoiceTrayPopup, VoiceTrayBridge } from "plugins/ai/ui/voice/voice-tray-popup.slint";
    export { VoiceDashBridge, VoiceSettingsBridge, VoiceTrayBridge }

    export component VoiceDashboardHost inherits Window {
        title: "Central Talk — Voice dashboard";
        preferred-width: 720px;
        preferred-height: 900px;
        min-width: 400px;
        min-height: 480px;
        background: CentralTokens.color-bg-canvas;
        default-font-family: CentralFonts.ui-family;
        default-font-size: CentralTokens.font-body-md;
        dashboard := VoiceDashboardSurface { width: 100%; height: 100%; }
    }

    export component VoiceSettingsHost inherits Window {
        title: "Central Talk — Voice settings";
        preferred-width: 520px;
        preferred-height: 640px;
        background: CentralTokens.color-bg-canvas;
        default-font-family: CentralFonts.ui-family;
        settings := VoiceSettingsSurface { width: 100%; height: 100%; }
    }

    export component VoiceTrayHost inherits VoiceTrayPopup {}
}

pub fn run_voice_dashboard() -> Result<(), Box<dyn std::error::Error>> {
    let window = VoiceDashboardHost::new()?;
    let poll_addr = embedded_listen_addr();
    wire_dashboard_poll(&window, poll_addr);
    window.run()?;
    Ok(())
}

pub fn run_voice_settings() -> Result<(), Box<dyn std::error::Error>> {
    let prefs = load_voice_prefs();
    let window = VoiceSettingsHost::new()?;
    wire_voice_settings_for(&window, prefs);
    window.run()?;
    Ok(())
}

/// Compact Settings + Dashboard popup (tray / Omarchy toolbar).
pub fn run_voice_tray_popup() -> Result<(), Box<dyn std::error::Error>> {
    let window = VoiceTrayHost::new()?;
    let prefs = load_voice_prefs();
    wire_voice_settings_tray(&window, prefs);
    wire_tray_popup_chrome(&window);
    wire_dashboard_poll_tray(&window, embedded_listen_addr());
    window.run()?;
    Ok(())
}

fn wire_tray_popup_chrome(window: &VoiceTrayHost) {
    let weak = window.as_weak();
    window
        .global::<VoiceTrayBridge>()
        .on_select_dashboard(move || {
            if let Some(host) = weak.upgrade() {
                host.global::<VoiceTrayBridge>()
                    .set_active_tab("dashboard".into());
            }
        });
    let weak = window.as_weak();
    window
        .global::<VoiceTrayBridge>()
        .on_select_settings(move || {
            if let Some(host) = weak.upgrade() {
                host.global::<VoiceTrayBridge>()
                    .set_active_tab("settings".into());
            }
        });
}

fn poll_dashboard(weak: slint::Weak<VoiceTrayHost>, addr: Option<SocketAddr>, manual: bool) {
    let Some(host) = weak.upgrade() else {
        return;
    };
    let dash = host.global::<VoiceDashBridge>();
    let tray = host.global::<VoiceTrayBridge>();
    dash.set_poll_status(if manual {
        "manual".into()
    } else {
        "polling".into()
    });
    match fetch_voice_status_json(addr) {
        Ok(json) => {
            apply_dash_labels(&dash, dash_labels_from_json(&json));
            tray.set_tray_status(super::voice_status::tray_health_label(Some(&json)).into());
        }
        Err(err) => {
            dash.set_poll_status(format!("error: {err}").into());
            tray.set_tray_status("unknown".into());
        }
    }
}

fn wire_dashboard_poll_tray(window: &VoiceTrayHost, poll_addr: Option<SocketAddr>) {
    let weak = window.as_weak();
    poll_dashboard(weak.clone(), poll_addr, false);
    let timer = slint::Timer::default();
    timer.start(
        slint::TimerMode::Repeated,
        Duration::from_secs(2),
        move || {
            poll_dashboard(weak.clone(), poll_addr, false);
        },
    );
    let weak = window.as_weak();
    window.global::<VoiceDashBridge>().on_refresh(move || {
        poll_dashboard(weak.clone(), poll_addr, true);
    });
}

fn wire_dashboard_poll(window: &VoiceDashboardHost, poll_addr: Option<SocketAddr>) {
    let weak = window.as_weak();
    let poll = |manual: bool| {
        let Some(host) = weak.upgrade() else {
            return;
        };
        let bridge = host.global::<VoiceDashBridge>();
        bridge.set_poll_status(if manual {
            "manual".into()
        } else {
            "polling".into()
        });
        match fetch_voice_status_json(poll_addr) {
            Ok(json) => apply_dash_labels(&bridge, dash_labels_from_json(&json)),
            Err(err) => bridge.set_poll_status(format!("error: {err}").into()),
        }
    };
    poll(false);
    let weak = window.as_weak();
    let timer = slint::Timer::default();
    timer.start(
        slint::TimerMode::Repeated,
        Duration::from_secs(2),
        move || {
            let Some(host) = weak.upgrade() else {
                return;
            };
            let bridge = host.global::<VoiceDashBridge>();
            bridge.set_poll_status("polling".into());
            match fetch_voice_status_json(poll_addr) {
                Ok(json) => apply_dash_labels(&bridge, dash_labels_from_json(&json)),
                Err(err) => bridge.set_poll_status(format!("error: {err}").into()),
            }
        },
    );
    let weak = window.as_weak();
    window.global::<VoiceDashBridge>().on_refresh(move || {
        if let Some(host) = weak.upgrade() {
            let bridge = host.global::<VoiceDashBridge>();
            bridge.set_poll_status("manual".into());
            match fetch_voice_status_json(poll_addr) {
                Ok(json) => apply_dash_labels(&bridge, dash_labels_from_json(&json)),
                Err(err) => bridge.set_poll_status(format!("error: {err}").into()),
            }
        }
    });
}

fn apply_dash_labels(bridge: &VoiceDashBridge, labels: VoiceDashLabels) {
    bridge.set_poll_status(labels.poll_status);
    bridge.set_bind_addr(labels.bind_addr);
    bridge.set_component_summary(labels.component_summary);
    bridge.set_connection_where(labels.connection_where);
    bridge.set_connection_how(labels.connection_how);
    bridge.set_connection_who(labels.connection_who);
    bridge.set_connection_network(labels.connection_network);
    bridge.set_connection_integrations(labels.connection_integrations);
}

macro_rules! wire_voice_settings_on {
    ($window:expr, $prefs:expr) => {{
        let window = $window;
        let prefs = $prefs;
        let bridge = window.global::<VoiceSettingsBridge>();
    bridge.set_edge_voice(prefs.edge_tts_voice.clone().into());
    bridge.set_stt_label(prefs.stt_engine.ui_label().into());
    let voice_index = EDGE_VOICE_OPTIONS
        .iter()
        .position(|v| *v == prefs.edge_tts_voice)
        .unwrap_or(0) as i32;
    bridge.set_voice_index(voice_index);

    let prefs = Rc::new(std::cell::RefCell::new(prefs));
    let weak = window.as_weak();
    window.global::<VoiceSettingsBridge>().on_cycle_voice({
        let prefs = prefs.clone();
        move || {
            let Some(host) = weak.upgrade() else {
                return;
            };
            let b = host.global::<VoiceSettingsBridge>();
            let mut p = prefs.borrow_mut();
            let idx = (b.get_voice_index() as usize + 1) % EDGE_VOICE_OPTIONS.len();
            p.edge_tts_voice = EDGE_VOICE_OPTIONS[idx].to_string();
            b.set_voice_index(idx as i32);
            b.set_edge_voice(p.edge_tts_voice.clone().into());
        }
    });

    let weak = window.as_weak();
    window.global::<VoiceSettingsBridge>().on_cycle_stt({
        let prefs = prefs.clone();
        move || {
            let Some(host) = weak.upgrade() else {
                return;
            };
            let b = host.global::<VoiceSettingsBridge>();
            let mut p = prefs.borrow_mut();
            p.stt_engine = p.stt_engine.cycle();
            b.set_stt_label(p.stt_engine.ui_label().into());
        }
    });

    let weak = window.as_weak();
    window.global::<VoiceSettingsBridge>().on_save({
        let prefs = prefs.clone();
        move || {
            let Some(host) = weak.upgrade() else {
                return;
            };
            let b = host.global::<VoiceSettingsBridge>();
            let prefs = prefs.borrow().clone();
            match save_voice_prefs(&prefs) {
                Ok(path) => {
                    apply_voice_prefs_to_env(&prefs);
                    let restart = restart_embedded_voice_if_enabled();
                    let msg = if restart {
                        format!("saved {:?}; embedded voice-server restarted", path)
                    } else {
                        format!(
                            "saved {:?}; restart standalone voice-server to apply STT changes",
                            path
                        )
                    };
                    b.set_save_status(msg.into());
                }
                Err(err) => b.set_save_status(format!("save failed: {err}").into()),
            }
        }
    });
    }};
}

fn wire_voice_settings_for(window: &VoiceSettingsHost, prefs: VoicePrefs) {
    wire_voice_settings_on!(window, prefs);
}

fn wire_voice_settings_tray(window: &VoiceTrayHost, prefs: VoicePrefs) {
    wire_voice_settings_on!(window, prefs);
}
