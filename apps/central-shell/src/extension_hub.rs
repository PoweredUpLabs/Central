//! Dewey: `EXT.MGR.010.001.DSK` — the extension hub: what is installed, listed by kind, with
//! the picked item's settings. `.110.101` searches, `.120.201` is the item header,
//! `.220.101` the list in the side rail, `.410.101` the remove dialog and `.910.101` the
//! empty state.
//!
//! Only what the app really has is shown: compiled-in plugins (tools are the ones with
//! `category = tools`), installed packs, and hubs joined in the Marketplace. There is no
//! connector kind, and nothing can be turned off without being removed.

use std::sync::Mutex;

use central_plugin_sdk::registry::{CatalogEntry, PluginHost};
use central_plugin_sdk::{Category, FieldKind, Permissions, SettingValue, SettingsPage};
use db_core::VaultManager;
use installed_surfaces::{installed_type_packs, PERSONAL_SPACE};
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};

use crate::plugins::PluginRuntime;
use crate::{
    CentralShell, ExtDetail, ExtField, ExtLine, ExtRow, ExtSection, ExtensionHubBridge,
    MarketplaceState,
};

/// Kind headers, in the order the rail lists them.
const KINDS: [(&str, &str); 4] = [
    ("tool", "Tools"),
    ("plugin", "Plugins"),
    ("pack", "Packs"),
    ("hub", "Hubs"),
];

/// One installed plugin, as read on the plugin worker.
pub struct PluginItem {
    entry: CatalogEntry,
    authors: Vec<String>,
    permissions: Permissions,
    pages: Vec<SettingsPage>,
    /// `(command id, title)`.
    commands: Vec<(String, String)>,
}

/// The installed items of the last load.
static ITEMS: Mutex<Vec<ExtDetailData>> = Mutex::new(Vec::new());

fn items() -> std::sync::MutexGuard<'static, Vec<ExtDetailData>> {
    ITEMS.lock().unwrap_or_else(|e| e.into_inner())
}

/// `ExtDetail` before it becomes Slint models, so it can be kept between loads.
#[derive(Clone, Default)]
struct ExtDetailData {
    kind: &'static str,
    target: String,
    name: String,
    icon: String,
    byline: String,
    removable: bool,
    remove_body: String,
    sections: Vec<SectionData>,
}

impl ExtDetailData {
    fn id(&self) -> String {
        format!("{}:{}", self.kind, self.target)
    }
}

#[derive(Clone, Default)]
struct SectionData {
    title: String,
    lines: Vec<ExtLine>,
    fields: Vec<FieldData>,
}

#[derive(Clone, Default)]
struct FieldData {
    page: String,
    key: String,
    label: String,
    help: String,
    kind: &'static str,
    on: bool,
    text: String,
    options: Vec<String>,
    selected: i32,
}

fn line(title: &str, detail: &str) -> ExtLine {
    ExtLine {
        title: title.into(),
        detail: detail.into(),
        ..ExtLine::default()
    }
}

fn action_line(title: &str, detail: &str, label: &str, kind: &str, id: &str) -> ExtLine {
    ExtLine {
        action: label.into(),
        action_kind: kind.into(),
        action_id: id.into(),
        ..line(title, detail)
    }
}

fn section(title: &str, lines: Vec<ExtLine>) -> SectionData {
    SectionData {
        title: title.into(),
        lines,
        fields: Vec::new(),
    }
}

/// Installed plugins with their settings pages and commands. Runs on the plugin worker.
pub fn read_plugins(host: &PluginHost) -> Vec<PluginItem> {
    let commands = host.commands();
    let pages = host.settings_pages();
    host.catalog()
        .into_iter()
        .filter(|entry| entry.installed)
        .map(|entry| {
            let manifest = host.manifest(&entry.id);
            let pages = pages
                .iter()
                .filter(|(plugin, _)| *plugin == entry.id)
                .filter_map(|(plugin, page)| host.settings_page(plugin, page).ok())
                .collect();
            let commands = commands
                .iter()
                .filter(|(plugin, _)| *plugin == entry.id)
                .map(|(_, c)| (c.id.clone(), c.title.clone()))
                .collect();
            PluginItem {
                authors: manifest
                    .as_ref()
                    .map(|m| m.plugin.authors.clone())
                    .unwrap_or_default(),
                permissions: manifest.map(|m| m.permissions).unwrap_or_default(),
                pages,
                commands,
                entry,
            }
        })
        .collect()
}

fn field(page: &SettingsPage, f: &central_plugin_sdk::SettingField) -> Option<FieldData> {
    let mut out = FieldData {
        page: page.id.clone(),
        key: f.key.clone(),
        label: f.label.clone(),
        help: f.help.clone(),
        ..FieldData::default()
    };
    match &f.kind {
        FieldKind::Toggle => {
            out.kind = "toggle";
            out.on = matches!(f.value, SettingValue::Bool(true));
        }
        FieldKind::Select { options } => {
            out.kind = "select";
            out.options = options.clone();
            if let SettingValue::Text(value) = &f.value {
                out.selected = options.iter().position(|o| o == value).unwrap_or(0) as i32;
            }
        }
        FieldKind::Text => {
            out.kind = "text";
            if let SettingValue::Text(value) = &f.value {
                out.text = value.clone();
            }
        }
        FieldKind::Number => {
            out.kind = "number";
            if let SettingValue::Number(value) = &f.value {
                out.text = value.to_string();
            }
        }
        FieldKind::Secret => {
            out.kind = "secret";
            out.on = matches!(f.value, SettingValue::Secret { set: true });
        }
        _ => return None,
    }
    Some(out)
}

fn about(version: &str, note: &str) -> SectionData {
    section(
        "About",
        vec![action_line(
            &format!("Version {version}"),
            note,
            "Check for updates",
            "updates",
            "central",
        )],
    )
}

fn plugin_detail(item: &PluginItem) -> ExtDetailData {
    let entry = &item.entry;
    let tool = entry.category == Category::Tools;
    let kind = if tool { "tool" } else { "plugin" };
    let by = if !item.authors.is_empty() {
        item.authors.join(", ")
    } else {
        "Central".to_string()
    };
    let mut sections = Vec::new();
    for page in &item.pages {
        let fields: Vec<FieldData> = page.fields.iter().filter_map(|f| field(page, f)).collect();
        if !fields.is_empty() {
            sections.push(SectionData {
                title: format!("{} settings", page.title),
                lines: Vec::new(),
                fields,
            });
        }
    }
    if !item.commands.is_empty() {
        let lines = item
            .commands
            .iter()
            .map(|(id, title)| action_line(title, "", "Run", "command", id))
            .collect();
        sections.push(section("Actions", lines));
    }
    let list = |values: &[String], none: &str| {
        if values.is_empty() {
            none.to_string()
        } else {
            values.join(", ")
        }
    };
    let access = &item.permissions;
    sections.push(section(
        "What it can do",
        vec![
            line("Reads", &list(&access.read_types, "No object types")),
            line("Changes", &list(&access.write_types, "No object types")),
            line("Connects to", &list(&access.network, "No websites")),
        ],
    ));
    sections.push(about(&entry.version, "Updates come with Central."));
    ExtDetailData {
        kind,
        target: entry.id.clone(),
        name: entry.name.clone(),
        icon: if entry.id == "central-plugin-ai" {
            entry.id.clone()
        } else {
            kind.to_string()
        },
        byline: format!(
            "{} · by {by} · {}",
            if tool { "Tool" } else { "Plugin" },
            entry.summary
        ),
        removable: true,
        remove_body: "This turns it off and takes it out of your extensions. \
                      Your objects are kept."
            .into(),
        sections,
    }
}

/// Installed packs, described by their Marketplace rows.
fn pack_details(window: &CentralShell, vault: Option<&VaultManager>) -> Vec<ExtDetailData> {
    let Some(vault) = vault else {
        return Vec::new();
    };
    let installed = installed_type_packs(vault, PERSONAL_SPACE).unwrap_or_default();
    let library = vault
        .list_type_library(PERSONAL_SPACE, false)
        .unwrap_or_default();
    window
        .global::<MarketplaceState>()
        .get_packs()
        .iter()
        .filter(|row| installed.iter().any(|id| id == row.pack_id.as_str()))
        .map(|row| {
            let names = |list: &str| -> Vec<String> {
                list.split(", ")
                    .filter(|name| !name.is_empty() && *name != "None")
                    .map(str::to_string)
                    .collect()
            };
            let mut contents = Vec::new();
            for name in names(&row.types) {
                let found = library
                    .iter()
                    .find(|t| t.singular_name.eq_ignore_ascii_case(&name));
                contents.push(match found {
                    Some(t) => ExtLine {
                        action_name: t.singular_name.as_str().into(),
                        action_plural: crate::schema_catalog::plural(&t.singular_name).into(),
                        ..action_line(&name, "Object type", "Open", "open-type", &t.type_key)
                    },
                    None => line(&name, "Object type"),
                });
            }
            contents.extend(names(&row.views).iter().map(|n| line(n, "View")));
            contents.extend(names(&row.templates).iter().map(|n| line(n, "Template")));
            let note = if row.removable {
                "Removing the pack keeps your objects."
            } else {
                "This pack can't be removed yet."
            };
            ExtDetailData {
                kind: "pack",
                target: row.pack_id.to_string(),
                name: row.name.to_string(),
                icon: "pack".into(),
                byline: format!("Pack · by Central · {}", row.summary),
                removable: row.removable,
                remove_body: "The types and properties it added are hidden. \
                              Your objects are kept."
                    .into(),
                sections: vec![
                    section("What's in this pack", contents),
                    about(&row.version, note),
                ],
            }
        })
        .collect()
}

/// Hubs joined in the Marketplace (kept until Central closes).
fn hub_details(window: &CentralShell) -> Vec<ExtDetailData> {
    window
        .global::<MarketplaceState>()
        .get_hubs()
        .iter()
        .filter(|hub| hub.joined)
        .map(|hub| ExtDetailData {
            kind: "hub",
            target: hub.hub_id.to_string(),
            name: hub.name.to_string(),
            icon: "hub".into(),
            byline: format!("Hub · {}", hub.summary),
            removable: true,
            remove_body: "You leave this hub. Your objects are kept.".into(),
            sections: vec![section("Connection", vec![line("Relay", &hub.relay)])],
        })
        .collect()
}

fn model<T: Clone + 'static>(rows: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(rows))
}

fn ui_detail(data: &ExtDetailData) -> ExtDetail {
    ExtDetail {
        id: data.id().into(),
        target: data.target.as_str().into(),
        name: data.name.as_str().into(),
        icon: data.icon.as_str().into(),
        byline: data.byline.as_str().into(),
        removable: data.removable,
        remove_title: format!("Remove {}?", data.name).into(),
        remove_body: data.remove_body.as_str().into(),
        sections: model(
            data.sections
                .iter()
                .map(|s| ExtSection {
                    title: s.title.as_str().into(),
                    lines: model(s.lines.clone()),
                    fields: model(
                        s.fields
                            .iter()
                            .map(|f| ExtField {
                                page: f.page.as_str().into(),
                                key: f.key.as_str().into(),
                                label: f.label.as_str().into(),
                                help: f.help.as_str().into(),
                                kind: f.kind.into(),
                                on: f.on,
                                text: f.text.as_str().into(),
                                options: model(
                                    f.options
                                        .iter()
                                        .map(|o| SharedString::from(o.as_str()))
                                        .collect(),
                                ),
                                selected: f.selected,
                            })
                            .collect(),
                    ),
                })
                .collect(),
        ),
    }
}

/// Puts the rail rows (filtered by the search) and the picked item on screen.
fn publish(window: &CentralShell) {
    let bridge = window.global::<ExtensionHubBridge>();
    let all = items();
    let query = bridge.get_query().to_lowercase();
    let mut rows = Vec::new();
    for (kind, header) in KINDS {
        let found: Vec<&ExtDetailData> = all
            .iter()
            .filter(|i| i.kind == kind && i.name.to_lowercase().contains(&query))
            .collect();
        if found.is_empty() {
            continue;
        }
        rows.push(ExtRow {
            header: header.into(),
            ..ExtRow::default()
        });
        rows.extend(found.iter().map(|i| ExtRow {
            id: i.id().into(),
            name: i.name.as_str().into(),
            icon: i.icon.as_str().into(),
            header: SharedString::default(),
        }));
    }
    bridge.set_total(all.len() as i32);
    // Rebuilding the rail would drop a press or the focus on a row, so only a change does.
    if bridge.get_rows().iter().ne(rows.iter().cloned()) {
        bridge.set_rows(model(rows));
    }
    let current = bridge.get_detail().id;
    let picked = all.iter().find(|i| i.id() == current.as_str()).or_else(|| {
        KINDS
            .iter()
            .find_map(|(kind, _)| all.iter().find(|i| i.kind == *kind))
    });
    bridge.set_detail(picked.map(ui_detail).unwrap_or_default());
}

/// Reads what is installed again and redraws the hub.
pub fn refresh(window: &CentralShell, runtime: &'static PluginRuntime) {
    let weak = window.as_weak();
    runtime.worker().run_then(read_plugins, move |plugins| {
        let Some(window) = weak.upgrade() else {
            return;
        };
        let mut all: Vec<ExtDetailData> = plugins.iter().map(plugin_detail).collect();
        match runtime.backend().connected_vault() {
            Some(vault) => {
                if let Ok(vault) = vault.lock() {
                    all.extend(pack_details(&window, Some(&vault)));
                }
            }
            None => all.extend(pack_details(&window, None)),
        }
        all.extend(hub_details(&window));
        *items() = all;
        publish(&window);
        window.global::<ExtensionHubBridge>().set_loaded(true);
    });
}

fn set_status(window: &CentralShell, status: String) {
    window
        .global::<ExtensionHubBridge>()
        .set_status(status.into());
}

/// After a plugin call: say why it failed, then redraw the shell's plugin parts and the hub.
fn after_change(
    window: &CentralShell,
    runtime: &'static PluginRuntime,
    result: Result<(), String>,
) {
    set_status(window, result.err().unwrap_or_default());
    crate::plugin_ui::sync_all(window, runtime.host());
    crate::refresh_marketplace_installables(window, &runtime.host().catalog());
    refresh(window, runtime);
}

fn remove_pack(window: &CentralShell, runtime: &'static PluginRuntime, pack_id: &str) {
    let Some(vault) = runtime.backend().connected_vault() else {
        return set_status(window, "Open a vault first.".into());
    };
    let status = match vault.lock() {
        Ok(vault) => {
            crate::marketplace_packs::remove_marketplace_pack(&vault, PERSONAL_SPACE, pack_id)
        }
        Err(_) => return set_status(window, "The vault is busy. Try again.".into()),
    };
    let state = window.global::<MarketplaceState>();
    let failed = status.contains("remove failed");
    if !failed {
        let packs = state.get_packs();
        for index in 0..packs.row_count() {
            if let Some(mut row) = packs.row_data(index) {
                if row.pack_id == pack_id {
                    row.injected = false;
                    packs.set_row_data(index, row);
                }
            }
        }
    }
    set_status(
        window,
        if failed {
            status.clone()
        } else {
            String::new()
        },
    );
    state.set_pack_status(status.into());
    refresh(window, runtime);
}

fn leave_hub(window: &CentralShell, runtime: &'static PluginRuntime, hub_id: &str) {
    let hubs = window.global::<MarketplaceState>().get_hubs();
    for index in 0..hubs.row_count() {
        if let Some(mut hub) = hubs.row_data(index) {
            if hub.hub_id == hub_id {
                hub.joined = false;
                hubs.set_row_data(index, hub);
            }
        }
    }
    refresh(window, runtime);
}

fn change_setting(
    weak: slint::Weak<CentralShell>,
    runtime: &'static PluginRuntime,
    plugin: String,
    change: impl FnOnce(&str) -> Result<(), String> + Send + 'static,
) {
    runtime.worker().run_then(
        move |_| change(&plugin),
        move |result| {
            if let Some(window) = weak.upgrade() {
                after_change(&window, runtime, result);
            }
        },
    );
}

/// Wires the hub to the plugin registry and the vault it is connected to.
pub fn wire_extension_hub(window: &CentralShell, runtime: &'static PluginRuntime) {
    let bridge = window.global::<ExtensionHubBridge>();

    let weak = window.as_weak();
    bridge.on_refresh(move || {
        if let Some(window) = weak.upgrade() {
            refresh(&window, runtime);
        }
    });

    let weak = window.as_weak();
    bridge.on_search(move |query| {
        if let Some(window) = weak.upgrade() {
            window.global::<ExtensionHubBridge>().set_query(query);
            publish(&window);
        }
    });

    let weak = window.as_weak();
    bridge.on_select(move |id| {
        let Some(window) = weak.upgrade() else {
            return;
        };
        let detail = items()
            .iter()
            .find(|i| i.id() == id.as_str())
            .map(ui_detail);
        if let Some(detail) = detail {
            let bridge = window.global::<ExtensionHubBridge>();
            bridge.set_status(SharedString::default());
            bridge.set_detail(detail);
        }
    });

    let weak = window.as_weak();
    bridge.on_remove(move |id| {
        let Some(window) = weak.upgrade() else {
            return;
        };
        let Some((kind, target)) = id.split_once(':') else {
            return;
        };
        match kind {
            "pack" => remove_pack(&window, runtime, target),
            "hub" => leave_hub(&window, runtime, target),
            _ => change_setting(weak.clone(), runtime, target.to_string(), move |plugin| {
                runtime.uninstall(plugin).map_err(|e| e.to_string())
            }),
        }
    });

    let weak = window.as_weak();
    bridge.on_set_toggle(move |plugin, page, key, on| {
        change_setting(weak.clone(), runtime, plugin.into(), move |plugin| {
            runtime
                .set_setting(plugin, &page, &key, SettingValue::Bool(on))
                .map_err(|e| e.to_string())
        });
    });

    let weak = window.as_weak();
    bridge.on_set_choice(move |plugin, page, key, choice| {
        let value = SettingValue::Text(choice.into());
        change_setting(weak.clone(), runtime, plugin.into(), move |plugin| {
            runtime
                .set_setting(plugin, &page, &key, value)
                .map_err(|e| e.to_string())
        });
    });

    // Text, number and secret fields; the page says which the key is.
    let weak = window.as_weak();
    bridge.on_set_text(move |plugin, page, key, text| {
        let text = text.to_string();
        change_setting(weak.clone(), runtime, plugin.into(), move |plugin| {
            let settings = runtime
                .host()
                .settings_page(plugin, &page)
                .map_err(|e| e.to_string())?;
            let field = settings
                .fields
                .iter()
                .find(|f| f.key == key.as_str())
                .ok_or_else(|| format!("No setting called {key}."))?;
            let result = match field.kind {
                FieldKind::Secret => runtime.set_secret_setting(plugin, &page, &key, &text),
                FieldKind::Number => {
                    let number: f64 = text
                        .trim()
                        .parse()
                        .map_err(|_| format!("{} needs a number.", field.label))?;
                    runtime.set_setting(plugin, &page, &key, SettingValue::Number(number))
                }
                _ => runtime.set_setting(plugin, &page, &key, SettingValue::Text(text)),
            };
            result.map_err(|e| e.to_string())
        });
    });
}
