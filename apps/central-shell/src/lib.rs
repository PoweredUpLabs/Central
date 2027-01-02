//! Central Slint shell library — UI bindings + vault bridge for the `central-shell` binary and tests.

use db_core::VaultManager;
use slint::{Color, ComponentHandle, Model, ModelRc, SharedString, VecModel};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use ui_bridge::{
    contracts::SyncHealthState, BackendBridgeHandle, TemplateIntent, UiBridgeHandle, UiIntent,
    UiViewportSnapshot,
};

pub mod build_info;
pub mod dashboard;
mod shell_window;

slint::include_modules!();

pub use shell_window::{
    apply_shell_initial_window_size, wire_title_bar, SHELL_INITIAL_HEIGHT, SHELL_INITIAL_WIDTH,
};

mod bin_view;
mod editor_ui;
pub mod extension_hub;
mod find_ui;
mod marketplace_packs;
mod object_chrome_ui;
mod sidebar_ui;
mod sprint15;
mod sprint17;
mod sprint23;
mod template_marketplace_ui;
mod templates_ui;
mod tol_clc;
mod tol_tools;
mod topbar;
mod views_ui;

pub use views_ui::{apply_and_publish, mark_graph_near, publish_views_session, wire_views_ui};

pub use editor_block::collection_titles;
pub use editor_ui::{
    editor_intent_from_ui, install_editor_defaults, slash_menu_rows, slash_row_count,
};
pub use marketplace_packs::wire_marketplace_packs;
pub use object_chrome_ui::{
    bind_chrome_and_templates, bind_object_chrome_view, wire_object_chrome_ui,
};
pub use sidebar_ui::{publish_sidebar_session, step_focus, wire_sidebar_ui};
pub use sprint15::{bind_chrome_view, chrome_payload};
pub use sprint17::{
    publish_calendar, publish_graph, publish_inline, publish_links, publish_list, publish_saved,
    wire_graph_home, wire_inline_toggle, wire_saved_view,
};
pub use sprint23::{publish_sprint23, wire_sprint23};
pub use templates_ui::{
    publish_picker_rows, publish_templates_session, wire_templates_ui, wire_templates_vault,
};
pub use tol_clc::{
    estimate_compound_and_1099, format_dollars, TaxEstimate, ESTIMATE_NET_1099_CENTS,
    ESTIMATE_PRINCIPAL_CENTS, ESTIMATE_RATE_BPS, ESTIMATE_YEARS,
};
pub use tol_tools::wire_tol_tools;
pub use topbar::{
    breadcrumb_trail, install_topbar, install_topbar_with_vault, record_topbar_navigation,
    run_topbar_query, set_topbar_sync_status, wire_topbar_search, TopbarDocument, TopbarQuery,
};

pub mod installed_ui;
pub use installed_ui::{run_installed_surface, wire_installed_actions, Sprint14Host};

pub mod shell_fonts;
mod sprint16;
pub use sprint16::wire_sprint16;

mod schema_catalog;
mod schema_ui;
pub use schema_ui::{harness_probes_enabled, wire_schema_ui, HARNESS_PROBES_ENV};

mod onboarding;
pub mod vault_key_blur;
pub use onboarding::{needs_onboarding, phrase_words, wire_onboarding, VAULT_KEY_WORDS};

mod catalog_synonyms;
pub mod launch_unlock;
mod settings_ui;
pub use settings_ui::wire_settings_ui;

mod io_ui;
pub use io_ui::{wire_import_export, wire_import_export_host, wire_import_export_shell};

pub mod local_api_host;
pub mod marketplace_plugins;
pub mod marketplace_tools;
pub mod plugin_host;

/// Refreshes Plugins and Tools tab models after a registry change.
pub(crate) fn refresh_marketplace_installables(
    window: &CentralShell,
    catalog: &[central_plugin_sdk::registry::CatalogEntry],
) {
    marketplace_plugins::fill_marketplace_plugins(window, catalog);
    marketplace_tools::fill_marketplace_tools(window, catalog);
}
#[cfg(feature = "plugin-ai")]
pub mod agent_pages;
pub mod plugin_setup;
pub mod plugin_ui;
pub mod plugins;
pub mod privacy_host;
pub use local_api_host::{maybe_start_on_login, wire_settings_api_host, wire_settings_api_shell};
pub use privacy_host::{
    wire_settings_privacy_host, wire_settings_privacy_host_empty, wire_settings_privacy_shell,
};

pub mod host_linux;
pub use host_linux::{
    app_dirs, app_dirs_for, check_update_notice, install_panic_report, load_appearance_prefs,
    load_omarchy_theme, map_omarchy_colors_toml, migrate_legacy_data_dir, omarchy_theme_path,
    pick_backend, pick_file_via_portal, resolve_startup_theme, save_appearance_prefs,
    save_file_via_portal, set_omarchy_theme_follow, version_is_newer, write_update_notice_state,
    AppDirs, AppearancePrefs, Backend, HostOs, MappedTheme, UpdateNotice, APP_ID,
    CENTRAL_DARK_ACCENT, CENTRAL_DARK_BG, CENTRAL_DARK_FG,
};

pub mod host_cli;
pub use host_cli::{format_print_paths, HostCli};

#[cfg(unix)]
pub use host_linux::{
    claim_single_instance, recv_forwarded_link, spawn_instance_forwarder, InstanceRole,
};

/// Embedded icon SVGs plus the UI font family the shell applies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShellFontCatalog {
    pub ui_family: &'static str,
    pub icon_set: &'static str,
    pub icon_count: usize,
}

/// Loads the shell typography family and counts the embedded Central Icons (Material Symbols) SVGs.
pub fn load_shell_font_catalog() -> ShellFontCatalog {
    const ICONS: &[&str] = &[
        include_str!("../ui/icons/add.svg"),
        include_str!("../ui/icons/arrow_back.svg"),
        include_str!("../ui/icons/arrow_forward.svg"),
        include_str!("../ui/icons/chat.svg"),
        include_str!("../ui/icons/check.svg"),
        include_str!("../ui/icons/check_box.svg"),
        include_str!("../ui/icons/check_box_outline_blank.svg"),
        include_str!("../ui/icons/chevron_down.svg"),
        include_str!("../ui/icons/chevron_right.svg"),
        include_str!("../ui/icons/code.svg"),
        include_str!("../ui/icons/content_copy.svg"),
        include_str!("../ui/icons/delete.svg"),
        include_str!("../ui/icons/description.svg"),
        include_str!("../ui/icons/drag_indicator.svg"),
        include_str!("../ui/icons/event.svg"),
        include_str!("../ui/icons/extension.svg"),
        include_str!("../ui/icons/filter_list.svg"),
        include_str!("../ui/icons/folder.svg"),
        include_str!("../ui/icons/help_outline.svg"),
        include_str!("../ui/icons/home.svg"),
        include_str!("../ui/icons/hub.svg"),
        include_str!("../ui/icons/info.svg"),
        include_str!("../ui/icons/label.svg"),
        include_str!("../ui/icons/language.svg"),
        include_str!("../ui/icons/left_panel.svg"),
        include_str!("../ui/icons/lightbulb.svg"),
        include_str!("../ui/icons/line_chevron_left.svg"),
        include_str!("../ui/icons/line_chevron_right.svg"),
        include_str!("../ui/icons/line_dashed_circle.svg"),
        include_str!("../ui/icons/line_page.svg"),
        include_str!("../ui/icons/line_plus.svg"),
        include_str!("../ui/icons/line_search.svg"),
        include_str!("../ui/icons/line_share.svg"),
        include_str!("../ui/icons/line_sliders.svg"),
        include_str!("../ui/icons/line_sparkle.svg"),
        include_str!("../ui/icons/line_trash.svg"),
        include_str!("../ui/icons/link.svg"),
        include_str!("../ui/icons/lock.svg"),
        include_str!("../ui/icons/more_horiz.svg"),
        include_str!("../ui/icons/more_vert.svg"),
        include_str!("../ui/icons/notifications.svg"),
        include_str!("../ui/icons/person.svg"),
        include_str!("../ui/icons/radio_button_unchecked.svg"),
        include_str!("../ui/icons/schedule.svg"),
        include_str!("../ui/icons/search.svg"),
        include_str!("../ui/icons/settings.svg"),
        include_str!("../ui/icons/share.svg"),
        include_str!("../ui/icons/star.svg"),
        include_str!("../ui/icons/stars_filled.svg"),
        include_str!("../ui/icons/swap_vert.svg"),
        include_str!("../ui/icons/sync.svg"),
        include_str!("../ui/icons/tune.svg"),
        include_str!("../ui/icons/widgets.svg"),
    ];
    let icon_count = ICONS.iter().filter(|svg| svg.contains("<svg")).count();
    ShellFontCatalog {
        ui_family: shell_fonts::UI_FONT_FAMILY,
        icon_set: "Central Icons",
        icon_count,
    }
}

/// Parses `#RRGGBB` hex color strings into `slint::Color`.
pub fn parse_hex_color(hex_str: &str) -> Color {
    let clean = hex_str.trim().trim_start_matches('#');
    if clean.len() == 6 {
        let r = u8::from_str_radix(&clean[0..2], 16).unwrap_or(59);
        let g = u8::from_str_radix(&clean[2..4], 16).unwrap_or(130);
        let b = u8::from_str_radix(&clean[4..6], 16).unwrap_or(246);
        Color::from_rgb_u8(r, g, b)
    } else {
        Color::from_rgb_u8(59, 130, 246)
    }
}

/// Apply a mapped Omarchy / Central dark theme onto the existing runtime accent setters.
///
/// `CentralTokens` exposes in-out hooks (`omarchy-theme-follow`, canvas/text/accent colours)
/// owned by sprint 58. Startup applies the accent through [`CentralUiBridge`] (the existing
/// runtime setter). Appearance prefs (D12, default off) live under the Central config directory.
pub fn apply_mapped_theme(window: &CentralShell, theme: &MappedTheme, follow_enabled: bool) {
    let bridge = window.global::<CentralUiBridge>();
    // Validate mapped hexes so invalid colours never reach the bridge.
    let _bg = parse_hex_color(&theme.background);
    let _fg = parse_hex_color(&theme.foreground);
    let _accent = parse_hex_color(&theme.accent);
    if theme.used_fallback || !follow_enabled {
        bridge.invoke_apply_accent("violet".into());
    } else {
        bridge.set_accent_theme("omarchy".into());
        bridge.set_accent_hex(theme.accent.clone().into());
    }
}

/// Alias for [`APP_ID`] (kept for callers introduced by the Linux packaging groundwork).
pub const XDG_APP_ID: &str = APP_ID;

/// Tags every shell window with [`APP_ID`]. Prefer calling before the first window
/// is created. Has no effect off Wayland / X11.
pub fn apply_xdg_app_id() {
    host_linux::apply_xdg_app_id();
}

/// Resolves the platform-appropriate persistent local vault directory:
/// - explicit `--data-dir` / `override_dir` when provided
/// - `CENTRAL_DATA_DIR` environment variable if set
/// - `%APPDATA%\Central` on Windows
/// - `$XDG_DATA_HOME/central/vault` (default `~/.local/share/central/vault`) on Linux/Unix
///
/// Legacy `~/.local/share/central-vault` is migrated once by [`migrate_legacy_data_dir`].
pub fn resolve_vault_data_dir() -> PathBuf {
    vault_data_dir_from_env(None, |key| std::env::var(key).ok())
}

/// Same as [`resolve_vault_data_dir`], with an optional CLI `--data-dir` override.
pub fn resolve_vault_data_dir_with_override(override_dir: Option<&Path>) -> PathBuf {
    vault_data_dir_from_env(override_dir, |key| std::env::var(key).ok())
}

fn vault_data_dir_from_env(
    override_dir: Option<&Path>,
    env: impl Fn(&str) -> Option<String>,
) -> PathBuf {
    if let Some(path) = override_dir {
        return path.to_path_buf();
    }
    let var = |key: &str| env(key).filter(|value| !value.trim().is_empty());
    if let Some(custom) = var("CENTRAL_DATA_DIR") {
        return PathBuf::from(custom);
    }
    if cfg!(windows) {
        // `%APPDATA%\Central` (SHL.ENT.030.002.WIN); never a path relative to the working folder.
        return host_linux::app_dirs_for(host_linux::HostOs::Windows, &|key| env(key)).data;
    }
    host_linux::app_dirs_for(host_linux::HostOs::Unix, &|key| env(key))
        .data
        .join("vault")
}

/// Opens agent chat chrome for a `system/agent` object (plugin Space section rows).
pub fn focus_agent_chat(window: &CentralShell, vault: &db_core::VaultManager, object_id: &str) {
    let Ok(Some(doc)) = vault.get_object(object_id) else {
        return;
    };
    if doc.object_type != db_core::ObjectType::Agent {
        return;
    }
    let bridge = window.global::<CentralUiBridge>();
    bridge.set_active_view_mode(SharedString::from("agent_chat"));
    bridge.set_active_object(to_slint_card(&ui_bridge::doc_to_ui_card(&doc)));
}

fn to_slint_link(link: &ui_bridge::UiNavLink) -> UiNavLink {
    UiNavLink {
        id: SharedString::from(link.id.as_str()),
        title: SharedString::from(link.title.as_str()),
        detail: SharedString::from(link.detail.as_str()),
        done: link.done,
    }
}

fn to_slint_card(c: &ui_bridge::UiObjectCard) -> UiObjectCard {
    UiObjectCard {
        id: SharedString::from(c.id.as_str()),
        space_id: SharedString::from(c.space_id.as_str()),
        title: SharedString::from(c.title.as_str()),
        type_key: SharedString::from(c.type_key.as_str()),
        type_name: SharedString::from(c.type_name.as_str()),
        status: SharedString::from(c.status.as_str()),
        priority: SharedString::from(c.priority.as_str()),
        updated_at_label: SharedString::from(c.updated_at_label.as_str()),
        summary_props: SharedString::from(c.summary_props.as_str()),
        is_private: c.is_private,
        start_minute_24h: c.start_minute_24h,
        duration_minutes: c.duration_minutes,
        thumbnail_cid: SharedString::from(c.thumbnail_cid.as_str()),
        thumbnail_bytes: c.thumbnail_bytes,
        is_done: c.is_done,
    }
}

/// Keeps an existing `VecModel` when every row still has the same identity.
///
/// Replacing the `ModelRc` destroys `for` repeaters and drops focus, so a text
/// field would keep only the first committed character.
fn sync_rows<T: Clone + 'static>(
    current: ModelRc<T>,
    rows: Vec<T>,
    same_row: impl Fn(&T, &T) -> bool,
) -> ModelRc<T> {
    if let Some(model) = current.as_any().downcast_ref::<VecModel<T>>() {
        if model.row_count() == rows.len()
            && (0..rows.len()).all(|index| {
                model
                    .row_data(index)
                    .is_some_and(|existing| same_row(&existing, &rows[index]))
            })
        {
            for (index, row) in rows.into_iter().enumerate() {
                model.set_row_data(index, row);
            }
            return current;
        }
    }
    ModelRc::from(Rc::new(VecModel::from(rows)))
}

/// SHL.TOP.180.101 — the status bar's counts for the open object: its words, and its
/// to-do blocks not yet ticked ("412 words · 2 tasks open").
pub fn object_stats_label(blocks: &[ui_bridge::UiBlock]) -> String {
    let words: usize = blocks
        .iter()
        .map(|block| block.text.split_whitespace().count())
        .sum();
    let open = blocks
        .iter()
        .filter(|block| block.block_type == "todo" && !block.checked)
        .count();
    let mut label = format!("{words} {}", if words == 1 { "word" } else { "words" });
    if open > 0 {
        label.push_str(&format!(
            " · {open} {} open",
            if open == 1 { "task" } else { "tasks" }
        ));
    }
    label
}

/// Whether the older 360px object chrome overlay should be open
/// after a snapshot. The object page now docks Anytype's 320px properties panel
/// beside the text, so the overlay no longer opens by itself when an object opens:
/// it stays as it was left while the same object is open, closes when another
/// object opens, and closes as soon as the view leaves the object editor.
pub fn object_chrome_open_after(
    was_open: bool,
    prev_view_mode: &str,
    prev_object_id: &str,
    next_view_mode: &str,
    next_object_id: &str,
) -> bool {
    if next_view_mode != "object_editor" {
        return false;
    }
    let entered = prev_view_mode != "object_editor" || prev_object_id != next_object_id;
    was_open && !entered
}

/// Applies a live `UiViewportSnapshot` onto the Slint `CentralUiBridge` global.
pub fn bind_snapshot_to_slint(window: &CentralShell, snapshot: &UiViewportSnapshot) {
    let bridge = window.global::<CentralUiBridge>();
    // Remember what was showing before this snapshot, for the object chrome panel below.
    let prev_view_mode = bridge.get_active_view_mode().to_string();
    let prev_object_id = bridge.get_active_object().id.to_string();

    // 1. Spaces (`[UiSpace]`) & Active Space metadata
    let filter_q = snapshot
        .dock
        .as_ref()
        .map(|r| r.filter_query.to_lowercase())
        .unwrap_or_default();

    let slint_spaces: Vec<UiSpace> = snapshot
        .ui_spaces
        .iter()
        .filter(|sp| filter_q.is_empty() || sp.name.to_lowercase().contains(&filter_q))
        .map(|sp| UiSpace {
            id: SharedString::from(sp.id.as_str()),
            name: SharedString::from(sp.name.as_str()),
            icon: SharedString::from(sp.icon.as_str()),
            is_private: sp.is_private,
            is_active: sp.is_active,
            object_count: sp.object_count,
        })
        .collect();
    bridge.set_spaces(sync_rows(
        bridge.get_spaces(),
        slint_spaces,
        |left, right| left.id == right.id,
    ));

    let prev_space = bridge.get_active_space_id();
    bridge.set_active_space_id(SharedString::from(
        snapshot.sidebar.active_space_id.as_str(),
    ));
    if prev_space.as_str() != snapshot.sidebar.active_space_id.as_str() {
        let schema = window.global::<SchemaUiBridge>();
        schema.set_space_id(SharedString::from(
            snapshot.sidebar.active_space_id.as_str(),
        ));
        schema.invoke_refresh_content_model();
    }
    if let Some(active_sp) = snapshot
        .ui_spaces
        .iter()
        .find(|s| s.id == snapshot.sidebar.active_space_id)
    {
        bridge.set_active_space_name(SharedString::from(active_sp.name.as_str()));
        bridge.set_active_space_is_private(active_sp.is_private);
    }

    if let Some(rail) = &snapshot.dock {
        bridge.set_profile_username(SharedString::from(rail.user_profile.username.as_str()));
        bridge.set_vault_public_key(SharedString::from(
            rail.user_profile.public_key_hex.as_str(),
        ));
    }
    bridge.set_vault_owner_display_name(SharedString::from(
        snapshot.vault_owner_display_name.as_str(),
    ));
    bridge.set_central_network_vault_id(SharedString::from(
        snapshot.central_network_vault_id.as_str(),
    ));
    if let Some(rail) = &snapshot.dock {
        let slint_hubs: Vec<UiCommunityHub> = rail
            .community_hubs
            .iter()
            .filter(|hub| {
                filter_q.is_empty() || hub.display_name.to_lowercase().contains(&filter_q)
            })
            .map(|hub| UiCommunityHub {
                hub_id: SharedString::from(hub.hub_id.as_str()),
                display_name: SharedString::from(hub.display_name.as_str()),
                relay_url: SharedString::from(hub.relay_url.as_str()),
            })
            .collect();
        bridge.set_community_hubs(sync_rows(
            bridge.get_community_hubs(),
            slint_hubs,
            |left, right| left.hub_id == right.hub_id,
        ));
    }

    // 2. Object Types (`[UiObjectType]`) with live counts
    let slint_types: Vec<UiObjectType> = snapshot
        .ui_object_types
        .iter()
        .map(|t| UiObjectType {
            key: SharedString::from(t.key.as_str()),
            name: SharedString::from(t.name.as_str()),
            plural_name: SharedString::from(t.plural_name.as_str()),
            icon: SharedString::from(t.icon.as_str()),
            object_count: t.object_count,
            is_system: t.is_system,
            is_selected: t.is_selected,
            default_template_id: SharedString::from(t.default_template_id.as_str()),
        })
        .collect();
    bridge.set_object_types(sync_rows(
        bridge.get_object_types(),
        slint_types,
        |left, right| left.key == right.key,
    ));
    // SHL.RAL.020.002 — every type, for the rail's edit mode.
    let rail_types: Vec<UiRailType> = snapshot
        .ui_rail_types
        .iter()
        .map(|t| UiRailType {
            key: SharedString::from(t.key.as_str()),
            name: SharedString::from(t.plural_name.as_str()),
            shown: t.shown,
        })
        .collect();
    let sidebar_bridge = window.global::<SidebarUiBridge>();
    sidebar_bridge.set_rail_types(sync_rows(
        sidebar_bridge.get_rail_types(),
        rail_types,
        |left, right| left.key == right.key,
    ));
    // CVS.BLK.400.201 — every type the New object dialog offers.
    let slint_create_types: Vec<UiObjectType> = snapshot
        .ui_create_types
        .iter()
        .map(|t| UiObjectType {
            key: SharedString::from(t.key.as_str()),
            name: SharedString::from(t.name.as_str()),
            plural_name: SharedString::from(t.plural_name.as_str()),
            icon: SharedString::from(t.icon.as_str()),
            object_count: t.object_count,
            is_system: t.is_system,
            is_selected: t.is_selected,
            default_template_id: SharedString::from(t.default_template_id.as_str()),
        })
        .collect();
    bridge.set_create_types(sync_rows(
        bridge.get_create_types(),
        slint_create_types,
        |left, right| left.key == right.key,
    ));
    bridge.set_selected_type_key(SharedString::from(snapshot.selected_type_key.as_str()));
    bridge.set_selected_type_name(SharedString::from(snapshot.selected_type_name.as_str()));
    bridge.set_selected_type_plural(SharedString::from(snapshot.selected_type_plural.as_str()));
    bridge.set_space_type_counts(SharedString::from(snapshot.space_type_counts.as_str()));
    bridge.set_space_favorites(sync_rows(
        bridge.get_space_favorites(),
        snapshot
            .ui_space_favorites
            .iter()
            .map(to_slint_link)
            .collect(),
        |left, right| left.id == right.id,
    ));
    bridge.set_space_favorites_summary(SharedString::from(
        snapshot.space_favorites_summary.as_str(),
    ));
    bridge.set_space_pinned(sync_rows(
        bridge.get_space_pinned(),
        snapshot.ui_space_pinned.iter().map(to_slint_link).collect(),
        |left, right| left.id == right.id,
    ));
    bridge.set_space_saved_views(sync_rows(
        bridge.get_space_saved_views(),
        snapshot
            .ui_space_saved_views
            .iter()
            .map(to_slint_link)
            .collect(),
        |left, right| left.id == right.id,
    ));
    bridge.set_space_saved_views_summary(SharedString::from(
        snapshot.space_saved_views_summary.as_str(),
    ));
    bridge.set_space_tools(sync_rows(
        bridge.get_space_tools(),
        snapshot.ui_space_tools.iter().map(to_slint_link).collect(),
        |left, right| left.id == right.id,
    ));
    bridge.set_space_tools_summary(SharedString::from(snapshot.space_tools_summary.as_str()));
    bridge.set_space_bin(sync_rows(
        bridge.get_space_bin(),
        snapshot.ui_space_bin.iter().map(to_slint_link).collect(),
        |left, right| left.id == right.id,
    ));
    bridge.set_space_bin_summary(SharedString::from(snapshot.space_bin_summary.as_str()));
    bridge.set_active_tool_id(SharedString::from(snapshot.active_tool_id.as_str()));
    bridge.set_active_saved_view_id(SharedString::from(snapshot.active_saved_view_id.as_str()));

    // 3. Query Objects (`[UiObjectCard]`) & Recent Objects
    let slint_query_objs: Vec<UiObjectCard> = snapshot
        .ui_query_objects
        .iter()
        .map(to_slint_card)
        .collect();
    bridge.set_query_objects(sync_rows(
        bridge.get_query_objects(),
        slint_query_objs.clone(),
        |left, right| left.id == right.id,
    ));

    let recent_objs: Vec<UiObjectCard> = slint_query_objs.iter().take(6).cloned().collect();

    // Object tabs are the same objects, less any the user closed. Opening a closed
    // one again brings its tab back.
    let mut closed_tabs: Vec<SharedString> = bridge.get_closed_tab_ids().iter().collect();
    if snapshot.active_view_mode_str == "object_editor" {
        if let Some(active) = snapshot.active_object_card.as_ref() {
            let newly_opened = bridge.get_active_view_mode() != "object_editor"
                || bridge.get_active_object().id != active.id.as_str();
            if newly_opened && closed_tabs.iter().any(|id| id == active.id.as_str()) {
                closed_tabs.retain(|id| id != active.id.as_str());
                bridge.set_closed_tab_ids(ModelRc::new(VecModel::from(closed_tabs.clone())));
            }
        }
    }
    let object_tabs: Vec<UiObjectCard> = recent_objs
        .iter()
        .filter(|card| !closed_tabs.contains(&card.id))
        .cloned()
        .collect();
    bridge.set_object_tabs(sync_rows(
        bridge.get_object_tabs(),
        object_tabs,
        |left, right| left.id == right.id,
    ));
    bridge.set_recent_objects(sync_rows(
        bridge.get_recent_objects(),
        recent_objs,
        |left, right| left.id == right.id,
    ));

    // 4. Kanban columns already grouped by the vault query snapshot.
    let slint_cols: Vec<UiKanbanColumn> = snapshot
        .kanban
        .iter()
        .flat_map(|board| board.columns.iter())
        .map(|col| {
            let cards: Vec<UiObjectCard> = col
                .cards
                .iter()
                .filter_map(|card| {
                    snapshot
                        .ui_query_objects
                        .iter()
                        .find(|row| row.id == card.object_id)
                        .map(to_slint_card)
                })
                .collect();
            UiKanbanColumn {
                column_id: SharedString::from(col.column_id.as_str()),
                title: SharedString::from(col.header_title.as_str()),
                accent_color: parse_hex_color(&col.accent_color_token),
                cards: ModelRc::from(Rc::new(VecModel::from(cards))),
            }
        })
        .collect();
    bridge.set_kanban_columns(ModelRc::from(Rc::new(VecModel::from(slint_cols))));

    // 5. ShareGrants (`[UiShareGrantRow]`)
    let slint_grants: Vec<UiShareGrantRow> = snapshot
        .ui_share_grants
        .iter()
        .map(|g| UiShareGrantRow {
            grant_id: SharedString::from(g.grant_id.as_str()),
            object_id: SharedString::from(g.object_id.as_str()),
            object_title: SharedString::from(g.object_title.as_str()),
            source_space: SharedString::from(g.source_space.as_str()),
            target_space: SharedString::from(g.target_space.as_str()),
            visibility_label: SharedString::from(g.visibility_label.as_str()),
            ucan_cid: SharedString::from(g.ucan_cid.as_str()),
            revoked: g.revoked,
        })
        .collect();
    bridge.set_share_grants(sync_rows(
        bridge.get_share_grants(),
        slint_grants,
        |left, right| left.grant_id == right.grant_id,
    ));
    let slint_groups: Vec<UiShareSpaceGroup> = snapshot
        .ui_share_groups
        .iter()
        .map(|group| UiShareSpaceGroup {
            space_id: SharedString::from(group.space_id.as_str()),
            label: SharedString::from(group.label.as_str()),
            grant_count: group.grant_count,
            object_titles: SharedString::from(group.object_titles.as_str()),
        })
        .collect();
    bridge.set_share_groups(sync_rows(
        bridge.get_share_groups(),
        slint_groups,
        |left, right| left.space_id == right.space_id,
    ));
    bridge.set_share_outbound_summary(SharedString::from(snapshot.share_outbound_summary.as_str()));
    bridge.set_share_inbound_summary(SharedString::from(snapshot.share_inbound_summary.as_str()));
    bridge.set_share_group_summary(SharedString::from(snapshot.share_group_summary.as_str()));
    bridge.set_share_revoke_target(SharedString::from(snapshot.share_revoke_target.as_str()));
    bridge.set_share_revoke_title(SharedString::from(snapshot.share_revoke_title.as_str()));
    bridge.set_shared_data_badge_count(snapshot.sidebar.shared_data_badge_count as i32);

    let slint_schema: Vec<UiSchemaProperty> = snapshot
        .ui_schema_properties
        .iter()
        .map(|property| UiSchemaProperty {
            key: SharedString::from(property.key.as_str()),
            name: SharedString::from(property.name.as_str()),
            format: SharedString::from(property.format.as_str()),
            required: property.required,
            is_public: property.is_public,
        })
        .collect();
    bridge.set_schema_properties(sync_rows(
        bridge.get_schema_properties(),
        slint_schema,
        |left, right| left.key == right.key,
    ));
    bridge.set_schema_property_summary(SharedString::from(
        snapshot.schema_property_summary.as_str(),
    ));
    let slint_templates = snapshot
        .ui_templates
        .iter()
        .map(templates_ui::to_slint_template)
        .collect();
    bridge.set_templates(sync_rows(
        bridge.get_templates(),
        slint_templates,
        |left, right| left.id == right.id,
    ));
    bridge.set_selected_template_id(SharedString::from(snapshot.selected_template_id.as_str()));

    // 6. Active Object Editor state (`active_object`, `active_object_properties`, `active_object_blocks`)
    if let Some(card) = &snapshot.active_object_card {
        // Who can see this stays open while its own switches change, not across objects.
        let object_changed = bridge.get_active_object().id != card.id.as_str();
        if object_changed {
            bridge.set_active_shared_with_popover_open(false);
        }
        bridge.set_active_object(to_slint_card(card));
        bridge.set_active_object_is_type_template(snapshot.active_object_is_type_template);
        bridge.set_active_object_template_locked(snapshot.active_object_template_locked);
        if snapshot.active_object_is_type_template {
            bridge.set_template_editing_target_display(SharedString::from(card.type_name.as_str()));
            let title = card.title.as_str();
            let publish_sync = object_changed
                || (!bridge.get_template_publish_dialog_open()
                    && bridge.get_template_publish_name().as_str() != title);
            if publish_sync {
                bridge.set_template_publish_name(SharedString::from(title));
                let initial = title
                    .chars()
                    .next()
                    .map(|c| c.to_uppercase().collect::<String>())
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| "?".to_string());
                bridge.set_template_publish_avatar_initial(SharedString::from(initial.as_str()));
            }
        } else {
            bridge.set_template_share_open(false);
            bridge.set_template_publish_dialog_open(false);
            bridge.set_template_join_network_open(false);
        }
    }
    let slint_props = to_slint_properties(&snapshot.active_object_properties);
    bridge.set_active_object_hidden_properties(sync_rows(
        bridge.get_active_object_hidden_properties(),
        to_slint_properties(&snapshot.active_object_hidden_properties),
        |left, right| left.key == right.key,
    ));
    // SHL.RAL.270.001 — the sidebar's row keys and the type for Edit type.
    bridge.set_active_object_property_rows(SharedString::from(
        snapshot.active_object_property_rows.as_str(),
    ));
    bridge.set_active_object_type_id(SharedString::from(snapshot.active_object_type_id.as_str()));
    // ENG.VLT.320.220 — the type's Description switch (CNTRL-F-035).
    bridge.set_editor_description_visible(snapshot.active_object_description_visible);
    bridge.set_active_object_local_rows(SharedString::from(
        snapshot.active_object_local_rows.as_str(),
    ));
    // CVS.BLK.140.005 — the calendar's "today".
    let (year, month, day) = db_core::local_today_ymd();
    bridge.set_today_year(year);
    bridge.set_today_month(month as i32);
    bridge.set_today_day(day as i32);
    // CVS.BLK.140.002 — drives the task checkbox and the struck-through title.
    bridge.set_active_object_done(
        slint_props
            .iter()
            .any(|p| p.key == "done" && p.value == "true"),
    );
    bridge.set_active_object_properties(sync_rows(
        bridge.get_active_object_properties(),
        slint_props,
        |left, right| left.key == right.key,
    ));
    let slint_links: Vec<UiObjectCard> = snapshot
        .active_object_links
        .iter()
        .map(to_slint_card)
        .collect();
    bridge.set_active_object_links(sync_rows(
        bridge.get_active_object_links(),
        slint_links,
        |left, right| left.id == right.id,
    ));
    let slint_backlinks: Vec<UiObjectCard> = snapshot
        .active_object_backlinks
        .iter()
        .map(to_slint_card)
        .collect();
    bridge.set_active_object_backlinks(sync_rows(
        bridge.get_active_object_backlinks(),
        slint_backlinks,
        |left, right| left.id == right.id,
    ));
    let shared_with_rows: Vec<UiSharedWithPopoverRow> = snapshot
        .active_shared_with_rows
        .iter()
        .map(|r| UiSharedWithPopoverRow {
            grant_id: SharedString::from(r.grant_id.as_str()),
            grantee_key: SharedString::from(r.grantee_key.as_str()),
            label: SharedString::from(r.label.as_str()),
            kind: SharedString::from(r.kind.as_str()),
            via: SharedString::from(r.via.as_str()),
            private: SharedString::from(r.private.as_str()),
            on: r.on,
            switchable: r.switchable,
        })
        .collect();
    bridge.set_active_shared_with_rows(ModelRc::new(VecModel::from(shared_with_rows)));
    bridge.set_links_panel_digest(SharedString::from(snapshot.links_panel_digest.as_str()));
    // CVS.BLK.160.101 — Version history rows, newest first.
    let revisions: Vec<UiRevision> = snapshot
        .active_object_revisions
        .iter()
        .map(|r| UiRevision {
            id: SharedString::from(r.id.as_str()),
            day_label: SharedString::from(r.day_label.as_str()),
            time_label: SharedString::from(r.time_label.as_str()),
            summary: SharedString::from(r.summary.as_str()),
            current: r.current,
        })
        .collect();
    bridge.set_active_object_revisions(sync_rows(
        bridge.get_active_object_revisions(),
        revisions,
        |left, right| left.id == right.id,
    ));

    let slint_blocks: Vec<UiBlock> = snapshot
        .active_object_blocks
        .iter()
        .map(|b| UiBlock {
            id: SharedString::from(b.id.as_str()),
            index: b.index,
            block_type: SharedString::from(b.block_type.as_str()),
            text: SharedString::from(b.text.as_str()),
            checked: b.checked,
            meta: SharedString::from(b.meta.as_str()),
            depth: b.depth,
        })
        .collect();
    bridge.set_editor_description(SharedString::from(
        snapshot
            .active_object_properties
            .iter()
            .find(|p| p.key == "description")
            .map(|p| p.value.as_str())
            .unwrap_or(""),
    ));
    bridge.set_editor_header_position(SharedString::from(
        snapshot.active_object_header_position.as_str(),
    ));
    bridge.set_editor_properties_view(SharedString::from(
        snapshot.active_object_properties_view.as_str(),
    ));
    bridge.set_editor_full_width(snapshot.active_object_full_width);
    bridge.set_editor_find_hits(SharedString::from(snapshot.editor_find_hits.as_str()));
    bridge.set_editor_clipboard(SharedString::from(snapshot.editor_clipboard.as_str()));
    bridge.set_status_object_stats(SharedString::from(object_stats_label(
        &snapshot.active_object_blocks,
    )));
    bridge.set_active_object_blocks(sync_rows(
        bridge.get_active_object_blocks(),
        slint_blocks,
        |left, right| left.id == right.id,
    ));
    bridge.set_sprint18_prose(SharedString::from(snapshot.sprint18_prose.as_str()));
    bridge.set_sprint18_table(SharedString::from(snapshot.sprint18_table.as_str()));
    bridge.set_sprint18_links(SharedString::from(snapshot.sprint18_links.as_str()));
    bridge.set_sprint18_structure(SharedString::from(snapshot.sprint18_structure.as_str()));
    bridge.set_sprint18_mentions(SharedString::from(snapshot.sprint18_mentions.as_str()));
    let object_icon = snapshot
        .active_object_properties
        .iter()
        .find(|prop| prop.key == "icon")
        .map(|prop| prop.value.as_str())
        .filter(|token| !token.is_empty())
        .unwrap_or("star");
    bridge.set_active_object_icon(SharedString::from(object_icon));
    let icon_color = snapshot
        .active_object_properties
        .iter()
        .find(|prop| prop.key == "icon_color")
        .map(|prop| prop.value.as_str())
        .unwrap_or("");
    bridge.set_active_object_icon_color(SharedString::from(icon_color));
    let chrome = window.global::<Sprint15Chrome>();
    let next_object_id = snapshot
        .active_object_card
        .as_ref()
        .map(|card| card.id.as_str())
        .unwrap_or("");
    chrome.set_open(object_chrome_open_after(
        chrome.get_open(),
        &prev_view_mode,
        &prev_object_id,
        snapshot.active_view_mode_str.as_str(),
        next_object_id,
    ));

    // 7. Viewport Router & TopBar Breadcrumbs
    bridge.set_active_view_mode(SharedString::from(snapshot.active_view_mode_str.as_str()));
    bridge.set_active_view_tab(SharedString::from(snapshot.active_view_tab.as_str()));
    bridge.set_status_filter(SharedString::from(snapshot.status_filter.as_str()));
    bridge.set_sort_descending(snapshot.sort_descending);
    bridge.set_group_by(SharedString::from(snapshot.group_by.as_str()));
    bridge.set_saved_view_name(SharedString::from(snapshot.saved_view_name.as_str()));
    bridge.set_saved_view_count(snapshot.saved_view_count);
    bridge.set_gallery_thumb_cid(SharedString::from(snapshot.gallery_thumb_cid.as_str()));
    bridge.set_gallery_thumb_bytes(snapshot.gallery_thumb_bytes);
    bridge.set_clock_minute_24h(snapshot.clock_minute_24h);

    let trail = topbar::breadcrumb_trail(
        snapshot
            .top_bar
            .breadcrumbs
            .iter()
            .map(|b| b.label.as_str()),
    );
    topbar::set_breadcrumb(&bridge, &trail);

    let (sync_str, sync_tone) = sync_status_from_health(&snapshot.top_bar.sync_health);
    bridge.set_sync_status_label(SharedString::from(sync_str));
    bridge.set_sync_tone(SharedString::from(sync_tone));

    bridge.set_s19_sidebar_mode(SharedString::from(snapshot.sprint19_mode.as_str()));
    bridge.set_s19_bentos(sync_rows(
        bridge.get_s19_bentos(),
        snapshot.sprint19_bentos.iter().map(to_slint_link).collect(),
        |left, right| left.id == right.id,
    ));
    bridge.set_s19_opened(SharedString::from(snapshot.sprint19_opened.as_str()));
    bridge.set_s19_favorites(sync_rows(
        bridge.get_s19_favorites(),
        snapshot
            .sprint19_favorites
            .iter()
            .map(to_slint_link)
            .collect(),
        |left, right| left.id == right.id,
    ));
    bridge.set_s19_favorites_value(SharedString::from(
        snapshot.sprint19_favorites_value.as_str(),
    ));
    bridge.set_s19_conversation_id(SharedString::from(
        snapshot.sprint19_conversation_id.as_str(),
    ));
    bridge.set_s19_conversation_open(snapshot.sprint19_conversation_open);
    bridge.set_s19_messages(sync_rows(
        bridge.get_s19_messages(),
        snapshot
            .sprint19_messages
            .iter()
            .map(to_slint_link)
            .collect(),
        |left, right| left.id == right.id,
    ));
    bridge.set_s19_messages_value(SharedString::from(
        snapshot.sprint19_messages_value.as_str(),
    ));
    bridge.set_s19_unread(snapshot.sprint19_unread);
    bridge.set_s19_bundle_value(SharedString::from(snapshot.sprint19_bundle_value.as_str()));
    bridge.set_s19_bundle_installed(snapshot.sprint19_bundle_installed);
    bridge.set_s24_file_list(SharedString::from(snapshot.sprint24_file_list.as_str()));
    bridge.set_s24_files(sync_rows(
        bridge.get_s24_files(),
        snapshot.sprint24_files.iter().map(to_slint_link).collect(),
        |left, right| left.id == right.id,
    ));
    bridge.set_s24_attach(SharedString::from(snapshot.sprint24_attach.as_str()));
    bridge.set_s24_graph(SharedString::from(snapshot.sprint24_graph.as_str()));
    views_ui::publish_views_session(window, &snapshot.views_session);
    record_topbar_navigation(window);
    sidebar_ui::publish_sidebar_session(window, snapshot);
    templates_ui::publish_templates_session(window, snapshot);
    object_chrome_ui::bind_chrome_and_templates(window, &snapshot.object_chrome);
    plugin_ui::sync_space_sections(
        window,
        plugins::runtime().host(),
        snapshot.sidebar.active_space_id.as_str(),
    );
}

/// SHL.ONB.010.201 — connects every part of the main window to an open vault: the
/// backend actor and snapshot pump, schema, settings, import/export, local API
/// settings and the tools dock. Used at launch for an existing vault and right
/// after first-run create/restore, so a new vault works without a restart.
///
/// Must run on the Slint UI thread inside a Tokio runtime context.
pub fn wire_live_vault(
    window: &CentralShell,
    vault: std::sync::Arc<std::sync::Mutex<VaultManager>>,
) {
    // The backend actor needs a Tokio runtime. The app always has one (`#[tokio::main]`);
    // a screen-only harness without one gets the Settings wiring it had before.
    if tokio::runtime::Handle::try_current().is_err() {
        wire_settings_ui(window, vault);
        return;
    }
    let (ui_handle, backend_handle) = ui_bridge::create_ui_bridge_channels(1024);
    let initial_snapshot = spawn_backend_bridge_actor(vault.clone(), backend_handle);
    bind_snapshot_to_slint(window, &initial_snapshot);
    wire_ui_callbacks_to_bridge(window, ui_handle);
    dashboard::wire_dashboard(window, vault.clone());
    wire_schema_ui(window, vault.clone());
    wire_settings_ui(window, vault.clone());
    wire_import_export_shell(window, vault.clone());
    wire_settings_api_shell(window, vault.clone());
    wire_settings_privacy_shell(window, vault.clone());
    // SHL.TOP.120.101 / 120.201: top bar search and Ctrl+K run full-text search.
    wire_marketplace_packs(window, vault.clone());
    // ENG.EXH.010.201.COR: plugins read and write this vault through `ShellHost`.
    plugins::runtime().connect_vault(vault.clone());
    // EXT.MKT.213 / EXT.MKT.214: Plugins and Tools tabs list the registry (split by category).
    marketplace_plugins::wire_marketplace_plugins(window, plugins::runtime());
    marketplace_tools::wire_marketplace_tools(window, plugins::runtime());
    plugin_ui::wire_plugin_ui(window, plugins::runtime());
    // EXT.MGR.010.001: the extension hub lists what is installed.
    extension_hub::wire_extension_hub(window, plugins::runtime());
    plugin_ui::migrate_legacy_ai_pref(plugins::runtime(), &vault.lock().expect("vault"));
    wire_topbar_search(vault);
    wire_tol_tools(window);
}

type SaveWorker = (
    tokio::sync::oneshot::Sender<()>,
    tokio::task::JoinHandle<()>,
);

fn save_workers() -> &'static std::sync::Mutex<Vec<SaveWorker>> {
    static WORKERS: std::sync::OnceLock<std::sync::Mutex<Vec<SaveWorker>>> =
        std::sync::OnceLock::new();
    WORKERS.get_or_init(Default::default)
}

/// CVS.BLK.210.301 — call after the window closes: saves every edit still queued,
/// so quitting right after typing loses nothing.
pub async fn flush_pending_edits() {
    let workers: Vec<SaveWorker> =
        std::mem::take(&mut *save_workers().lock().expect("save workers"));
    for (stop, worker) in workers {
        let _ = stop.send(());
        if tokio::time::timeout(std::time::Duration::from_secs(30), worker)
            .await
            .is_err()
        {
            tracing::warn!("gave up waiting for queued edits to save");
        }
    }
}

/// Typing queues one save per keystroke, each holding the block's whole text, so
/// only the last of a run for the same block needs writing.
fn drop_superseded_text_edits(queue: &mut std::collections::VecDeque<UiIntent>) {
    while queue.len() > 1
        && matches!(
            (&queue[0], &queue[1]),
            (
                UiIntent::UpdateBlockText { object_id: a_obj, block_id: a_block, .. },
                UiIntent::UpdateBlockText { object_id: b_obj, block_id: b_block, .. },
            ) if a_obj == b_obj && a_block == b_block
        )
    {
        queue.pop_front();
    }
}

async fn run_save_worker(
    vault: std::sync::Arc<std::sync::Mutex<VaultManager>>,
    mut backend_handle: BackendBridgeHandle,
    mut active_snapshot: UiViewportSnapshot,
    mut stop_rx: tokio::sync::oneshot::Receiver<()>,
) {
    let mut queue = std::collections::VecDeque::new();
    let mut stopping = false;
    loop {
        if queue.is_empty() {
            if stopping {
                match backend_handle.intent_rx.try_recv() {
                    Ok(intent) => queue.push_back(intent),
                    Err(_) => break,
                }
            } else {
                tokio::select! {
                    biased;
                    _ = &mut stop_rx => {
                        stopping = true;
                        backend_handle.intent_rx.close();
                        continue;
                    }
                    intent = backend_handle.intent_rx.recv() => match intent {
                        Some(intent) => queue.push_back(intent),
                        None => break,
                    },
                }
            }
        }
        while let Ok(intent) = backend_handle.intent_rx.try_recv() {
            queue.push_back(intent);
        }
        drop_superseded_text_edits(&mut queue);
        let Some(intent) = queue.pop_front() else {
            continue;
        };
        {
            let mut vault = vault.lock().expect("vault");
            active_snapshot.apply_intent_with_vault(&mut vault, &intent);
        }
        // A closed window stops reading snapshots; keep saving regardless.
        if stopping {
            let _ = backend_handle.snapshot_tx.try_send(active_snapshot.clone());
        } else {
            let _ = backend_handle
                .snapshot_tx
                .send(active_snapshot.clone())
                .await;
        }
    }
}

/// Spawns the live SQLite WAL + Automerge `VaultManager` actor and returns the initial clean `UiViewportSnapshot`.
pub fn spawn_backend_bridge_actor(
    vault: std::sync::Arc<std::sync::Mutex<VaultManager>>,
    mut backend_handle: BackendBridgeHandle,
) -> UiViewportSnapshot {
    let initial_snapshot = {
        let vault = vault.lock().expect("vault");
        UiViewportSnapshot::from_vault(&vault, "space-personal-vault")
    };
    let (stop_tx, stop_rx) = tokio::sync::oneshot::channel();
    let worker = tokio::spawn(run_save_worker(
        vault,
        backend_handle,
        initial_snapshot.clone(),
        stop_rx,
    ));
    save_workers()
        .lock()
        .expect("save workers")
        .push((stop_tx, worker));

    initial_snapshot
}

pub fn wire_ui_callbacks_to_bridge(window: &CentralShell, ui_handle: UiBridgeHandle) {
    install_topbar(window, Some(ui_handle.intent_tx.clone()));
    let bridge = window.global::<CentralUiBridge>();

    // Step 3: Space Switcher, "+ New Space", Object Types, "+ New Type", "+ New Object"
    let tx = ui_handle.intent_tx.clone();
    bridge.on_select_space(move |space_id| {
        let _ = tx.try_send(UiIntent::SwitchSpace {
            space_id: space_id.to_string(),
        });
    });

    bridge.on_space_initial(|name| space_initial(name.as_str()).into());

    let tx = ui_handle.intent_tx.clone();
    bridge.on_create_space(move |name, is_private| {
        let _ = tx.try_send(UiIntent::CreateSpace {
            name: name.to_string(),
            is_private,
        });
    });

    let tx = ui_handle.intent_tx.clone();
    bridge.on_filter_spaces(move |query| {
        let _ = tx.try_send(UiIntent::FilterDock {
            query: query.to_string(),
        });
    });

    let tx = ui_handle.intent_tx.clone();
    bridge.on_select_type_set(move |type_key| {
        let _ = tx.try_send(UiIntent::SelectTypeSet {
            type_key: type_key.to_string(),
        });
    });

    let tx = ui_handle.intent_tx.clone();
    bridge.on_create_custom_type(move |name, default_props_csv| {
        let _ = tx.try_send(UiIntent::CreateCustomType {
            name: name.to_string(),
            default_properties_csv: default_props_csv.to_string(),
        });
    });

    let tx = ui_handle.intent_tx.clone();
    bridge.on_create_object(move |type_key, title, initial_status| {
        let status_opt = if initial_status.trim().is_empty() {
            None
        } else {
            Some(initial_status.to_string())
        };
        let _ = tx.try_send(UiIntent::CreateObject {
            type_key: type_key.to_string(),
            title: title.to_string(),
            initial_status: status_opt,
        });
    });

    let tx = ui_handle.intent_tx.clone();
    bridge.on_open_object(move |obj_id| {
        let _ = tx.try_send(UiIntent::OpenObject {
            object_id: obj_id.to_string(),
        });
    });

    let tx = ui_handle.intent_tx.clone();
    bridge.on_open_schema_page(move |object_id| {
        let _ = tx.try_send(UiIntent::OpenSchemaPage {
            object_id: object_id.to_string(),
        });
    });

    let tx = ui_handle.intent_tx.clone();
    bridge.on_delete_object(move |obj_id| {
        let _ = tx.try_send(UiIntent::DeleteObject {
            object_id: obj_id.to_string(),
        });
    });

    let tx = ui_handle.intent_tx.clone();
    bridge.on_create_select_option(move |obj_id, prop_key, name, is_public| {
        let _ = tx.try_send(UiIntent::CreateSelectOption {
            object_id: obj_id.to_string(),
            prop_key: prop_key.to_string(),
            name: name.to_string(),
            is_public,
        });
    });

    let tx = ui_handle.intent_tx.clone();
    bridge.on_restore_object_revision(move |obj_id, revision_id| {
        let _ = tx.try_send(UiIntent::RestoreObjectRevision {
            object_id: obj_id.to_string(),
            revision_id: revision_id.to_string(),
        });
    });

    // Step 4: Object Editor (Title, Type Change, Properties, Public/Private Lock/Globe, Block Canvas)
    let tx = ui_handle.intent_tx.clone();
    bridge.on_update_object_title(move |obj_id, new_title| {
        let _ = tx.try_send(UiIntent::UpdateObjectTitle {
            object_id: obj_id.to_string(),
            new_title: new_title.to_string(),
        });
    });

    let tx = ui_handle.intent_tx.clone();
    bridge.on_change_object_type(move |obj_id, new_type_key| {
        let _ = tx.try_send(UiIntent::ChangeObjectType {
            object_id: obj_id.to_string(),
            new_type_key: new_type_key.to_string(),
        });
    });

    let tx = ui_handle.intent_tx.clone();
    bridge.on_update_object_property(move |obj_id, prop_key, prop_type, value, is_public| {
        let _ = tx.try_send(UiIntent::UpdateObjectProperty {
            object_id: obj_id.to_string(),
            prop_key: prop_key.to_string(),
            prop_type: prop_type.to_string(),
            value: value.to_string(),
            is_public,
        });
    });

    let tx = ui_handle.intent_tx.clone();
    bridge.on_toggle_property_visibility(move |obj_id, prop_key| {
        let _ = tx.try_send(UiIntent::TogglePropertyVisibility {
            object_id: obj_id.to_string(),
            prop_key: prop_key.to_string(),
        });
    });

    let tx = ui_handle.intent_tx.clone();
    let weak_inspector = window.as_weak();
    bridge.on_toggle_shared_with_row(move |grant_id| {
        let Some(win) = weak_inspector.upgrade() else {
            return;
        };
        let obj_id = win
            .global::<CentralUiBridge>()
            .get_active_object()
            .id
            .to_string();
        let _ = tx.try_send(UiIntent::ToggleSharedWithGrant {
            object_id: obj_id,
            grant_id: grant_id.to_string(),
        });
    });

    bridge.on_open_privacy_for_object(|| {
        // Handled in Slint: opens Settings › Privacy & sharing on the Table tab.
    });

    bridge.on_move_shared_person(|_| {
        // Person rows: move to a private Space (#159 tech debt — no flow yet).
    });

    let tx = ui_handle.intent_tx.clone();
    bridge.on_move_property_to_type(move |obj_id, prop_key| {
        let _ = tx.try_send(UiIntent::MovePropertyToType {
            object_id: obj_id.to_string(),
            prop_key: prop_key.to_string(),
        });
    });

    let tx = ui_handle.intent_tx.clone();
    bridge.on_add_property_to_object(
        move |obj_id, prop_name, prop_type, value, is_public, save_to_schema| {
            let _ = tx.try_send(UiIntent::AddPropertyToObject {
                object_id: obj_id.to_string(),
                prop_name: prop_name.to_string(),
                prop_type: prop_type.to_string(),
                initial_value: value.to_string(),
                is_public,
                save_to_type_schema: save_to_schema,
            });
        },
    );

    let tx = ui_handle.intent_tx.clone();
    bridge.on_update_block_text(move |obj_id, block_id, new_text| {
        let _ = tx.try_send(UiIntent::UpdateBlockText {
            object_id: obj_id.to_string(),
            block_id: block_id.to_string(),
            new_text: new_text.to_string(),
        });
    });

    let weak_for_editor = window.as_weak();
    let tx = ui_handle.intent_tx.clone();
    bridge.on_slash_rows_for(|query| {
        let rows: Vec<SlashMenuRow> = editor_ui::slash_menu_rows(&query)
            .into_iter()
            .map(|(kind, label, divider)| SlashMenuRow {
                kind: kind.into(),
                label: label.into(),
                divider,
            })
            .collect();
        slint::ModelRc::from(std::rc::Rc::new(slint::VecModel::from(rows)))
    });

    bridge.on_editor_intent(move |action, arg1, arg2, arg3| {
        let Some(win) = weak_for_editor.upgrade() else {
            return;
        };
        let bridge = win.global::<CentralUiBridge>();
        let obj_id = bridge.get_active_object().id.to_string();
        if action == "slash-filter" {
            bridge.set_slash_menu_open(true);
            bridge.set_slash_query(arg1.clone());
            return;
        }
        if action == "description" {
            let _ = tx.try_send(UiIntent::UpdateObjectProperty {
                object_id: if arg1.is_empty() {
                    obj_id
                } else {
                    arg1.to_string()
                },
                prop_key: "description".to_string(),
                prop_type: "text".to_string(),
                value: arg2.to_string(),
                is_public: true,
            });
            return;
        }
        // Sprint 52 — empty media path opens the desktop portal picker.
        let mut arg2 = arg2.to_string();
        if action.as_str() == "insert-media" && arg2.is_empty() {
            if let Some(path) = pick_file_via_portal() {
                arg2 = path.display().to_string();
            } else {
                return;
            }
        }
        if let Some(intent) = editor_ui::editor_intent_from_ui(
            &obj_id,
            action.as_str(),
            arg1.as_str(),
            arg2.as_str(),
            arg3.as_str(),
        ) {
            let _ = tx.try_send(intent);
        }
    });

    let weak_for_split = window.as_weak();
    let tx = ui_handle.intent_tx.clone();
    bridge.on_split_or_insert_block(move |after_block_id| {
        if let Some(win) = weak_for_split.upgrade() {
            let obj_id = win
                .global::<CentralUiBridge>()
                .get_active_object()
                .id
                .to_string();
            let _ = tx.try_send(UiIntent::SplitOrInsertBlock {
                object_id: obj_id,
                after_block_id: after_block_id.to_string(),
            });
        }
    });

    let weak_for_del_blk = window.as_weak();
    let tx = ui_handle.intent_tx.clone();
    bridge.on_delete_block(move |block_id| {
        if let Some(win) = weak_for_del_blk.upgrade() {
            let obj_id = win
                .global::<CentralUiBridge>()
                .get_active_object()
                .id
                .to_string();
            let _ = tx.try_send(UiIntent::DeleteBlock {
                object_id: obj_id,
                block_id: block_id.to_string(),
            });
        }
    });

    let weak_for_todo = window.as_weak();
    let tx = ui_handle.intent_tx.clone();
    bridge.on_toggle_block_todo(move |block_id| {
        if let Some(win) = weak_for_todo.upgrade() {
            let obj_id = win
                .global::<CentralUiBridge>()
                .get_active_object()
                .id
                .to_string();
            let _ = tx.try_send(UiIntent::ToggleBlockTodo {
                object_id: obj_id,
                block_id: block_id.to_string(),
            });
        }
    });

    let weak_for_btype = window.as_weak();
    let tx = ui_handle.intent_tx.clone();
    bridge.on_set_block_type(move |block_id, new_type| {
        if let Some(win) = weak_for_btype.upgrade() {
            let obj_id = win
                .global::<CentralUiBridge>()
                .get_active_object()
                .id
                .to_string();
            let _ = tx.try_send(UiIntent::SetBlockType {
                object_id: obj_id,
                block_id: block_id.to_string(),
                block_type: new_type.to_string(),
            });
        }
    });

    let weak_for_reorder = window.as_weak();
    let tx = ui_handle.intent_tx.clone();
    bridge.on_reorder_block(move |from_idx, to_idx| {
        if from_idx >= 0 && to_idx >= 0 {
            if let Some(win) = weak_for_reorder.upgrade() {
                let obj_id = win
                    .global::<CentralUiBridge>()
                    .get_active_object()
                    .id
                    .to_string();
                let _ = tx.try_send(UiIntent::ReorderBlock {
                    object_id: obj_id,
                    from_index: from_idx as usize,
                    to_index: to_idx as usize,
                });
            }
        }
    });

    let weak_for_s18_toggle = window.as_weak();
    let tx = ui_handle.intent_tx.clone();
    bridge.on_sprint18_toggle(move |block_id| {
        if let Some(win) = weak_for_s18_toggle.upgrade() {
            let obj_id = win
                .global::<CentralUiBridge>()
                .get_active_object()
                .id
                .to_string();
            let _ = tx.try_send(UiIntent::Sprint18Edit {
                object_id: obj_id,
                block_id: block_id.to_string(),
                action: "toggle".to_string(),
                arg: String::new(),
            });
        }
    });

    let weak_for_s18_link = window.as_weak();
    let tx = ui_handle.intent_tx.clone();
    bridge.on_sprint18_link_style(move |block_id, style| {
        if let Some(win) = weak_for_s18_link.upgrade() {
            let obj_id = win
                .global::<CentralUiBridge>()
                .get_active_object()
                .id
                .to_string();
            let _ = tx.try_send(UiIntent::Sprint18Edit {
                object_id: obj_id,
                block_id: block_id.to_string(),
                action: "link-style".to_string(),
                arg: style.to_string(),
            });
        }
    });

    let weak_for_s18_cell = window.as_weak();
    let tx = ui_handle.intent_tx.clone();
    bridge.on_sprint18_edit_cell(move |block_id, row, col, text| {
        if let Some(win) = weak_for_s18_cell.upgrade() {
            let obj_id = win
                .global::<CentralUiBridge>()
                .get_active_object()
                .id
                .to_string();
            let _ = tx.try_send(UiIntent::Sprint18Edit {
                object_id: obj_id,
                block_id: block_id.to_string(),
                action: "table-cell".to_string(),
                arg: format!("{row}\t{col}\t{text}"),
            });
        }
    });

    let weak_for_s18_mentions = window.as_weak();
    let tx = ui_handle.intent_tx.clone();
    bridge.on_sprint18_refresh_mentions(move || {
        if let Some(win) = weak_for_s18_mentions.upgrade() {
            let obj_id = win
                .global::<CentralUiBridge>()
                .get_active_object()
                .id
                .to_string();
            let _ = tx.try_send(UiIntent::Sprint18Edit {
                object_id: obj_id,
                block_id: String::new(),
                action: "refresh-mentions".to_string(),
                arg: String::new(),
            });
        }
    });

    let weak_for_merge = window.as_weak();
    let tx = ui_handle.intent_tx.clone();
    bridge.on_merge_with_previous_block(move |block_index| {
        if block_index > 0 {
            if let Some(win) = weak_for_merge.upgrade() {
                let obj_id = win
                    .global::<CentralUiBridge>()
                    .get_active_object()
                    .id
                    .to_string();
                let _ = tx.try_send(UiIntent::MergeEditorBlock {
                    note_id: obj_id,
                    block_index: block_index as usize,
                });
            }
        }
    });

    // Step 5: Dynamic Query Views (View Tabs, Filters, Kanban Status Move, RadialClock TimeBlock, ShareGrants)
    let tx = ui_handle.intent_tx.clone();
    bridge.on_set_view_tab(move |view_tab| {
        let _ = tx.try_send(UiIntent::SetViewTab {
            view_tab: view_tab.to_string(),
        });
    });

    let tx = ui_handle.intent_tx.clone();
    bridge.on_set_view_filter(move |status_filter, sort_descending| {
        let _ = tx.try_send(UiIntent::SetViewFilter {
            status_filter: status_filter.to_string(),
            sort_descending,
        });
    });

    let tx = ui_handle.intent_tx.clone();
    bridge.on_set_group_by(move |group_by| {
        let _ = tx.try_send(UiIntent::SetGroupBy {
            group_by: group_by.to_string(),
        });
    });

    let tx = ui_handle.intent_tx.clone();
    bridge.on_create_saved_view(move || {
        let _ = tx.try_send(UiIntent::CreateSavedView);
    });

    let tx = ui_handle.intent_tx.clone();
    bridge.on_move_card_status(move |obj_id, new_status| {
        let _ = tx.try_send(UiIntent::MoveCardStatus {
            object_id: obj_id.to_string(),
            new_status: new_status.to_string(),
        });
    });

    let tx = ui_handle.intent_tx.clone();
    bridge.on_adjust_time_block(move |obj_id, start_minute_24h, duration_minutes| {
        let _ = tx.try_send(UiIntent::AdjustTimeBlock {
            object_id: obj_id.to_string(),
            start_minute_24h,
            duration_minutes,
        });
    });

    let tx = ui_handle.intent_tx.clone();
    bridge.on_share_object_to_space(move |obj_id, target_space| {
        let _ = tx.try_send(UiIntent::CreateShareGrant {
            object_id: obj_id.to_string(),
            target_space: target_space.to_string(),
        });
    });

    let tx = ui_handle.intent_tx.clone();
    bridge.on_revoke_share_grant(move |grant_id| {
        let _ = tx.try_send(UiIntent::RevokeShareGrant {
            grant_id: grant_id.to_string(),
        });
    });

    let tx = ui_handle.intent_tx.clone();
    window.global::<ShlBnt>().on_commit_capture(move |note| {
        let _ = tx.try_send(UiIntent::CreateObject {
            type_key: "note".to_string(),
            title: note.to_string(),
            initial_status: None,
        });
    });

    let tx = ui_handle.intent_tx.clone();
    bridge.on_open_space_overview(move || {
        let _ = tx.try_send(UiIntent::OpenSpaceOverview);
    });

    let tx = ui_handle.intent_tx.clone();
    bridge.on_open_saved_view(move |view_id| {
        let _ = tx.try_send(UiIntent::OpenView {
            view_id: view_id.to_string(),
        });
    });

    let tx = ui_handle.intent_tx.clone();
    bridge.on_open_tool(move |tool_id| {
        let _ = tx.try_send(UiIntent::OpenToolShortcut {
            tool_id: tool_id.to_string(),
        });
    });

    let tx = ui_handle.intent_tx.clone();
    bridge.on_toggle_favorite(move |object_id| {
        let _ = tx.try_send(UiIntent::ToggleFavorite {
            object_id: object_id.to_string(),
        });
    });

    let tx = ui_handle.intent_tx.clone();
    bridge.on_restore_from_bin(move |object_id| {
        let _ = tx.try_send(UiIntent::RestoreObjectFromBin {
            object_id: object_id.to_string(),
        });
    });

    let tx = ui_handle.intent_tx.clone();
    bridge.on_purge_from_bin(move |object_id| {
        let _ = tx.try_send(UiIntent::PurgeObjectFromBin {
            object_id: object_id.to_string(),
        });
    });

    let tx = ui_handle.intent_tx.clone();
    bridge.on_save_type_schema(move |type_key, prop_name, prop_format| {
        let _ = tx.try_send(UiIntent::SaveTypeSchema {
            type_key: type_key.to_string(),
            property_name: prop_name.to_string(),
            property_format: prop_format.to_string(),
        });
    });

    let tx = ui_handle.intent_tx.clone();
    bridge.on_save_template(move |name, target_type, block_lines| {
        let _ = tx.try_send(UiIntent::SaveTemplate {
            name: name.to_string(),
            target_type_key: target_type.to_string(),
            block_lines: block_lines.to_string(),
        });
    });

    let tx = ui_handle.intent_tx.clone();
    bridge.on_apply_template(move |template_id| {
        let _ = tx.try_send(UiIntent::ApplyTemplate {
            template_id: template_id.to_string(),
        });
    });

    let tx = ui_handle.intent_tx.clone();
    bridge.on_select_template(move |template_id| {
        let _ = tx.try_send(UiIntent::SelectTemplate {
            template_id: template_id.to_string(),
        });
    });

    let tx = ui_handle.intent_tx.clone();
    bridge.on_set_sidebar_mode(move |mode| {
        let _ = tx.try_send(UiIntent::SetSidebarViewMode {
            mode: mode.to_string(),
        });
    });

    let tx = ui_handle.intent_tx.clone();
    bridge.on_open_sidebar_bento(move |bento_id| {
        let _ = tx.try_send(UiIntent::OpenSidebarBento {
            bento_id: bento_id.to_string(),
        });
    });

    let tx = ui_handle.intent_tx.clone();
    bridge.on_open_space_conversation(move || {
        let _ = tx.try_send(UiIntent::OpenSpaceConversation);
    });

    let tx = ui_handle.intent_tx.clone();
    bridge.on_mark_conversation_read(move || {
        let _ = tx.try_send(UiIntent::MarkConversationRead);
    });

    let tx = ui_handle.intent_tx.clone();
    bridge.on_install_type_bundle(move |bundle_id| {
        let _ = tx.try_send(UiIntent::InstallTypeBundle {
            bundle_id: bundle_id.to_string(),
        });
    });

    let tx = ui_handle.intent_tx.clone();
    bridge.on_sprint24_paste(move || {
        let _ = tx.try_send(UiIntent::AttachOfflinePaste);
    });

    let tx = ui_handle.intent_tx.clone();
    bridge.on_sprint24_drop(move || {
        let _ = tx.try_send(UiIntent::AttachOfflineDrag);
    });

    let tx = ui_handle.intent_tx.clone();
    bridge.on_sprint24_raise_budget(move || {
        let _ = tx.try_send(UiIntent::RaiseFileBudget);
    });

    let tx = ui_handle.intent_tx.clone();
    bridge.on_sprint24_retry_limited(move || {
        let _ = tx.try_send(UiIntent::RetryLimitedFile);
    });

    let tx = ui_handle.intent_tx.clone();
    bridge.on_sprint24_export_graph(move || {
        let _ = tx.try_send(UiIntent::ExportLinkGraph);
    });

    let tx = ui_handle.intent_tx.clone();
    bridge.on_reset_vault(move || {
        let _ = tx.try_send(UiIntent::ResetVault);
    });
    object_chrome_ui::wire_object_chrome_ui(window, ui_handle.intent_tx.clone());
    templates_ui::wire_templates_ui(window, ui_handle.intent_tx.clone());
    template_marketplace_ui::wire_template_marketplace_ui(window, ui_handle.intent_tx.clone());
    {
        let tx = ui_handle.intent_tx.clone();
        let weak = window.as_weak();
        bridge.on_template_banner_lock_toggled(move |locked| {
            let Some(win) = weak.upgrade() else { return };
            let template_id = win
                .global::<CentralUiBridge>()
                .get_active_object()
                .id
                .to_string();
            if template_id.is_empty() {
                return;
            }
            let _ = tx.try_send(UiIntent::Template(TemplateIntent::Lock {
                template_id,
                locked,
            }));
        });
    }
    {
        let tx = ui_handle.intent_tx.clone();
        let weak = window.as_weak();
        bridge.on_template_banner_set_default(move || {
            let Some(win) = weak.upgrade() else { return };
            let shell = win.global::<CentralUiBridge>();
            let type_id = shell.get_active_object_type_id().to_string();
            let template_id = shell.get_active_object().id.to_string();
            if type_id.is_empty() || template_id.is_empty() {
                return;
            }
            let _ = tx.try_send(UiIntent::Template(TemplateIntent::SetDefault {
                type_id,
                template_id: Some(template_id),
            }));
        });
    }
    {
        let weak = window.as_weak();
        bridge.on_template_banner_done(move || {
            let Some(win) = weak.upgrade() else { return };
            let shell = win.global::<CentralUiBridge>();
            let type_id = shell.get_active_object_type_id().to_string();
            shell.set_template_share_open(false);
            if !type_id.is_empty() {
                shell.invoke_open_object(SharedString::from(type_id.as_str()));
            }
        });
    }
    views_ui::wire_views_ui(window, ui_handle.intent_tx.clone());
    sidebar_ui::wire_sidebar_ui(window, ui_handle.intent_tx.clone());

    // Pump updated snapshots from the VaultManager actor back into the Slint UI event loop
    let mut snapshot_rx = ui_handle.snapshot_rx;
    let weak_window = window.as_weak();
    tokio::spawn(async move {
        while let Some(updated_snapshot) = snapshot_rx.recv().await {
            let weak_clone = weak_window.clone();
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(win) = weak_clone.upgrade() {
                    // SHL.SET.250.304 — every snapshot answers something the user did
                    // (a click, an edit, a keystroke), so it resets the auto-lock clock.
                    settings_ui::note_user_activity(&win);
                    bind_snapshot_to_slint(&win, &updated_snapshot);
                }
            });
        }
    });
}

/// First letter or digit of a space name, upper-cased, for the space's tile.
pub fn space_initial(name: &str) -> String {
    name.chars()
        .find(|ch| ch.is_alphanumeric())
        .map(|ch| ch.to_uppercase().collect())
        .unwrap_or_default()
}

/// Status bar label and tone for `SHL.TOP.020.001` from the snapshot contract.
pub(crate) fn sync_status_from_health(health: &SyncHealthState) -> (String, &'static str) {
    match health {
        SyncHealthState::OfflineLocal => ("Offline Local Vault".to_string(), "offline"),
        SyncHealthState::SyncingPeers { connected_peers: 0 } => {
            ("Offline Local Vault".to_string(), "offline")
        }
        SyncHealthState::SyncingPeers { connected_peers: 1 } => {
            ("Syncing · 1 Peer".to_string(), "syncing")
        }
        SyncHealthState::SyncingPeers { connected_peers } => {
            (format!("Syncing · {connected_peers} Peers"), "syncing")
        }
        SyncHealthState::SyncedUpToDate { connected_peers: 0 } => {
            ("Offline Local Vault".to_string(), "offline")
        }
        SyncHealthState::SyncedUpToDate { connected_peers: 1 } => {
            ("Iroh QUIC · 1 Peer".to_string(), "synced")
        }
        SyncHealthState::SyncedUpToDate { connected_peers } => {
            (format!("Iroh QUIC · {connected_peers} Peers"), "synced")
        }
        SyncHealthState::ConflictAttentionRequired { conflict_count } => {
            (format!("Conflicts ({conflict_count})"), "conflict")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;
    use ui_bridge::create_ui_bridge_channels;

    /// Dewey: `SHL.TOP.020.001` — a new vault must not show a fake connected peer.
    #[test]
    fn cntrl_b_016_new_vault_sync_label_is_offline_without_peers() {
        use db_core::VaultManager;
        use ui_bridge::UiViewportSnapshot;

        let dir = tempdir().unwrap();
        let vault = VaultManager::init_or_load(dir.path()).unwrap();
        let snapshot = UiViewportSnapshot::from_vault(&vault, "space-personal-vault");
        let (label, tone) = sync_status_from_health(&snapshot.top_bar.sync_health);
        assert_eq!(tone, "offline");
        assert!(!label.contains("Peer"), "label was {label:?}");
    }

    #[test]
    fn cntrl_b_016_sync_label_pluralizes_peer_count() {
        let (label, tone) =
            sync_status_from_health(&SyncHealthState::SyncedUpToDate { connected_peers: 2 });
        assert_eq!(tone, "synced");
        assert_eq!(label, "Iroh QUIC · 2 Peers");
    }

    /// Dewey: `CVS.BLK.210.301` — one Enter adds exactly one block, and text typed
    /// into the new block is saved and survives reopening the vault.
    #[test]
    fn regression_one_enter_one_block_text_survives_reload() {
        use ui_bridge::{UiIntent, UiViewportSnapshot};
        let dir = tempdir().unwrap();
        let object_id;
        {
            let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
            let mut snapshot = UiViewportSnapshot::from_vault(&vault, "space-personal-vault");
            snapshot.apply_intent_with_vault(
                &mut vault,
                &UiIntent::CreateObject {
                    type_key: "note".to_string(),
                    title: "Enter once".to_string(),
                    initial_status: None,
                },
            );
            object_id = snapshot.active_object_card.as_ref().unwrap().id.clone();
            let first_id = snapshot.active_object_blocks[0].id.clone();
            let before = snapshot.active_object_blocks.len();
            snapshot.apply_intent_with_vault(
                &mut vault,
                &UiIntent::UpdateBlockText {
                    object_id: object_id.clone(),
                    block_id: first_id.clone(),
                    new_text: "Hello".to_string(),
                },
            );
            // Exactly what the editor sends for one Enter at the end of "Hello".
            let enter = editor_ui::editor_intent_from_ui(&object_id, "enter", &first_id, "5", "")
                .expect("enter intent");
            snapshot.apply_intent_with_vault(&mut vault, &enter);
            assert_eq!(
                snapshot.active_object_blocks.len(),
                before + 1,
                "one Enter must add one block"
            );
            let new_id = snapshot.active_object_blocks[1].id.clone();
            assert_ne!(new_id, first_id);
            snapshot.apply_intent_with_vault(
                &mut vault,
                &UiIntent::UpdateBlockText {
                    object_id: object_id.clone(),
                    block_id: new_id,
                    new_text: "world".to_string(),
                },
            );
        }
        let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
        let mut snapshot = UiViewportSnapshot::from_vault(&vault, "space-personal-vault");
        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::OpenObject {
                object_id: object_id.clone(),
            },
        );
        let texts: Vec<String> = snapshot
            .active_object_blocks
            .iter()
            .map(|b| b.text.clone())
            .collect();
        assert_eq!(texts, vec!["Hello".to_string(), "world".to_string()]);
    }

    /// The old object chrome overlay never opens by itself
    /// over the docked properties panel, and closes when the view or object changes.
    #[test]
    fn regression_object_chrome_panel_can_close() {
        // Opening an object no longer opens the old overlay: the docked
        // properties panel is the object's panel now.
        assert!(!object_chrome_open_after(
            false,
            "query",
            "",
            "object_editor",
            "a"
        ));
        // Same object, user closed it: stays closed.
        assert!(!object_chrome_open_after(
            false,
            "object_editor",
            "a",
            "object_editor",
            "a"
        ));
        // Same object, opened on purpose: stays open.
        assert!(object_chrome_open_after(
            true,
            "object_editor",
            "a",
            "object_editor",
            "a"
        ));
        // A different object closes it.
        assert!(!object_chrome_open_after(
            true,
            "object_editor",
            "a",
            "object_editor",
            "b"
        ));
        // Leaving the editor closes it, whatever it was before.
        assert!(!object_chrome_open_after(
            true,
            "object_editor",
            "a",
            "query",
            "a"
        ));
        assert!(!object_chrome_open_after(
            true,
            "object_editor",
            "a",
            "dashboard",
            ""
        ));
    }

    #[test]
    fn shl_ent_010_003_font_catalog_embeds_icon_svgs() {
        let catalog = load_shell_font_catalog();
        assert_eq!(catalog.ui_family, shell_fonts::UI_FONT_FAMILY);
        assert_eq!(catalog.icon_set, "Central Icons");
        assert_eq!(catalog.icon_count, 53);
    }

    fn data_dir_for(vars: &[(&str, &str)]) -> PathBuf {
        vault_data_dir_from_env(None, |key| {
            vars.iter()
                .find(|(name, _)| *name == key)
                .map(|(_, value)| value.to_string())
        })
    }

    #[test]
    fn vault_data_dir_prefers_explicit_override() {
        let dir = data_dir_for(&[
            ("CENTRAL_DATA_DIR", "/srv/central"),
            ("XDG_DATA_HOME", "/xdg/data"),
            ("HOME", "/home/joshua"),
        ]);
        assert_eq!(dir, PathBuf::from("/srv/central"));
    }

    #[cfg(not(windows))]
    #[test]
    fn vault_data_dir_follows_xdg_data_home() {
        let dir = data_dir_for(&[("XDG_DATA_HOME", "/xdg/data"), ("HOME", "/home/joshua")]);
        assert_eq!(dir, PathBuf::from("/xdg/data/central/vault"));
    }

    #[cfg(not(windows))]
    #[test]
    fn vault_data_dir_ignores_relative_or_blank_xdg_data_home() {
        for invalid in ["relative/data", "  "] {
            let dir = data_dir_for(&[("XDG_DATA_HOME", invalid), ("HOME", "/home/joshua")]);
            assert_eq!(
                dir,
                PathBuf::from("/home/joshua/.local/share/central/vault")
            );
        }
    }

    #[cfg(not(windows))]
    #[test]
    fn vault_data_dir_ignores_appdata_off_windows() {
        let dir = data_dir_for(&[("APPDATA", "/stray/appdata"), ("HOME", "/home/joshua")]);
        assert_eq!(
            dir,
            PathBuf::from("/home/joshua/.local/share/central/vault")
        );
    }

    #[cfg(windows)]
    #[test]
    fn vault_data_dir_uses_appdata_on_windows() {
        let dir = data_dir_for(&[
            ("APPDATA", r"C:\Users\joshua\AppData\Roaming"),
            ("XDG_DATA_HOME", "/xdg/data"),
            ("HOME", r"C:\Users\joshua"),
        ]);
        assert_eq!(
            dir,
            PathBuf::from(r"C:\Users\joshua\AppData\Roaming\Central")
        );
    }

    #[tokio::test]
    async fn test_backend_bridge_actor_persists_live_vault_mutations_and_reset() {
        let dir = tempdir().unwrap();
        let vault = std::sync::Arc::new(std::sync::Mutex::new(
            VaultManager::init_or_load(dir.path()).unwrap(),
        ));
        let (mut ui_handle, backend_handle) = create_ui_bridge_channels(32);
        let initial = spawn_backend_bridge_actor(vault, backend_handle);

        // Fresh boot has Personal Vault and 7 system types with 0 objects
        assert_eq!(initial.ui_spaces.len(), 1);
        assert_eq!(initial.sidebar.active_space_id, "space-personal-vault");
        assert!(initial.ui_query_objects.is_empty());

        // 1. Create a new Task via "+ New Object"
        ui_handle
            .intent_tx
            .send(UiIntent::CreateObject {
                type_key: "task".to_string(),
                title: "Build Sovereign Vault".to_string(),
                initial_status: None,
            })
            .await
            .unwrap();
        let snap1 = ui_handle.snapshot_rx.recv().await.unwrap();
        assert_eq!(snap1.active_view_mode_str, "object_editor");
        assert_eq!(snap1.ui_query_objects.len(), 1);
        let obj_id = snap1.ui_query_objects[0].id.clone();

        // 2. Move card status to "Done"
        ui_handle
            .intent_tx
            .send(UiIntent::MoveCardStatus {
                object_id: obj_id.clone(),
                new_status: "Done".to_string(),
            })
            .await
            .unwrap();
        let snap2 = ui_handle.snapshot_rx.recv().await.unwrap();
        assert_eq!(snap2.ui_query_objects[0].status, "Done");

        // 3. Reset Vault -> wipes objects back to 0
        ui_handle
            .intent_tx
            .send(UiIntent::ResetVault)
            .await
            .unwrap();
        let snap3 = ui_handle.snapshot_rx.recv().await.unwrap();
        assert!(snap3.ui_query_objects.is_empty());
        assert_eq!(snap3.ui_spaces.len(), 1);
    }
}

#[cfg(test)]
mod save_worker_tests {
    use super::*;

    /// Dewey: `CVS.BLK.210.301.DSK` — a burst of keystrokes followed by an
    /// immediate quit keeps the last text.
    #[tokio::test(flavor = "multi_thread")]
    async fn cvs_blk_210_301_quit_right_after_typing_keeps_the_text() {
        let dir = tempfile::tempdir().unwrap();
        let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
        let mut snapshot = UiViewportSnapshot::from_vault(&vault, "space-personal-vault");
        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::CreateObject {
                type_key: "note".to_string(),
                title: "Quit fast".to_string(),
                initial_status: None,
            },
        );
        let object_id = snapshot.active_object_card.as_ref().unwrap().id.clone();
        let block_id = snapshot.active_object_blocks[0].id.clone();
        let vault = std::sync::Arc::new(std::sync::Mutex::new(vault));

        let (ui, backend) = ui_bridge::create_ui_bridge_channels(1024);
        let (stop_tx, stop_rx) = tokio::sync::oneshot::channel();
        let text = "Body text that should survive a restart. ".repeat(5);
        for end in 1..=text.len() {
            ui.intent_tx
                .try_send(UiIntent::UpdateBlockText {
                    object_id: object_id.clone(),
                    block_id: block_id.clone(),
                    new_text: text[..end].to_string(),
                })
                .unwrap();
        }
        stop_tx.send(()).unwrap();
        drop(ui.snapshot_rx);
        run_save_worker(vault.clone(), backend, snapshot.clone(), stop_rx).await;

        let mut vault = vault.lock().unwrap();
        snapshot.apply_intent_with_vault(&mut vault, &UiIntent::OpenObject { object_id });
        assert_eq!(snapshot.active_object_blocks[0].text, text);
    }
}

/// Property rows as the Slint side reads them.
fn to_slint_properties(rows: &[ui_bridge::UiProperty]) -> Vec<UiProperty> {
    rows.iter()
        .map(|p| UiProperty {
            key: SharedString::from(p.key.as_str()),
            name: SharedString::from(p.name.as_str()),
            prop_type: SharedString::from(p.prop_type.as_str()),
            value: SharedString::from(p.value.as_str()),
            includes_time: p.includes_time,
            day: SharedString::from(p.day.as_str()),
            hour: SharedString::from(p.hour.as_str()),
            minute: SharedString::from(p.minute.as_str()),
            is_public: p.is_public,
            target_object_id: SharedString::from(p.target_object_id.as_str()),
            target_object_title: SharedString::from(p.target_object_title.as_str()),
            property_id: SharedString::from(p.property_id.as_str()),
            value_color: SharedString::from(p.value_color.as_str()),
            options: ModelRc::new(VecModel::from(
                p.options
                    .iter()
                    .map(|o| UiPropertyOption {
                        id: SharedString::from(o.id.as_str()),
                        name: SharedString::from(o.name.as_str()),
                        color: SharedString::from(o.color.as_str()),
                    })
                    .collect::<Vec<_>>(),
            )),
            option_names_key: SharedString::from(p.option_names_key.as_str()),
            section: SharedString::from(p.section.as_str()),
            read_only: p.read_only,
            placeholder: SharedString::from(p.placeholder.as_str()),
            linked_objects: ModelRc::new(VecModel::from(
                p.linked_objects
                    .iter()
                    .map(|chip| UiObjectChip {
                        id: SharedString::from(chip.id.as_str()),
                        title: SharedString::from(chip.title.as_str()),
                        type_key: SharedString::from(chip.type_key.as_str()),
                    })
                    .collect::<Vec<_>>(),
            )),
            picker_candidates: ModelRc::new(VecModel::from(
                p.picker_candidates
                    .iter()
                    .map(|chip| UiObjectChip {
                        id: SharedString::from(chip.id.as_str()),
                        title: SharedString::from(chip.title.as_str()),
                        type_key: SharedString::from(chip.type_key.as_str()),
                    })
                    .collect::<Vec<_>>(),
            )),
            allowed_types_csv: SharedString::from(p.allowed_types_csv.as_str()),
            hover_tip: SharedString::from(p.hover_tip.as_str()),
        })
        .collect()
}
