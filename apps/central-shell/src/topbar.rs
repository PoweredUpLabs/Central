//! Zone 3 top bar: navigation stack and vault-backed search palette (sprint 54).

use std::cell::RefCell;
use std::rc::Rc;

use db_core::{QueryCapability, VaultManager};
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};
use tokio::sync::mpsc;
use ui_bridge::{apply_search_intent, SearchIntent, SearchPaletteState, SyncPillStatus, UiIntent};

use crate::{CentralShell, CentralUiBridge, UiObjectCard, UiSearchHit};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TopbarDocument {
    pub object_id: String,
    pub space_id: String,
    pub title: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TopbarQuery {
    NewObject,
    Share,
    Pepper,
    Back,
    Forward,
    Hit {
        title: String,
        object_id: String,
        block_id: Option<String>,
    },
    Empty,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct NavPlace {
    view_mode: String,
    object_id: String,
    type_key: String,
    breadcrumb: String,
}

/// Command words run the top bar action. Anything else opens / ranks the palette.
pub fn run_topbar_query(query: &str, docs: &[TopbarDocument]) -> TopbarQuery {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return TopbarQuery::Empty;
    }
    match trimmed.to_ascii_lowercase().as_str() {
        "new" | "/new" | ">new" => return TopbarQuery::NewObject,
        "share" | "/share" | ">share" => return TopbarQuery::Share,
        "pepper" | "/pepper" | ">pepper" => return TopbarQuery::Pepper,
        "back" | "/back" => return TopbarQuery::Back,
        "forward" | "/forward" => return TopbarQuery::Forward,
        _ => {}
    }
    // Fallback title contains match when no vault handle is wired (unit tests).
    let needle = trimmed.to_lowercase();
    let mut ranked: Vec<_> = docs
        .iter()
        .filter(|doc| doc.title.to_lowercase().contains(&needle))
        .collect();
    ranked.sort_by_key(|doc| {
        let lower = doc.title.to_lowercase();
        (if lower.starts_with(&needle) { 0 } else { 1 }, lower)
    });
    match ranked.into_iter().next() {
        Some(hit) => TopbarQuery::Hit {
            title: hit.title.clone(),
            object_id: hit.object_id.clone(),
            block_id: None,
        },
        None => TopbarQuery::Empty,
    }
}

fn collect_docs(bridge: &CentralUiBridge) -> Vec<TopbarDocument> {
    let mut docs = Vec::new();
    push_model(&mut docs, bridge.get_query_objects());
    push_model(&mut docs, bridge.get_recent_objects());
    docs
}

fn push_model(docs: &mut Vec<TopbarDocument>, model: ModelRc<UiObjectCard>) {
    for index in 0..model.row_count() {
        let Some(row) = model.row_data(index) else {
            continue;
        };
        let title = row.title.to_string();
        if title.trim().is_empty() {
            continue;
        }
        let object_id = row.id.to_string();
        let space_id = row.space_id.to_string();
        if docs
            .iter()
            .any(|doc| doc.object_id == object_id && doc.space_id == space_id)
        {
            continue;
        }
        docs.push(TopbarDocument {
            object_id,
            space_id,
            title,
        });
    }
}

fn publish_palette(window: &CentralShell, state: &SearchPaletteState) {
    let bridge = window.global::<CentralUiBridge>();
    bridge.set_search_palette_open(state.open);
    bridge.set_search_palette_query(SharedString::from(state.query.as_str()));
    let rows: Vec<UiSearchHit> = state
        .hits
        .iter()
        .enumerate()
        .map(|(idx, hit)| UiSearchHit {
            object_id: SharedString::from(hit.object_id.as_str()),
            title: SharedString::from(hit.title.as_str()),
            snippet: SharedString::from(hit.snippet.as_str()),
            block_id: SharedString::from(hit.block_id.as_deref().unwrap_or("")),
            space_id: SharedString::from(hit.space_id.as_str()),
            selected: idx == state.selected,
        })
        .collect();
    bridge.set_search_hits(ModelRc::new(VecModel::from(rows)));
    if let Some(hit) = state
        .hits
        .get(state.selected)
        .or_else(|| state.hits.first())
    {
        bridge.set_search_hit_id(SharedString::from(hit.object_id.as_str()));
        let label = if hit.snippet.is_empty() || hit.snippet == hit.title {
            hit.title.clone()
        } else {
            format!("{} — {}", hit.title, hit.snippet)
        };
        bridge.set_search_results_label(SharedString::from(label.as_str()));
    } else if !state.query.trim().is_empty() {
        bridge.set_search_hit_id(SharedString::from(""));
        bridge.set_search_results_label(SharedString::from("No matches"));
    }
    bridge.set_sync_tone(SharedString::from(state.sync_status.as_tone()));
    bridge.set_sync_status_label(SharedString::from(state.sync_status.as_label()));
    if state.network_settings_open {
        bridge.set_settings_modal_open(true);
    }
}

fn apply_topbar_query(
    window: &CentralShell,
    query: &str,
    intents: Option<&mpsc::Sender<UiIntent>>,
    vault: Option<&VaultManager>,
    palette: &Rc<RefCell<SearchPaletteState>>,
) {
    let bridge = window.global::<CentralUiBridge>();
    let docs = collect_docs(&bridge);
    let outcome = run_topbar_query(query, &docs);
    match outcome {
        TopbarQuery::NewObject => {
            bridge.set_quick_new_object_open(true);
            bridge.set_search_hit_id(SharedString::from(""));
            bridge.set_search_results_label(SharedString::from("New object"));
        }
        TopbarQuery::Share => {
            bridge.set_share_context_open(true);
            bridge.set_search_hit_id(SharedString::from(""));
            bridge.set_search_results_label(SharedString::from("Share object"));
        }
        TopbarQuery::Pepper => {
            bridge.set_copilot_drawer_open(!bridge.get_copilot_drawer_open());
            bridge.set_search_hit_id(SharedString::from(""));
            bridge.set_search_results_label(SharedString::from("Ask Pepper"));
        }
        TopbarQuery::Back => {
            let _ = go_back(window, intents);
            window
                .global::<CentralUiBridge>()
                .set_search_results_label(SharedString::from("Back"));
        }
        TopbarQuery::Forward => {
            let _ = go_forward(window, intents);
            window
                .global::<CentralUiBridge>()
                .set_search_results_label(SharedString::from("Forward"));
        }
        TopbarQuery::Hit {
            title,
            object_id,
            block_id: _,
        } => {
            if let Some(vault) = vault {
                let mut state = palette.borrow_mut();
                state.open = true;
                let _ = apply_search_intent(
                    vault,
                    &mut state,
                    SearchIntent::SetQuery(query.to_string()),
                    &QueryCapability::owner(),
                );
                if let Some(hit) = state.hits.first() {
                    bridge.set_search_hit_id(SharedString::from(hit.object_id.as_str()));
                    let label = if hit.is_title_hit {
                        hit.title.clone()
                    } else {
                        format!("{} — {}", hit.title, hit.snippet)
                    };
                    bridge.set_search_results_label(SharedString::from(label.as_str()));
                } else {
                    bridge.set_search_hit_id(SharedString::from(object_id.as_str()));
                    bridge.set_search_results_label(SharedString::from(title.as_str()));
                }
                publish_palette(window, &state);
            } else {
                bridge.set_search_hit_id(SharedString::from(object_id.as_str()));
                bridge.set_search_results_label(SharedString::from(title.as_str()));
            }
        }
        TopbarQuery::Empty => {
            if let Some(vault) = vault {
                let mut state = palette.borrow_mut();
                state.open = true;
                let _ = apply_search_intent(
                    vault,
                    &mut state,
                    SearchIntent::SetQuery(query.to_string()),
                    &QueryCapability::owner(),
                );
                if let Some(hit) = state.hits.first() {
                    bridge.set_search_hit_id(SharedString::from(hit.object_id.as_str()));
                    let label = if hit.is_title_hit {
                        hit.title.clone()
                    } else {
                        format!("{} — {}", hit.title, hit.snippet)
                    };
                    bridge.set_search_results_label(SharedString::from(label.as_str()));
                } else {
                    bridge.set_search_hit_id(SharedString::from(""));
                    bridge.set_search_results_label(SharedString::from("No matches"));
                }
                publish_palette(window, &state);
            } else {
                bridge.set_search_hit_id(SharedString::from(""));
                bridge.set_search_results_label(SharedString::from("No matches"));
            }
        }
    }
}

fn encode(place: &NavPlace) -> String {
    format!(
        "{}\t{}\t{}\t{}",
        place.view_mode, place.object_id, place.type_key, place.breadcrumb
    )
}

fn decode(line: &str) -> NavPlace {
    let mut parts = line.splitn(4, '\t');
    NavPlace {
        view_mode: parts.next().unwrap_or("query_view").to_string(),
        object_id: parts.next().unwrap_or("").to_string(),
        type_key: parts.next().unwrap_or("").to_string(),
        breadcrumb: parts.next().unwrap_or("").to_string(),
    }
}

fn lines(value: &str) -> Vec<NavPlace> {
    if value.is_empty() {
        return Vec::new();
    }
    value
        .split('\n')
        .filter(|line| !line.is_empty())
        .map(decode)
        .collect()
}

fn join(places: &[NavPlace]) -> String {
    places.iter().map(encode).collect::<Vec<_>>().join("\n")
}

fn read_place(bridge: &CentralUiBridge) -> NavPlace {
    let view_mode = bridge.get_active_view_mode().to_string();
    let object_id = if view_mode == "object_editor" {
        bridge.get_active_object().id.to_string()
    } else {
        String::new()
    };
    NavPlace {
        view_mode,
        object_id,
        type_key: bridge.get_selected_type_key().to_string(),
        breadcrumb: bridge.get_breadcrumb_trail().to_string(),
    }
}

fn same_identity(left: &NavPlace, right: &NavPlace) -> bool {
    left.view_mode == right.view_mode
        && left.object_id == right.object_id
        && left.type_key == right.type_key
}

fn write_nav(
    bridge: &CentralUiBridge,
    back: &[NavPlace],
    forward: &[NavPlace],
    current: &NavPlace,
) {
    bridge.set_nav_back(SharedString::from(join(back)));
    bridge.set_nav_forward(SharedString::from(join(forward)));
    bridge.set_nav_cursor(SharedString::from(encode(current)));
    bridge.set_nav_can_back(!back.is_empty());
    bridge.set_nav_can_forward(!forward.is_empty());
}

fn apply_place(window: &CentralShell, place: &NavPlace) {
    let bridge = window.global::<CentralUiBridge>();
    bridge.set_nav_suppress(true);
    bridge.set_active_view_mode(SharedString::from(place.view_mode.as_str()));
    bridge.set_selected_type_key(SharedString::from(place.type_key.as_str()));
    bridge.set_breadcrumb_trail(SharedString::from(place.breadcrumb.as_str()));
    let mut card = bridge.get_active_object();
    card.id = SharedString::from(place.object_id.as_str());
    bridge.set_active_object(card);
    bridge.set_nav_suppress(false);
}

fn dispatch(intents: Option<&mpsc::Sender<UiIntent>>, place: &NavPlace) {
    let Some(tx) = intents else {
        return;
    };
    let intent = if place.view_mode == "object_editor" && !place.object_id.is_empty() {
        UiIntent::OpenObject {
            object_id: place.object_id.clone(),
        }
    } else {
        UiIntent::SetViewMode {
            view_mode: place.view_mode.clone(),
        }
    };
    let _ = tx.try_send(intent);
}

/// Remember the current view when it changes, so Back can return to it.
pub fn record_topbar_navigation(window: &CentralShell) {
    let bridge = window.global::<CentralUiBridge>();
    if bridge.get_nav_suppress() {
        return;
    }
    let next = read_place(&bridge);
    let cursor = bridge.get_nav_cursor().to_string();
    if cursor.is_empty() {
        write_nav(&bridge, &[], &[], &next);
        return;
    }
    let current = decode(&cursor);
    let back_text = bridge.get_nav_back().to_string();
    let forward_text = bridge.get_nav_forward().to_string();
    if same_identity(&current, &next) {
        if current.breadcrumb != next.breadcrumb {
            write_nav(&bridge, &lines(&back_text), &lines(&forward_text), &next);
        }
        return;
    }
    let mut back = lines(&back_text);
    back.push(current);
    write_nav(&bridge, &back, &[], &next);
}

fn travel(window: &CentralShell, intents: Option<&mpsc::Sender<UiIntent>>, backward: bool) -> bool {
    let bridge = window.global::<CentralUiBridge>();
    let mut back = lines(&bridge.get_nav_back());
    let mut forward = lines(&bridge.get_nav_forward());
    let cursor = bridge.get_nav_cursor().to_string();
    let current = if cursor.is_empty() {
        read_place(&bridge)
    } else {
        decode(&cursor)
    };
    let destination = if backward { back.pop() } else { forward.pop() };
    let Some(destination) = destination else {
        return false;
    };
    if backward {
        forward.push(current);
    } else {
        back.push(current);
    }
    apply_place(window, &destination);
    let bridge = window.global::<CentralUiBridge>();
    write_nav(&bridge, &back, &forward, &destination);
    dispatch(intents, &destination);
    true
}

fn go_back(window: &CentralShell, intents: Option<&mpsc::Sender<UiIntent>>) -> bool {
    travel(window, intents, true)
}

fn go_forward(window: &CentralShell, intents: Option<&mpsc::Sender<UiIntent>>) -> bool {
    travel(window, intents, false)
}

/// Wires search, back, and forward. Pass the vault intent sender when the shell is live.
pub fn install_topbar(window: &CentralShell, intents: Option<mpsc::Sender<UiIntent>>) {
    install_topbar_with_vault(window, intents, None);
}

/// Same as [`install_topbar`] with an optional vault for FTS palette queries.
pub fn install_topbar_with_vault(
    window: &CentralShell,
    intents: Option<mpsc::Sender<UiIntent>>,
    vault: Option<Rc<VaultManager>>,
) {
    let bridge = window.global::<CentralUiBridge>();
    let palette = Rc::new(RefCell::new(SearchPaletteState {
        sync_status: SyncPillStatus::Synced,
        ..SearchPaletteState::default()
    }));

    let weak = window.as_weak();
    let tx = intents.clone();
    let vault_search = vault.clone();
    let palette_submit = Rc::clone(&palette);
    bridge.on_submit_search(move |query| {
        let Some(win) = weak.upgrade() else {
            return;
        };
        apply_topbar_query(
            &win,
            query.as_str(),
            tx.as_ref(),
            vault_search.as_deref(),
            &palette_submit,
        );
    });

    let weak = window.as_weak();
    let tx = intents.clone();
    bridge.on_navigate_back(move || {
        let Some(win) = weak.upgrade() else {
            return;
        };
        let _ = go_back(&win, tx.as_ref());
    });

    let weak = window.as_weak();
    let tx = intents.clone();
    bridge.on_navigate_forward(move || {
        let Some(win) = weak.upgrade() else {
            return;
        };
        let _ = go_forward(&win, tx.as_ref());
    });

    let weak = window.as_weak();
    bridge.on_record_navigation(move || {
        let Some(win) = weak.upgrade() else {
            return;
        };
        record_topbar_navigation(&win);
    });

    record_topbar_navigation(window);
    let _ = palette;
}

/// Drive the sync pill from a host-provided status (tests / replicator subscription).
pub fn set_topbar_sync_status(window: &CentralShell, status: SyncPillStatus) {
    let bridge = window.global::<CentralUiBridge>();
    bridge.set_sync_tone(SharedString::from(status.as_tone()));
    bridge.set_sync_status_label(SharedString::from(status.as_label()));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc(id: &str, title: &str) -> TopbarDocument {
        TopbarDocument {
            object_id: id.to_string(),
            space_id: "space-personal-vault".to_string(),
            title: title.to_string(),
        }
    }

    /// Command words + title fallback used when no vault is wired.
    #[test]
    fn topbar_query_commands_and_title_fallback() {
        let docs = vec![
            doc("obj-milk", "Buy milk"),
            doc("obj-spec", "Write the vault spec"),
        ];
        assert_eq!(run_topbar_query("new", &docs), TopbarQuery::NewObject);
        assert_eq!(run_topbar_query("share", &docs), TopbarQuery::Share);
        assert_eq!(run_topbar_query("pepper", &docs), TopbarQuery::Pepper);
        assert_eq!(
            run_topbar_query("vault", &docs),
            TopbarQuery::Hit {
                title: "Write the vault spec".to_string(),
                object_id: "obj-spec".to_string(),
                block_id: None,
            }
        );
        assert_eq!(run_topbar_query("   ", &docs), TopbarQuery::Empty);
    }
}
