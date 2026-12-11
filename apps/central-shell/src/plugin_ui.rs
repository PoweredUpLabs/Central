//! Renders installed plugin contributions into shell chrome (`SHL.HST.120.101.DSK`).

use central_plugin_sdk::registry::PluginHost;
use central_plugin_sdk::{CommandOutcome, Host, Seam, SettingValue};
use db_core::VaultManager;
use slint::{ComponentHandle, ModelRc, VecModel};

use crate::plugin_host::UiRequest;
use crate::plugins::PluginRuntime;
use crate::{
    CentralShell, PluginUiBridge, UiPluginChannelPin, UiPluginStatusItem, UiPluginTopbarBtn,
};

const AI_PLUGIN: &str = "central-plugin-ai";

pub fn wire_plugin_ui(window: &CentralShell, runtime: &'static PluginRuntime) {
    sync_all(window, runtime.host());

    let weak = window.as_weak();
    let worker = runtime.worker().clone();
    window
        .global::<PluginUiBridge>()
        .on_run_plugin_command(move |plugin_id, command_id| {
            let plugin_id = plugin_id.to_string();
            let command_id = command_id.to_string();
            let weak = weak.clone();
            let plugin_for_then = plugin_id.clone();
            let command_for_then = command_id.clone();
            worker.run_then(
                move |host| host.run_command(&plugin_id, &command_id),
                move |outcome| {
                    if let Some(window) = weak.upgrade() {
                        if let Ok(CommandOutcome::OpenPanel(panel)) = &outcome {
                            open_plugin_panel(&window, &plugin_for_then, panel);
                        }
                        #[cfg(feature = "plugin-ai")]
                        update_central_talk_toggle(&window, &plugin_for_then, &command_for_then);
                        sync_all(&window, runtime.host());
                    }
                },
            );
        });

    let weak = window.as_weak();
    let worker = runtime.worker().clone();
    #[cfg(feature = "plugin-ai")]
    {
        window
            .global::<PluginUiBridge>()
            .on_toggle_central_talk_shortcut(move || {
                let weak = weak.clone();
                worker.run_then(
                    move |host| {
                        host.run_command(
                            AI_PLUGIN,
                            central_plugin_ai::chrome::CMD_CENTRAL_TALK_TOGGLE,
                        )
                    },
                    move |outcome| {
                        if let Some(window) = weak.upgrade() {
                            if let Ok(CommandOutcome::OpenPanel(panel)) = &outcome {
                                open_plugin_panel(&window, AI_PLUGIN, panel);
                            }
                            update_central_talk_toggle(
                                &window,
                                AI_PLUGIN,
                                central_plugin_ai::chrome::CMD_CENTRAL_TALK_TOGGLE,
                            );
                            sync_all(&window, runtime.host());
                        }
                    },
                );
            });
    }
    #[cfg(not(feature = "plugin-ai"))]
    {
        window
            .global::<PluginUiBridge>()
            .on_toggle_central_talk_shortcut(|| {});
    }

    let weak = window.as_weak();
    let worker = runtime.worker().clone();
    #[cfg(feature = "plugin-ai")]
    {
        window
            .global::<PluginUiBridge>()
            .on_voice_ptt_toggle(move || {
                let weak = weak.clone();
                worker.run_then(
                    move |host| {
                        host.run_command(AI_PLUGIN, central_plugin_ai::chrome::CMD_VOICE_PTT_TOGGLE)
                    },
                    move |_outcome| {
                        let _ = weak.upgrade();
                    },
                );
            });
    }
    #[cfg(not(feature = "plugin-ai"))]
    {
        window.global::<PluginUiBridge>().on_voice_ptt_toggle(|| {});
    }

    let weak = window.as_weak();
    window
        .global::<PluginUiBridge>()
        .on_activate_channel_pin(move |plugin_id, pin_key| {
            if plugin_id.as_str() != AI_PLUGIN {
                return;
            }
            if let Some(window) = weak.upgrade() {
                window
                    .global::<crate::CentralUiBridge>()
                    .set_channels_active_pin(pin_key);
                #[cfg(feature = "plugin-ai")]
                central_plugin_ai::agt_ui::show_pepper_hq();
            }
        });

    let weak = window.as_weak();
    runtime.on_ui_request(move |req| match req {
        UiRequest::Refresh(Seam::Topbar)
        | UiRequest::Refresh(Seam::StatusBar)
        | UiRequest::Refresh(Seam::ChannelRail)
        | UiRequest::Refresh(Seam::Settings(_)) => {
            if let Some(window) = weak.upgrade() {
                sync_all(&window, runtime.host());
            }
        }
        _ => {}
    });
}

pub fn migrate_legacy_ai_pref(runtime: &PluginRuntime, vault: &VaultManager) {
    #[cfg(feature = "plugin-ai")]
    {
        if runtime.prefs().setting(AI_PLUGIN, "ai_enabled").is_some() {
            return;
        }
        central_plugin_ai::seed_ai_enabled_from_legacy(vault, |enabled| {
            let _ = runtime.set_setting(
                AI_PLUGIN,
                central_plugin_ai::chrome::SETTINGS_AI,
                "ai_enabled",
                SettingValue::Bool(enabled),
            );
        });
    }
}

fn update_central_talk_toggle(window: &CentralShell, plugin_id: &str, command_id: &str) {
    #[cfg(feature = "plugin-ai")]
    {
        if plugin_id != AI_PLUGIN {
            return;
        }
        if command_id != central_plugin_ai::chrome::CMD_CENTRAL_TALK_TOGGLE
            && command_id != central_plugin_ai::chrome::CMD_CENTRAL_TALK_OPEN
        {
            return;
        }
        let bridge = window.global::<PluginUiBridge>();
        let open = if command_id == central_plugin_ai::chrome::CMD_CENTRAL_TALK_OPEN {
            true
        } else {
            !bridge.get_central_talk_open()
        };
        bridge.set_central_talk_open(open);
    }
    let _ = (window, plugin_id, command_id);
}

#[cfg(feature = "plugin-ai")]
fn open_plugin_panel(window: &CentralShell, plugin_id: &str, panel: &str) {
    if plugin_id != AI_PLUGIN {
        return;
    }
    match panel {
        p if p == central_plugin_ai::chrome::PANEL_CENTRAL_TALK => {
            central_plugin_ai::agt_ui::show_central_talk_window();
            window
                .global::<PluginUiBridge>()
                .set_central_talk_open(true);
        }
        p if p == central_plugin_ai::chrome::PANEL_HQ => {
            central_plugin_ai::agt_ui::show_pepper_hq()
        }
        _ => {}
    }
}

#[cfg(not(feature = "plugin-ai"))]
fn open_plugin_panel(_window: &CentralShell, _plugin_id: &str, _panel: &str) {}

pub fn sync_all(window: &CentralShell, host: &PluginHost) {
    let bridge = window.global::<PluginUiBridge>();
    let central_talk_open = bridge.get_central_talk_open();

    let launchers: Vec<UiPluginTopbarBtn> = host
        .topbar_launchers()
        .into_iter()
        .map(|(plugin_id, item)| UiPluginTopbarBtn {
            plugin_id: plugin_id.clone().into(),
            command_id: item.command.clone().into(),
            label: item.label.clone().into(),
            dewey: item.dewey.clone().into(),
            checked: if plugin_id == AI_PLUGIN {
                central_talk_open
            } else {
                item.checked
            },
            value: if plugin_id == AI_PLUGIN && central_talk_open {
                "open".into()
            } else if plugin_id == AI_PLUGIN {
                "closed".into()
            } else if item.checked {
                "open".into()
            } else {
                "closed".into()
            },
        })
        .collect();
    bridge.set_topbar_launchers(ModelRc::new(VecModel::from(launchers)));

    let status: Vec<UiPluginStatusItem> = host
        .status_items()
        .into_iter()
        .map(|(plugin_id, item)| {
            let dewey = if item.dewey.is_empty() {
                item.id.clone()
            } else {
                item.dewey.clone()
            };
            let ai_on = matches!(
                host.host_for(&plugin_id).setting("ai_enabled"),
                Some(SettingValue::Bool(true))
            );
            let (value, clickable) = if plugin_id == AI_PLUGIN {
                if !ai_on {
                    ("off", false)
                } else if central_talk_open {
                    ("open", true)
                } else {
                    ("idle", true)
                }
            } else {
                ("", true)
            };
            UiPluginStatusItem {
                plugin_id: plugin_id.into(),
                item_id: item.id.into(),
                dewey: dewey.into(),
                value: value.into(),
                text: item.text.into(),
                clickable,
            }
        })
        .collect();
    bridge.set_status_items(ModelRc::new(VecModel::from(status)));

    let active_pin = window
        .global::<crate::CentralUiBridge>()
        .get_channels_active_pin()
        .to_string();
    let pins: Vec<UiPluginChannelPin> = host
        .channel_pins()
        .into_iter()
        .map(|(plugin_id, pin)| UiPluginChannelPin {
            plugin_id: plugin_id.into(),
            pin_id: pin.id.into(),
            dewey: pin.dewey.into(),
            pin_key: pin.pin_key.clone().into(),
            label: pin.label.into(),
            selected: active_pin == pin.pin_key || pin.selected,
        })
        .collect();
    bridge.set_channel_pins(ModelRc::new(VecModel::from(pins)));
}
