//! Zone 3 top bar: navigation stack and vault-backed search palette (sprint 54).

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use db_core::{QueryCapability, VaultManager};
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};
use tokio::sync::mpsc;
use ui_bridge::{apply_search_intent, SearchIntent, SearchPaletteState, SyncPillStatus, UiIntent};

use crate::{
    CentralShell, CentralUiBridge, TitleMenuBridge, UiAllObjectRow, UiNotification, UiObjectCard,
    UiSearchHit,
};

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

thread_local! {
    /// SHL.TOP.120.101 — the live vault that the top bar search and the Ctrl+K palette
    /// query. Set once by [`wire_topbar_search`] when the shell opens a vault.
    static LIVE_SEARCH_VAULT: RefCell<Option<Arc<Mutex<VaultManager>>>> = const { RefCell::new(None) };
}

/// SHL.TOP.120.101 / SHL.TOP.120.201 — point the top bar search and the Ctrl+K palette
/// at the live vault, so both run full-text search over notes, tasks and block text.
/// Call on the Slint UI thread once the vault is open; it works before or after
/// [`install_topbar`].
pub fn wire_topbar_search(vault: Arc<Mutex<VaultManager>>) {
    LIVE_SEARCH_VAULT.with(|slot| *slot.borrow_mut() = Some(vault));
}

/// Runs `f` against the vault search should use: the one handed to
/// [`install_topbar_with_vault`] (tests), else the live vault, else nothing.
fn with_search_vault<R>(
    pinned: Option<&VaultManager>,
    f: impl FnOnce(&VaultManager) -> R,
) -> Option<R> {
    if let Some(vault) = pinned {
        return Some(f(vault));
    }
    let live = LIVE_SEARCH_VAULT.with(|slot| slot.borrow().clone())?;
    let guard = match live.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    Some(f(&guard))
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

/// What a search row shows beside its title: the type name ("Task", "Note", …),
/// as Anytype does, and whether the task is done (CVS.BLK.140.006 strikes it).
#[derive(Debug, Clone, Default)]
struct HitMeta {
    type_name: String,
    done: bool,
    /// When the object was last edited (ms), and the date header it lists under.
    edited: i64,
    group: String,
}

/// The date header for an object edited at `edited` (ms), seen at `now`.
fn date_group(edited: i64, now: i64) -> &'static str {
    const DAY: i64 = 86_400_000;
    match now / DAY - edited / DAY {
        ..=0 => "Edited today",
        1..=7 => "Previous 7 days",
        8..=30 => "Previous 30 days",
        _ => "Older",
    }
}

/// Date headers for the recent list, newest first. Filtered by the chosen type.
fn group_recents(
    vault: &VaultManager,
    type_filter: &str,
    hits: Vec<ui_bridge::PaletteHit>,
    names: Vec<HitMeta>,
) -> (Vec<ui_bridge::PaletteHit>, Vec<HitMeta>) {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64);
    let mut rows = Vec::new();
    for (hit, mut meta) in hits.into_iter().zip(names) {
        if let Ok(Some(doc)) = vault.get_object(&hit.object_id) {
            if !type_filter.is_empty() && doc.object_type.canonical_name() != type_filter {
                continue;
            }
            meta.edited = doc.updated_at;
            meta.group = date_group(doc.updated_at, now).into();
        }
        rows.push((hit, meta));
    }
    rows.sort_by_key(|(_, meta)| std::cmp::Reverse(meta.edited));
    rows.into_iter().unzip()
}

/// Type name and done state for each hit.
fn hit_type_names(vault: &VaultManager, state: &SearchPaletteState) -> Vec<HitMeta> {
    let mut cache: Vec<(String, String)> = Vec::new();
    state
        .hits
        .iter()
        .map(|hit| {
            let Ok(Some(doc)) = vault.get_object(&hit.object_id) else {
                return HitMeta::default();
            };
            let done = ui_bridge::object_is_done(&doc);
            let key = format!("{}\t{}", hit.space_id, doc.object_type.canonical_name());
            if let Some((_, name)) = cache.iter().find(|(k, _)| *k == key) {
                return HitMeta {
                    type_name: name.clone(),
                    done,
                    ..HitMeta::default()
                };
            }
            let name = vault
                .get_type_layout_config(&hit.space_id, &doc.object_type)
                .ok()
                .flatten()
                .map(|layout| layout.singular_name)
                .unwrap_or_default();
            cache.push((key, name.clone()));
            HitMeta {
                type_name: name,
                done,
                ..HitMeta::default()
            }
        })
        .collect()
}

fn publish_palette(window: &CentralShell, state: &SearchPaletteState, meta: &[HitMeta]) {
    let bridge = window.global::<CentralUiBridge>();
    bridge.set_search_palette_open(state.open);
    bridge.set_search_palette_query(SharedString::from(state.query.as_str()));
    bridge.set_search_palette_section(SharedString::from(if state.query.trim().is_empty() {
        "Recent"
    } else {
        "Objects"
    }));
    bridge.set_search_palette_selected(state.selected as i32);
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
            type_name: SharedString::from(
                meta.get(idx).map(|m| m.type_name.as_str()).unwrap_or(""),
            ),
            done: meta.get(idx).is_some_and(|m| m.done),
            // Only the first row under a header carries it.
            group: SharedString::from(match meta.get(idx) {
                Some(m) if idx == 0 || meta[idx - 1].group != m.group => m.group.as_str(),
                _ => "",
            }),
            selected: idx == state.selected,
        })
        .collect();
    bridge.set_search_hits(ModelRc::new(VecModel::from(rows)));
    if state.query.trim().is_empty() {
        return;
    }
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
    } else {
        bridge.set_search_hit_id(SharedString::from(""));
        bridge.set_search_results_label(SharedString::from("No matches"));
    }
    if state.network_settings_open {
        bridge.set_settings_modal_open(true);
    }
}

/// Recently opened objects for the empty search window (Anytype lists these first).
fn recent_hits(bridge: &CentralUiBridge) -> (Vec<ui_bridge::PaletteHit>, Vec<HitMeta>) {
    let model = bridge.get_recent_objects();
    let mut hits = Vec::new();
    let mut names = Vec::new();
    for index in 0..model.row_count().min(12) {
        let Some(row) = model.row_data(index) else {
            continue;
        };
        if row.id.is_empty()
            || hits
                .iter()
                .any(|h: &ui_bridge::PaletteHit| h.object_id == row.id.as_str())
        {
            continue;
        }
        hits.push(ui_bridge::PaletteHit {
            object_id: row.id.to_string(),
            title: row.title.to_string(),
            snippet: String::new(),
            block_id: None,
            space_id: row.space_id.to_string(),
            score: 0.0,
            is_title_hit: true,
        });
        names.push(HitMeta {
            type_name: row.type_name.to_string(),
            done: row.is_done,
            ..HitMeta::default()
        });
    }
    (hits, names)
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
            let searched = with_search_vault(vault, |vault| {
                let mut state = palette.borrow_mut();
                state.open = true;
                let _ = apply_search_intent(
                    vault,
                    &mut state,
                    SearchIntent::SetQuery(query.to_string()),
                    &QueryCapability::owner(),
                );
                hit_type_names(vault, &state)
            });
            if let Some(names) = searched {
                let state = palette.borrow();
                publish_palette(window, &state, &names);
                if state.hits.is_empty() {
                    // FTS found nothing; keep the title match from the current list.
                    bridge.set_search_hit_id(SharedString::from(object_id.as_str()));
                    bridge.set_search_results_label(SharedString::from(title.as_str()));
                }
            } else {
                bridge.set_search_hit_id(SharedString::from(object_id.as_str()));
                bridge.set_search_results_label(SharedString::from(title.as_str()));
            }
        }
        TopbarQuery::Empty => {
            let searched = with_search_vault(vault, |vault| {
                let mut state = palette.borrow_mut();
                state.open = !query.trim().is_empty();
                let _ = apply_search_intent(
                    vault,
                    &mut state,
                    SearchIntent::SetQuery(query.to_string()),
                    &QueryCapability::owner(),
                );
                hit_type_names(vault, &state)
            });
            if let Some(names) = searched {
                publish_palette(window, &palette.borrow(), &names);
            } else {
                bridge.set_search_hit_id(SharedString::from(""));
                bridge.set_search_results_label(SharedString::from(if query.trim().is_empty() {
                    ""
                } else {
                    "No matches"
                }));
            }
        }
    }
}

/// SHL.TOP.120.301 — re-run the search window as the query or a filter changes.
/// Unlike Enter in the top bar, typing never runs command words like "new".
/// An empty query lists recently opened objects.
fn refresh_palette(
    window: &CentralShell,
    vault: Option<&VaultManager>,
    palette: &Rc<RefCell<SearchPaletteState>>,
    intent: SearchIntent,
) {
    let bridge = window.global::<CentralUiBridge>();
    let searched = with_search_vault(vault, |vault| {
        let mut state = palette.borrow_mut();
        state.open = true;
        let _ = apply_search_intent(vault, &mut state, intent.clone(), &QueryCapability::owner());
        hit_type_names(vault, &state)
    });
    let mut state = palette.borrow_mut();
    let names = match searched {
        Some(names) => names,
        None => {
            // No vault (unit tests): rank titles in the lists already on screen.
            if let SearchIntent::SetQuery(query) = &intent {
                state.query = query.clone();
            }
            state.open = true;
            state.selected = 0;
            let needle = state.query.trim().to_lowercase();
            state.hits = collect_docs(&bridge)
                .into_iter()
                .filter(|doc| !needle.is_empty() && doc.title.to_lowercase().contains(&needle))
                .map(|doc| ui_bridge::PaletteHit {
                    object_id: doc.object_id,
                    snippet: doc.title.clone(),
                    title: doc.title,
                    block_id: None,
                    space_id: doc.space_id,
                    score: 0.0,
                    is_title_hit: true,
                })
                .collect();
            Vec::new()
        }
    };
    if state.query.trim().is_empty() {
        let (mut hits, mut recent_names) = recent_hits(&bridge);
        let filter = state.filter_type.clone();
        if let Some((h, n)) = with_search_vault(vault, |vault| {
            group_recents(vault, &filter, hits.clone(), recent_names.clone())
        }) {
            (hits, recent_names) = (h, n);
        }
        state.hits = hits;
        state.selected = 0;
        publish_palette(window, &state, &recent_names);
        return;
    }
    let mut names = names;
    push_command_hits(&mut state, &mut names);
    publish_palette(window, &state, &names);
}

thread_local! {
    /// Installed plugins' Ctrl+K commands: `(plugin id, command id, title)`.
    static PALETTE_COMMANDS: RefCell<Vec<(String, String, String)>> = const { RefCell::new(Vec::new()) };
}

/// Sets the plugin commands the Ctrl+K window offers (CNTRL-F-050: "Connect a bank").
/// Call on the Slint UI thread whenever installed plugins change.
pub fn set_palette_commands(commands: Vec<(String, String, String)>) {
    PALETTE_COMMANDS.with(|slot| *slot.borrow_mut() = commands);
}

/// Adds a row for each plugin command whose title has the query in it. Its id is
/// `cmd:<plugin-id>/<command-id>`, which the window runs instead of opening an object.
fn push_command_hits(state: &mut SearchPaletteState, names: &mut Vec<HitMeta>) {
    let needle = state.query.trim().to_lowercase();
    if needle.is_empty() {
        return;
    }
    names.resize(state.hits.len(), HitMeta::default());
    PALETTE_COMMANDS.with(|slot| {
        for (plugin, command, title) in slot.borrow().iter() {
            if !title.to_lowercase().contains(&needle) {
                continue;
            }
            state.hits.push(ui_bridge::PaletteHit {
                object_id: format!("cmd:{plugin}/{command}"),
                title: title.clone(),
                snippet: String::new(),
                block_id: None,
                space_id: String::new(),
                score: 0.0,
                is_title_hit: true,
            });
            names.push(HitMeta {
                type_name: "Command".into(),
                done: false,
                ..HitMeta::default()
            });
        }
    });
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

fn read_place(window: &CentralShell) -> NavPlace {
    let bridge = window.global::<CentralUiBridge>();
    let views = window.global::<crate::ViewsUiBridge>();
    let view_mode = bridge.get_active_view_mode().to_string();
    let object_id = if view_mode == "object_editor" {
        bridge.get_active_object().id.to_string()
    } else if view_mode == "query_view" && !views.get_page_kind().is_empty() {
        // A type's or a property's own page.
        views.get_owner_id().to_string()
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

/// SHL.TOP.110.101 — sets the breadcrumb trail and its display split: everything
/// before the last " / " is the muted parent part, the last crumb is the current one.
pub fn set_breadcrumb(bridge: &CentralUiBridge, trail: &str) {
    let (parent, current) = split_breadcrumb(trail);
    bridge.set_breadcrumb_trail(SharedString::from(trail));
    bridge.set_breadcrumb_parent(SharedString::from(parent));
    bridge.set_breadcrumb_current(SharedString::from(current));
}

/// Joins crumb labels; an object with no title yet reads "Untitled".
pub fn breadcrumb_trail<'a>(labels: impl Iterator<Item = &'a str>) -> String {
    labels
        .map(|l| if l.trim().is_empty() { "Untitled" } else { l })
        .collect::<Vec<_>>()
        .join(" / ")
}

/// Splits "A / B / C" into ("A / B", "C"); a single crumb has no parent.
pub fn split_breadcrumb(trail: &str) -> (&str, &str) {
    match trail.rfind(" / ") {
        Some(at) => (&trail[..at], &trail[at + 3..]),
        None => ("", trail),
    }
}

fn apply_place(window: &CentralShell, place: &NavPlace) {
    let bridge = window.global::<CentralUiBridge>();
    bridge.set_nav_suppress(true);
    bridge.set_active_view_mode(SharedString::from(place.view_mode.as_str()));
    bridge.set_selected_type_key(SharedString::from(place.type_key.as_str()));
    set_breadcrumb(&bridge, place.breadcrumb.as_str());
    let mut card = bridge.get_active_object();
    card.id = if place.view_mode == "object_editor" {
        SharedString::from(place.object_id.as_str())
    } else {
        SharedString::new()
    };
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
    } else if place.view_mode == "query_view" && !place.object_id.is_empty() {
        UiIntent::OpenSchemaPage {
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
    let next = read_place(window);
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
        read_place(window)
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
    crate::find_ui::install_find(window);

    // SHL.TTL.115.101 — close an object tab. Closing the open object's tab opens the
    // tab that took its place, or goes back to the list when none is left.
    let weak = window.as_weak();
    window.global::<CentralUiBridge>().on_close_tab(move |id| {
        let Some(win) = weak.upgrade() else {
            return;
        };
        let bridge = win.global::<CentralUiBridge>();
        let tabs: Vec<_> = bridge.get_object_tabs().iter().collect();
        let Some(at) = tabs.iter().position(|tab| tab.id == id) else {
            return;
        };
        let mut closed: Vec<_> = bridge.get_closed_tab_ids().iter().collect();
        closed.push(id.clone());
        bridge.set_closed_tab_ids(ModelRc::new(VecModel::from(closed)));
        let mut left = tabs;
        left.remove(at);
        let neighbour = left
            .get(at)
            .or_else(|| left.last())
            .map(|tab| tab.id.clone());
        bridge.set_object_tabs(ModelRc::new(VecModel::from(left)));
        if bridge.get_active_object().id != id {
            return;
        }
        match neighbour {
            Some(next) if bridge.get_active_view_mode() == "object_editor" => {
                bridge.invoke_open_object(next);
            }
            _ => bridge.set_active_view_mode("query_view".into()),
        }
    });

    // Previous / next object tab, wrapping round.
    let weak = window.as_weak();
    window.global::<TitleMenuBridge>().on_step(move |delta| {
        let Some(win) = weak.upgrade() else {
            return;
        };
        let bridge = win.global::<CentralUiBridge>();
        let tabs = bridge.get_object_tabs();
        let count = tabs.row_count() as i32;
        if count == 0 {
            return;
        }
        let active = bridge.get_active_object().id;
        let at = (0..count).find(|i| tabs.row_data(*i as usize).is_some_and(|t| t.id == active));
        let next = at.map_or(0, |i| (i + delta).rem_euclid(count));
        if let Some(tab) = tabs.row_data(next as usize) {
            bridge.invoke_open_object(tab.id);
        }
    });

    // SHL.NTF.010.001.DSK — mark all notifications read (#943).
    let weak = window.as_weak();
    window
        .global::<CentralUiBridge>()
        .on_mark_all_notifications_read(move || {
            let Some(win) = weak.upgrade() else {
                return;
            };
            let bridge = win.global::<CentralUiBridge>();
            let items = bridge.get_notifications();
            let updated: Vec<UiNotification> = items
                .iter()
                .map(|mut row| {
                    row.unread = false;
                    row
                })
                .collect();
            bridge.set_notifications(ModelRc::new(VecModel::from(updated)));
            bridge.set_unread_notification_count(0);
        });

    // SHL.NTF.310.001.DSK — open a notification row and mark it read (#943).
    let weak = window.as_weak();
    window
        .global::<CentralUiBridge>()
        .on_open_notification(move |id| {
            let Some(win) = weak.upgrade() else {
                return;
            };
            let bridge = win.global::<CentralUiBridge>();
            let items = bridge.get_notifications();
            let mut target_object_id = SharedString::default();
            let mut unread = 0i32;
            let updated: Vec<UiNotification> = items
                .iter()
                .map(|mut row| {
                    if row.id == id {
                        row.unread = false;
                        target_object_id = row.object_id.clone();
                    }
                    if row.unread {
                        unread += 1;
                    }
                    row
                })
                .collect();
            bridge.set_notifications(ModelRc::new(VecModel::from(updated)));
            bridge.set_unread_notification_count(unread);
            if !target_object_id.is_empty() {
                bridge.set_notification_inbox_open(false);
                bridge.invoke_open_object(target_object_id);
            }
        });

    // CVS.QRY.210.101.DSK — refresh All Objects page rows from the live vault (or re-sort loaded rows).
    let weak = window.as_weak();
    let vault_all_objects = vault.clone();
    window
        .global::<CentralUiBridge>()
        .on_refresh_all_objects(move || {
            let Some(win) = weak.upgrade() else {
                return;
            };
            let bridge = win.global::<CentralUiBridge>();
            let space_id = bridge.get_active_space_id().to_string();
            let query = bridge.get_all_objects_query().trim().to_lowercase();
            let type_filter = bridge.get_all_objects_type_filter().to_string();
            let status_filter = bridge.get_all_objects_status_filter().to_string();
            let sort_asc = bridge.get_all_objects_sort_asc();

            let loaded = if space_id.is_empty() {
                None
            } else {
                with_search_vault(vault_all_objects.as_deref(), |v| {
                    v.list_space_objects(&space_id, None, Some(&QueryCapability::owner()))
                        .ok()
                })
                .flatten()
            };

            let mut rows: Vec<UiAllObjectRow> = match loaded {
                Some(docs) => docs
                    .into_iter()
                    .filter(|doc| !doc.object_type.canonical_name().starts_with("system/"))
                    .map(|doc| {
                        let status = doc
                            .public_properties
                            .get("status")
                            .or_else(|| doc.private_properties.get("status"))
                            .and_then(|v| v.as_text())
                            .unwrap_or("")
                            .to_string();
                        let updated_label = chrono::DateTime::from_timestamp_millis(doc.updated_at)
                            .map(|dt| {
                                dt.with_timezone(&chrono::Local)
                                    .format("%b %-d")
                                    .to_string()
                            })
                            .unwrap_or_default();
                        UiAllObjectRow {
                            id: SharedString::from(doc.id.as_str()),
                            title: SharedString::from(doc.title()),
                            type_name: SharedString::from(doc.object_type.display_name()),
                            status: SharedString::from(status.as_str()),
                            owner_initials: SharedString::from("PL"),
                            updated_label: SharedString::from(updated_label.as_str()),
                            selected: false,
                        }
                    })
                    .filter(|row| {
                        (query.is_empty() || row.title.to_lowercase().contains(&query))
                            && (type_filter == "Any" || row.type_name.as_str() == type_filter)
                            && (status_filter == "Any" || row.status.as_str() == status_filter)
                    })
                    .collect(),
                None => {
                    let existing: Vec<UiAllObjectRow> = bridge.get_all_objects().iter().collect();
                    if !existing.is_empty() {
                        existing
                    } else {
                        bridge
                            .get_query_objects()
                            .iter()
                            .map(|card| UiAllObjectRow {
                                id: card.id,
                                title: card.title,
                                type_name: card.type_name,
                                status: card.status,
                                owner_initials: SharedString::from("PL"),
                                updated_label: card.updated_at_label,
                                selected: false,
                            })
                            .collect()
                    }
                }
            };

            rows.sort_by(|a, b| {
                let cmp = a
                    .status
                    .to_lowercase()
                    .cmp(&b.status.to_lowercase())
                    .then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
                if sort_asc {
                    cmp
                } else {
                    cmp.reverse()
                }
            });

            bridge.set_all_objects(ModelRc::new(VecModel::from(rows)));
        });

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
    let vault_palette = vault.clone();
    let palette_query = Rc::clone(&palette);
    bridge.on_palette_query_changed(move |query| {
        let Some(win) = weak.upgrade() else {
            return;
        };
        refresh_palette(
            &win,
            vault_palette.as_deref(),
            &palette_query,
            SearchIntent::SetQuery(query.to_string()),
        );
    });

    let weak = window.as_weak();
    let vault_palette = vault.clone();
    let palette_type = Rc::clone(&palette);
    bridge.on_palette_type_filter_changed(move |type_key| {
        let Some(win) = weak.upgrade() else {
            return;
        };
        refresh_palette(
            &win,
            vault_palette.as_deref(),
            &palette_type,
            SearchIntent::SetTypeFilter(type_key.trim().to_string()),
        );
    });

    let weak = window.as_weak();
    let vault_palette = vault.clone();
    let palette_space = Rc::clone(&palette);
    bridge.on_palette_space_filter_changed(move |space_id| {
        let Some(win) = weak.upgrade() else {
            return;
        };
        refresh_palette(
            &win,
            vault_palette.as_deref(),
            &palette_space,
            SearchIntent::SetSpaceFilter(space_id.trim().to_string()),
        );
    });

    // SHL.TOP.120.401 — "Create note" row: make a note with the typed name and open it.
    let tx = intents.clone();
    bridge.on_palette_create_note(move |title| {
        let title = title.trim();
        if title.is_empty() {
            return;
        }
        if let Some(tx) = tx.as_ref() {
            let _ = tx.try_send(UiIntent::CreateObject {
                type_key: "note".to_string(),
                title: title.to_string(),
                initial_status: None,
            });
        }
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

    /// CNTRL-F-050: installed plugins' commands show as Ctrl+K rows with a `cmd:` id.
    #[test]
    fn palette_lists_plugin_commands_matching_the_query() {
        set_palette_commands(vec![
            (
                "central-plugin-finance".into(),
                "bank.connect-a-bank".into(),
                "Connect a bank".into(),
            ),
            (
                "central-plugin-finance".into(),
                "bank.connections".into(),
                "Connected banks".into(),
            ),
        ]);
        let mut state = SearchPaletteState {
            query: "connect a".into(),
            ..SearchPaletteState::default()
        };
        let mut names = Vec::new();
        push_command_hits(&mut state, &mut names);
        assert_eq!(state.hits.len(), 1);
        assert_eq!(
            state.hits[0].object_id,
            "cmd:central-plugin-finance/bank.connect-a-bank"
        );
        assert_eq!(names[0].type_name, "Command");
        state.query = " ".into();
        push_command_hits(&mut state, &mut names);
        assert_eq!(state.hits.len(), 1);
        set_palette_commands(Vec::new());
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
