//! Renders installed plugin contributions into shell chrome (`SHL.ENT.120.101.DSK`).

use central_plugin_sdk::registry::PluginHost;
use central_plugin_sdk::{CommandOutcome, Host, Seam, SettingValue};
use db_core::VaultManager;
use slint::{ComponentHandle, ModelRc, VecModel};

use crate::plugin_host::UiRequest;
use crate::plugins::PluginRuntime;
use crate::{
    CentralShell, PluginUiBridge, UiPluginChannelPin, UiPluginSpaceRow, UiPluginSpaceSection,
    UiPluginStatusItem, UiPluginTopbarBtn,
};
use std::collections::BTreeMap;
use std::sync::{LazyLock, Mutex};

#[derive(Default, Clone)]
struct SpaceSectionUiState {
    create_open: bool,
    new_name: String,
    active_row: String,
}

static SPACE_SECTION_UI: LazyLock<Mutex<BTreeMap<(String, String), SpaceSectionUiState>>> =
    LazyLock::new(|| Mutex::new(BTreeMap::new()));

const AI_PLUGIN: &str = "central-plugin-ai";

pub fn wire_plugin_ui(window: &CentralShell, runtime: &'static PluginRuntime) {
    sync_all(window, runtime.host());
    crate::plugin_setup::wire(window, runtime);
    #[cfg(feature = "plugin-ai")]
    crate::agent_pages::wire(window, runtime);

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
                            if plugin_for_then == AI_PLUGIN {
                                #[cfg(feature = "plugin-ai")]
                                if panel == central_plugin_ai::chrome::PANEL_HQ {
                                    crate::agent_pages::open(&window, runtime, "home", "");
                                }
                            } else {
                                crate::plugin_setup::open(
                                    &window,
                                    runtime,
                                    &plugin_for_then,
                                    panel,
                                );
                            }
                        }
                        #[cfg(feature = "plugin-ai")]
                        update_central_talk_toggle(
                            &window,
                            runtime,
                            &plugin_for_then,
                            &command_for_then,
                        );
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
                    move |_outcome| {
                        if let Some(window) = weak.upgrade() {
                            update_central_talk_toggle(
                                &window,
                                runtime,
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
                    .set_dock_active_pin(pin_key);
                #[cfg(feature = "plugin-ai")]
                crate::agent_pages::open(&window, runtime, "home", "");
            }
        });

    let weak = window.as_weak();
    let setup_weak = window.as_weak();
    runtime.on_ui_request(move |req| {
        // SHL.SET.420.001 — panel requests go to the setup modal.
        crate::plugin_setup::on_request(setup_weak.clone(), runtime, &req);
        match req {
            UiRequest::Refresh(Seam::Topbar)
            | UiRequest::Refresh(Seam::StatusBar)
            | UiRequest::Refresh(Seam::ChannelRail)
            | UiRequest::Refresh(Seam::SpaceSection(_))
            | UiRequest::Refresh(Seam::Settings(_)) => {
                if let Some(window) = weak.upgrade() {
                    let space_id = window
                        .global::<crate::CentralUiBridge>()
                        .get_active_space_id()
                        .to_string();
                    sync_all(&window, runtime.host());
                    sync_space_sections(&window, runtime.host(), &space_id);
                }
            }
            _ => {}
        }
    });

    let worker = runtime.worker().clone();
    let weak = window.as_weak();
    window
        .global::<PluginUiBridge>()
        .on_toggle_space_section_create(move |plugin_id, section_id| {
            let key = (plugin_id.to_string(), section_id.to_string());
            let mut state = SPACE_SECTION_UI.lock().expect("space section ui");
            let entry = state.entry(key).or_default();
            entry.create_open = !entry.create_open;
            if entry.create_open {
                entry.new_name.clear();
            }
            if let Some(window) = weak.upgrade() {
                let space_id = window
                    .global::<crate::CentralUiBridge>()
                    .get_active_space_id()
                    .to_string();
                sync_space_sections(&window, runtime.host(), &space_id);
            }
        });

    window.global::<PluginUiBridge>().on_set_space_section_name(
        move |plugin_id, section_id, name| {
            let key = (plugin_id.to_string(), section_id.to_string());
            SPACE_SECTION_UI
                .lock()
                .expect("space section ui")
                .entry(key)
                .or_default()
                .new_name = name.to_string();
        },
    );

    let worker = runtime.worker().clone();
    let weak = window.as_weak();
    window
        .global::<PluginUiBridge>()
        .on_create_space_section_row(move |plugin_id, section_id, name| {
            let plugin_id = plugin_id.to_string();
            let section_id = section_id.to_string();
            let name = name.to_string();
            let space_id = weak
                .upgrade()
                .map(|w| {
                    w.global::<crate::CentralUiBridge>()
                        .get_active_space_id()
                        .to_string()
                })
                .unwrap_or_else(|| "space-personal-vault".into());
            let weak = weak.clone();
            let plugin_for_host = plugin_id.clone();
            let name_for_host = name.clone();
            let plugin_for_ui = plugin_id.clone();
            let section_for_ui = section_id.clone();
            worker.run_then(
                move |host| host.space_section_create(&plugin_for_host, &space_id, &name_for_host),
                move |result| {
                    if let Some(window) = weak.upgrade() {
                        if let Ok(object_id) = result {
                            let key = (plugin_for_ui.clone(), section_for_ui.clone());
                            if let Some(entry) = SPACE_SECTION_UI
                                .lock()
                                .expect("space section ui")
                                .get_mut(&key)
                            {
                                entry.create_open = false;
                                entry.new_name.clear();
                                entry.active_row = object_id.clone();
                            }
                            if plugin_for_ui == AI_PLUGIN && section_for_ui == "agents" {
                                if let Some(vault) = runtime.backend().connected_vault() {
                                    if let Ok(vault) = vault.lock() {
                                        crate::focus_agent_chat(&window, &vault, &object_id);
                                    }
                                }
                            }
                        }
                        let space_id = window
                            .global::<crate::CentralUiBridge>()
                            .get_active_space_id()
                            .to_string();
                        sync_space_sections(&window, runtime.host(), &space_id);
                    }
                },
            );
        });

    let worker = runtime.worker().clone();
    let weak = window.as_weak();
    window.global::<PluginUiBridge>().on_open_space_section_row(
        move |plugin_id, section_id, object_id| {
            let plugin_id = plugin_id.to_string();
            let section_id = section_id.to_string();
            let object_id = object_id.to_string();
            {
                let key = (plugin_id.clone(), section_id.clone());
                SPACE_SECTION_UI
                    .lock()
                    .expect("space section ui")
                    .entry(key)
                    .or_default()
                    .active_row = object_id.clone();
            }
            let weak = weak.clone();
            let plugin_for_host = plugin_id.clone();
            let object_for_host = object_id.clone();
            let object_for_ui = object_id.clone();
            let plugin_for_panel = plugin_id.clone();
            worker.run_then(
                move |host| host.space_section_open(&plugin_for_host, &object_for_host),
                move |_result| {
                    if let Some(window) = weak.upgrade() {
                        if plugin_for_panel == AI_PLUGIN {
                            if let Some(vault) = runtime.backend().connected_vault() {
                                if let Ok(vault) = vault.lock() {
                                    crate::focus_agent_chat(&window, &vault, &object_for_ui);
                                }
                            }
                        }
                        #[cfg(feature = "plugin-ai")]
                        if plugin_for_panel == AI_PLUGIN {
                            crate::agent_pages::open(&window, runtime, "chat", &object_for_ui);
                        }
                        let space_id = window
                            .global::<crate::CentralUiBridge>()
                            .get_active_space_id()
                            .to_string();
                        sync_space_sections(&window, runtime.host(), &space_id);
                    }
                },
            );
        },
    );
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

/// Ask Central Agent: the chat beside the open object, or Central Talk's own window when no
/// object is open.
#[cfg(feature = "plugin-ai")]
fn update_central_talk_toggle(
    window: &CentralShell,
    runtime: &'static PluginRuntime,
    plugin_id: &str,
    command_id: &str,
) {
    use central_plugin_ai::chrome;
    let toggles = [chrome::CMD_CENTRAL_TALK_TOGGLE, chrome::CMD_CENTRAL_AGENT];
    if plugin_id != AI_PLUGIN
        || !(toggles.contains(&command_id) || command_id == chrome::CMD_CENTRAL_TALK_OPEN)
    {
        return;
    }
    let bridge = window.global::<PluginUiBridge>();
    let open = !toggles.contains(&command_id) || !bridge.get_central_talk_open();
    bridge.set_central_talk_open(open);
    if open {
        crate::agent_pages::open_talk(window, runtime);
    } else {
        crate::agent_pages::close_talk(window);
    }
}

pub fn sync_space_sections(window: &CentralShell, host: &PluginHost, space_id: &str) {
    let ui = SPACE_SECTION_UI.lock().expect("space section ui");
    let sections: Vec<UiPluginSpaceSection> = host
        .space_sections(space_id)
        .into_iter()
        .map(
            |(plugin_id, section_id, title, header, row, add, summary, rows)| {
                let key = (plugin_id.clone(), section_id.clone());
                let state = ui.get(&key).cloned().unwrap_or_default();
                UiPluginSpaceSection {
                    plugin_id: plugin_id.into(),
                    section_id: section_id.into(),
                    title: title.into(),
                    header_dewey: header.into(),
                    row_dewey: row.into(),
                    add_dewey: add.into(),
                    summary: summary.into(),
                    rows: ModelRc::new(VecModel::from(
                        rows.into_iter()
                            .map(|row| UiPluginSpaceRow {
                                object_id: row.object_id.into(),
                                title: row.title.into(),
                                detail: row.detail.into(),
                            })
                            .collect::<Vec<_>>(),
                    )),
                    create_open: state.create_open,
                    new_name: state.new_name.clone().into(),
                    active_row_id: state.active_row.clone().into(),
                }
            },
        )
        .collect();
    drop(ui);
    window
        .global::<PluginUiBridge>()
        .set_space_sections(ModelRc::new(VecModel::from(sections)));
}

pub fn sync_all(window: &CentralShell, host: &PluginHost) {
    let bridge = window.global::<PluginUiBridge>();
    crate::topbar::set_palette_commands(
        host.commands()
            .into_iter()
            .map(|(plugin, c)| (plugin, c.id, c.title))
            .collect(),
    );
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
    #[cfg(feature = "plugin-ai")]
    if !matches!(
        host.host_for(AI_PLUGIN).setting("ai_enabled"),
        Some(SettingValue::Bool(true))
    ) {
        crate::agent_pages::close_all(window);
    }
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
        .get_dock_active_pin()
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

    let space_id = window
        .global::<crate::CentralUiBridge>()
        .get_active_space_id()
        .to_string();
    sync_space_sections(window, host, &space_id);
}
