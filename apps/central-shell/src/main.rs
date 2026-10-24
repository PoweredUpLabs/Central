#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use db_core::{
    default_book_layout_config, default_powerline_property_registry, SpaceConfig, SqliteIndexer,
    Visibility,
};
use slint::{Color, ComponentHandle, ModelRc, SharedString, VecModel};
use std::rc::Rc;
use tracing::info;
use ui_bridge::{
    contracts::{SyncHealthState, ViewLayoutMode},
    create_ui_bridge_channels, BackendBridgeHandle, UiBridgeHandle, UiIntent, UiViewportSnapshot,
};

slint::include_modules!();

/// Parses `#RRGGBB` hex color strings from `ui-bridge` contract tokens into `slint::Color`.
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

/// Maps tag pill text (`Phone`, `Computer`, `Home`, `Errand`, etc.) to M3 Anytype tag colors.
fn resolve_pill_colors(pill_text: &str) -> (Color, Color) {
    let lower = pill_text.to_lowercase();
    if lower.contains("phone") || lower.contains("day") {
        (
            Color::from_rgb_u8(0x5D, 0x2D, 0x2D),
            Color::from_rgb_u8(0xE2, 0x2E, 0x2E),
        )
    } else if lower.contains("computer") || lower.contains("hour") {
        (
            Color::from_rgb_u8(0x5D, 0x2D, 0x5D),
            Color::from_rgb_u8(0xE2, 0x2E, 0xA6),
        )
    } else if lower.contains("home") || lower.contains("30 min") || lower.contains("15 min") {
        (
            Color::from_rgb_u8(0x2D, 0x3F, 0x5D),
            Color::from_rgb_u8(0x2E, 0xA6, 0xE2),
        )
    } else {
        (
            Color::from_rgb_u8(0x2D, 0x5D, 0x3F),
            Color::from_rgb_u8(0xA6, 0xE2, 0x2E),
        )
    }
}

fn next_swimlane_id(current_col: &str) -> &'static str {
    match current_col {
        "Backlog" => "Design",
        "Design" => "To-Do",
        "To-Do" => "Doing",
        "Doing" => "Review",
        "Review" => "Done",
        _ => "Backlog",
    }
}

/// Applies a `UiViewportSnapshot` from `crates/ui-bridge` onto the Slint `CentralUiBridge` global.
pub fn bind_snapshot_to_slint(window: &CentralWin11Shell, snapshot: &UiViewportSnapshot) {
    let bridge = window.global::<CentralUiBridge>();

    // 1. Zone 1: ChannelsRail (`ChannelsRailContract`)
    if let Some(rail) = &snapshot.channels_rail {
        bridge.set_channel_filter_query(SharedString::from(rail.filter_query.as_str()));
        bridge.set_profile_username(SharedString::from(rail.user_profile.username.as_str()));

        let q = rail.filter_query.to_lowercase();
        let channel_items: Vec<SlintChannelRailItem> = rail
            .pinned_spaces
            .iter()
            .filter(|sp| q.is_empty() || sp.name.to_lowercase().contains(&q))
            .map(|sp| {
                let avatar_color = match sp.space_id.as_str() {
                    "space-powerline" => Color::from_rgb_u8(0x3B, 0x82, 0xF6),
                    "space-bobrik" => Color::from_rgb_u8(0x63, 0x63, 0x6E),
                    "space-field-st" => Color::from_rgb_u8(0x10, 0xB9, 0x81),
                    "space-axiom" => Color::from_rgb_u8(0x3B, 0x82, 0xF6),
                    "space-badger" => Color::from_rgb_u8(0xF5, 0x9E, 0x0B),
                    _ => Color::from_rgb_u8(0xA8, 0x55, 0xF7),
                };
                let unread_count = snapshot
                    .sidebar
                    .spaces
                    .iter()
                    .find(|s| s.space_id == sp.space_id)
                    .map(|s| s.unread_conflict_count as i32)
                    .unwrap_or(0);

                SlintChannelRailItem {
                    space_id: SharedString::from(sp.space_id.as_str()),
                    name: SharedString::from(sp.name.as_str()),
                    subtitle: SharedString::from(sp.subtitle.as_str()),
                    avatar_initial: SharedString::from(sp.icon_token.as_str()),
                    avatar_color,
                    unread_count,
                    is_selected: sp.is_selected,
                }
            })
            .collect();
        bridge.set_channels(ModelRc::from(Rc::new(VecModel::from(channel_items))));
    }

    // 2. Zone 2: SpaceSidebar (`SidebarContract`)
    bridge.set_active_space_id(SharedString::from(snapshot.sidebar.active_space_id.as_str()));
    let active_space_name = snapshot
        .sidebar
        .spaces
        .iter()
        .find(|s| s.space_id == snapshot.sidebar.active_space_id)
        .map(|s| s.display_name.as_str())
        .unwrap_or("Powerline");
    bridge.set_active_space_name(SharedString::from(active_space_name));

    let is_kanban_active = snapshot.top_bar.active_view_mode == ViewLayoutMode::Kanban;
    let widgets: Vec<SlintPinnedWidgetItem> = snapshot
        .sidebar
        .pinned_widgets
        .iter()
        .map(|w| {
            let badge_count = snapshot
                .sidebar
                .views
                .iter()
                .find(|v| v.view_id == w.widget_id)
                .map(|v| v.badge_count as i32)
                .unwrap_or(0);
            let is_active = (is_kanban_active && w.widget_id == "view-tasks")
                || (!is_kanban_active && w.widget_id == "view-home");
            SlintPinnedWidgetItem {
                widget_id: SharedString::from(w.widget_id.as_str()),
                title: SharedString::from(w.title.as_str()),
                badge_count,
                accent_color: parse_hex_color(&w.accent_color_token),
                is_active,
            }
        })
        .collect();
    bridge.set_pinned_widgets(ModelRc::from(Rc::new(VecModel::from(widgets))));

    let favs: Vec<SlintSidebarLinkItem> = snapshot
        .sidebar
        .favorites
        .iter()
        .map(|f| SlintSidebarLinkItem {
            object_id: SharedString::from(f.object_id.as_str()),
            title: SharedString::from(f.title.as_str()),
            is_completed: f.is_completed,
        })
        .collect();
    bridge.set_favorites(ModelRc::from(Rc::new(VecModel::from(favs))));

    let recents: Vec<SlintSidebarLinkItem> = snapshot
        .sidebar
        .recently_edited
        .iter()
        .map(|r| SlintSidebarLinkItem {
            object_id: SharedString::from(r.object_id.as_str()),
            title: SharedString::from(r.title.as_str()),
            is_completed: r.is_completed,
        })
        .collect();
    bridge.set_recently_edited(ModelRc::from(Rc::new(VecModel::from(recents))));

    let types_tree: Vec<SlintTypeTreeItem> = snapshot
        .sidebar
        .types_tree
        .iter()
        .map(|t| SlintTypeTreeItem {
            plural_label: SharedString::from(t.plural_label.as_str()),
            object_count: t.object_count as i32,
        })
        .collect();
    bridge.set_types_tree(ModelRc::from(Rc::new(VecModel::from(types_tree))));

    if let Some(agent) = snapshot.sidebar.agents.first() {
        bridge.set_active_agent_name(SharedString::from(agent.name.as_str()));
        bridge.set_active_agent_badge(SharedString::from(agent.routing_badge.as_str()));
    }
    bridge.set_shared_data_badge_count(snapshot.sidebar.shared_data_badge_count as i32);
    bridge.set_marketplace_updates_count(snapshot.sidebar.marketplace_updates_count as i32);
    bridge.set_bin_item_count(snapshot.sidebar.bin_item_count as i32);

    // 3. Zone 3: TopBar (`TopBarContract`)
    let trail = snapshot
        .top_bar
        .breadcrumbs
        .iter()
        .map(|b| b.label.as_str())
        .collect::<Vec<_>>()
        .join(" / ");
    bridge.set_breadcrumb_trail(SharedString::from(trail));

    let view_mode_str = match snapshot.top_bar.active_view_mode {
        ViewLayoutMode::Kanban => "kanban",
        _ => "bento",
    };
    bridge.set_active_view_mode(SharedString::from(view_mode_str));

    let sync_str = match &snapshot.top_bar.sync_health {
        SyncHealthState::OfflineLocal => "Offline Local Vault".to_string(),
        SyncHealthState::SyncingPeers { connected_peers } => {
            format!("Syncing · {connected_peers} Peers")
        }
        SyncHealthState::SyncedUpToDate { connected_peers } => {
            format!("Iroh QUIC · {connected_peers} Peers")
        }
        SyncHealthState::ConflictAttentionRequired { conflict_count } => {
            format!("Conflicts ({conflict_count})")
        }
    };
    bridge.set_sync_status_label(SharedString::from(sync_str));

    if let Some(conflict) = snapshot.top_bar.active_conflicts.first() {
        bridge.set_has_active_conflict(true);
        let text = format!(
            "CRDT MultiValueConflict on {}.{} ({} branches: {})",
            conflict.object_id,
            conflict.property_key,
            conflict.branch_summaries.len(),
            conflict.branch_summaries.join(" vs ")
        );
        bridge.set_conflict_banner_text(SharedString::from(text));
    } else {
        bridge.set_has_active_conflict(false);
    }

    // 4. Zone 4: EditorMainWindow (`KanbanBoardContract`, `HomeDashboardContract`, `ExtensionLibraryContract`)
    if let Some(board) = &snapshot.kanban {
        let mut total_cards = 0i32;
        let cols: Vec<SlintKanbanColumnItem> = board
            .columns
            .iter()
            .map(|col| {
                total_cards += col.cards.len() as i32;
                let next_col = next_swimlane_id(&col.column_id);
                let cards: Vec<SlintKanbanCardItem> = col
                    .cards
                    .iter()
                    .map(|c| {
                        let pill_text = c.priority_tag.clone().unwrap_or_default();
                        let (pill_bg, pill_fg) = resolve_pill_colors(&pill_text);
                        SlintKanbanCardItem {
                            object_id: SharedString::from(c.object_id.as_str()),
                            title: SharedString::from(c.title.as_str()),
                            subtitle: SharedString::from(c.subtitle.as_str()),
                            pill_text: SharedString::from(pill_text),
                            pill_bg,
                            pill_fg,
                            next_column_id: SharedString::from(next_col),
                        }
                    })
                    .collect();

                SlintKanbanColumnItem {
                    column_id: SharedString::from(col.column_id.as_str()),
                    header_title: SharedString::from(col.header_title.as_str()),
                    accent_color: parse_hex_color(&col.accent_color_token),
                    card_count: cards.len() as i32,
                    cards: ModelRc::from(Rc::new(VecModel::from(cards))),
                }
            })
            .collect();

        bridge.set_kanban_total_cards(total_cards);
        bridge.set_kanban_columns(ModelRc::from(Rc::new(VecModel::from(cols))));
    }

    if let Some(home) = &snapshot.home_dashboard {
        bridge.set_home_title(SharedString::from(home.title.as_str()));
        bridge.set_home_subtitle(SharedString::from(home.subtitle_pills.join("  ·  ")));
        bridge.set_home_discussion_label(SharedString::from(home.discussion_prompt_label.as_str()));

        let bento_cards: Vec<SlintBentoCardItem> = home
            .bento_rows
            .iter()
            .flat_map(|row| row.cards.iter())
            .map(|card| SlintBentoCardItem {
                card_id: SharedString::from(card.card_id.as_str()),
                target_object_id: SharedString::from(card.target_object_id.as_str()),
                title: SharedString::from(card.title.as_str()),
                accent_color: parse_hex_color(&card.accent_color_token),
            })
            .collect();
        bridge.set_home_bento_cards(ModelRc::from(Rc::new(VecModel::from(bento_cards))));
    }

    if let Some(ext_lib) = &snapshot.extension_library {
        bridge.set_extension_library_open(ext_lib.is_open);

        let hubs: Vec<SlintMarketplaceHubItem> = ext_lib
            .community_hubs
            .iter()
            .map(|h| SlintMarketplaceHubItem {
                hub_id: SharedString::from(h.hub_id.as_str()),
                display_name: SharedString::from(h.display_name.as_str()),
                relay_url: SharedString::from(h.relay_url.as_str()),
                status_badge: SharedString::from(if h.joined { "[Joined ✓]" } else { "[Join]" }),
            })
            .collect();
        bridge.set_marketplace_hubs(ModelRc::from(Rc::new(VecModel::from(hubs))));

        let packs: Vec<SlintMarketplacePackItem> = ext_lib
            .workspace_packs
            .iter()
            .map(|p| SlintMarketplacePackItem {
                pack_id: SharedString::from(p.pack_id.as_str()),
                name: SharedString::from(p.name.as_str()),
                description: SharedString::from(p.description.as_str()),
                blake3_cid: SharedString::from(p.blake3_cid.as_str()),
                status_badge: SharedString::from(if p.installed {
                    "[Installed]"
                } else {
                    "[Install]"
                }),
            })
            .collect();
        bridge.set_marketplace_packs(ModelRc::from(Rc::new(VecModel::from(packs))));

        let exts: Vec<SlintMarketplaceExtItem> = ext_lib
            .extensions
            .iter()
            .map(|e| SlintMarketplaceExtItem {
                extension_id: SharedString::from(e.extension_id.as_str()),
                name: SharedString::from(e.name.as_str()),
                runtime_kind: SharedString::from(e.runtime_kind.as_str()),
                capability_summary: SharedString::from(e.capability_summary.as_str()),
                status_badge: SharedString::from(if e.installed { "[Active]" } else { "[Enable]" }),
            })
            .collect();
        bridge.set_marketplace_extensions(ModelRc::from(Rc::new(VecModel::from(exts))));
    }
}

/// Seeds the local SQLite WAL indexer with the initial `Powerline` Space, properties, and Book layout,
/// and spawns the async backend loop that processes `UiIntent` messages and emits `UiViewportSnapshot`s.
pub fn spawn_backend_bridge_actor(mut backend_handle: BackendBridgeHandle) -> UiViewportSnapshot {
    let indexer = SqliteIndexer::open_in_memory().expect("failed to initialize SQLite WAL indexer");
    let _ = indexer.upsert_space(&SpaceConfig {
        space_id: "space-powerline".to_string(),
        name: "Powerline".to_string(),
        visibility: Visibility::Private,
        owner_pubkey: "joshua-ed25519-pubkey".to_string(),
        ucan_root_cid: "bafy-powerline-root".to_string(),
        relay_url: None,
        installed_packs: vec![
            "pack-freelance-ops".to_string(),
            "pack-subterra-metro".to_string(),
        ],
    });
    for prop in default_powerline_property_registry("space-powerline") {
        let _ = indexer.upsert_registered_property(&prop);
    }
    let _ = indexer.upsert_type_layout("space-powerline", &default_book_layout_config());

    let initial_snapshot = UiViewportSnapshot::seed_powerline_win11_shell();
    let mut active_snapshot = initial_snapshot.clone();

    tokio::spawn(async move {
        while let Some(intent) = backend_handle.intent_rx.recv().await {
            active_snapshot.apply_intent(&intent);
            if backend_handle
                .snapshot_tx
                .send(active_snapshot.clone())
                .await
                .is_err()
            {
                break;
            }
        }
    });

    initial_snapshot
}

fn wire_ui_callbacks_to_bridge(window: &CentralWin11Shell, ui_handle: UiBridgeHandle) {
    let bridge = window.global::<CentralUiBridge>();

    let tx_switch = ui_handle.intent_tx.clone();
    bridge.on_switch_space(move |space_id| {
        let _ = tx_switch.try_send(UiIntent::SwitchSpace {
            space_id: space_id.to_string(),
        });
    });

    let tx_filter = ui_handle.intent_tx.clone();
    bridge.on_filter_channels(move |query| {
        let _ = tx_filter.try_send(UiIntent::FilterChannels {
            query: query.to_string(),
        });
    });

    let tx_ext = ui_handle.intent_tx.clone();
    bridge.on_toggle_extension_library(move || {
        let _ = tx_ext.try_send(UiIntent::ToggleExtensionLibrary);
    });

    let tx_view = ui_handle.intent_tx.clone();
    bridge.on_open_view(move |view_id| {
        let _ = tx_view.try_send(UiIntent::OpenView {
            view_id: view_id.to_string(),
        });
    });

    let tx_move = ui_handle.intent_tx;
    bridge.on_move_kanban_card(move |object_id, target_column_id| {
        let _ = tx_move.try_send(UiIntent::MoveKanbanCard {
            object_id: object_id.to_string(),
            target_column_id: target_column_id.to_string(),
        });
    });

    let mut snapshot_rx = ui_handle.snapshot_rx;
    let weak_window = window.as_weak();
    tokio::spawn(async move {
        while let Some(updated_snapshot) = snapshot_rx.recv().await {
            let weak_clone = weak_window.clone();
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(win) = weak_clone.upgrade() {
                    bind_snapshot_to_slint(&win, &updated_snapshot);
                }
            });
        }
    });
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();

    let (ui_handle, backend_handle) = create_ui_bridge_channels(64);
    let initial_snapshot = spawn_backend_bridge_actor(backend_handle);

    let window = CentralWin11Shell::new()?;
    bind_snapshot_to_slint(&window, &initial_snapshot);
    wire_ui_callbacks_to_bridge(&window, ui_handle);

    info!("Central Windows 11 4-Zone M3 Slint Shell initialized via ui-bridge");
    window.run()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_backend_bridge_actor_processes_extension_library_and_kanban_intents() {
        let (mut ui_handle, backend_handle) = create_ui_bridge_channels(32);
        let initial = spawn_backend_bridge_actor(backend_handle);
        assert_eq!(initial.sidebar.active_space_id, "space-powerline");
        assert!(!initial.extension_library.unwrap().is_open);

        // Send ToggleExtensionLibrary intent (from bottom-left ExtensionLibraryBtn)
        ui_handle
            .intent_tx
            .send(UiIntent::ToggleExtensionLibrary)
            .await
            .unwrap();
        let snap1 = ui_handle.snapshot_rx.recv().await.unwrap();
        assert!(snap1.extension_library.unwrap().is_open);

        // Send MoveKanbanCard intent moving "task-backlog-1" from Backlog to Design
        ui_handle
            .intent_tx
            .send(UiIntent::MoveKanbanCard {
                object_id: "task-backlog-1".to_string(),
                target_column_id: "Design".to_string(),
            })
            .await
            .unwrap();
        let snap2 = ui_handle.snapshot_rx.recv().await.unwrap();
        let board = snap2.kanban.unwrap();
        assert_eq!(board.columns[0].cards.len(), 3);
        assert_eq!(board.columns[1].cards.len(), 5);
    }
}
