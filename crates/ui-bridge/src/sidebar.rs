//! Sprint 51 — space sidebar intents (`SHL.RAL.*.DSK`).
//!
//! Vault access stays on `VaultManager` query / mutation APIs (no direct SQLite).

use db_core::{
    sidebar_bento_section_title, ObjectType, PropertyValue, QueryCapability, SidebarBentoKind,
    VaultError, VaultManager,
};
use editor_block::BlockTreeStateMachine;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

const HOME_PROP: &str = "space_home";
const SHOW_EMPTY_PROP: &str = "show_empty_types";
// Types the person switched on or off in the rail's edit mode (SHL.RAL.020.002).
const RAIL_SHOWN_PROP: &str = "rail_types_shown";
const RAIL_HIDDEN_PROP: &str = "rail_types_hidden";
const PINNED_PROP: &str = "pinned";
const BENTO_LAYOUT_PROP: &str = "bento_layout";
// Saved by builds from before bentos were renamed; still read, never written.
const OLD_BENTO_LAYOUT_PROP: &str = "widget_layout";
const FAVORITE_IDS_KEY: &str = "favorite_ids";

/// Space home landing (`SHL.RAL.210.210` / `110.303` path).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpaceHome {
    Page(String),
    Collection(String),
    LastOpened,
}

impl SpaceHome {
    pub fn as_token(&self) -> String {
        match self {
            Self::Page(id) => format!("page:{id}"),
            Self::Collection(id) => format!("collection:{id}"),
            Self::LastOpened => "last_opened".to_string(),
        }
    }

    pub fn parse(raw: &str) -> Self {
        let raw = raw.trim();
        if let Some(id) = raw.strip_prefix("page:") {
            return Self::Page(id.to_string());
        }
        if let Some(id) = raw.strip_prefix("collection:") {
            return Self::Collection(id.to_string());
        }
        if raw == "last_opened" || raw.is_empty() {
            return Self::LastOpened;
        }
        // Legacy sprint-23 tokens map into page/last-opened for rebinds.
        if let Some(id) = raw.strip_prefix("object:") {
            return Self::Page(id.to_string());
        }
        Self::LastOpened
    }

    pub fn label(&self, vault: &VaultManager) -> String {
        match self {
            Self::Page(id) => {
                let title = vault
                    .get_object(id)
                    .ok()
                    .flatten()
                    .map(|d| d.title().to_string())
                    .unwrap_or_else(|| id.clone());
                format!("home:page:{title}")
            }
            Self::Collection(id) => {
                let title = vault
                    .get_object(id)
                    .ok()
                    .flatten()
                    .map(|d| d.title().to_string())
                    .unwrap_or_else(|| id.clone());
                format!("home:collection:{title}")
            }
            Self::LastOpened => "home:last_opened".to_string(),
        }
    }
}

/// Bento kind for the sidebar board (`SHL.RAL.350.*`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BentoKind {
    Link,
    Tree,
    List,
    CompactList,
    TypeDefault,
    Calendar,
    Board,
    Gallery,
}

impl BentoKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Link => "link",
            Self::Tree => "tree",
            Self::List => "list",
            Self::CompactList => "compact_list",
            Self::TypeDefault => "type_default",
            Self::Calendar => "calendar",
            Self::Board => "board",
            Self::Gallery => "gallery",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim() {
            "link" | "single_link" => Some(Self::Link),
            "tree" => Some(Self::Tree),
            "list" | "short_list" => Some(Self::List),
            "compact_list" => Some(Self::CompactList),
            "type_default" => Some(Self::TypeDefault),
            "calendar" => Some(Self::Calendar),
            "board" | "kanban" => Some(Self::Board),
            "gallery" => Some(Self::Gallery),
            _ => None,
        }
    }

    fn storage_kind(self) -> SidebarBentoKind {
        match self {
            Self::Link | Self::Calendar | Self::Board | Self::Gallery => {
                SidebarBentoKind::SingleLink
            }
            Self::Tree => SidebarBentoKind::Tree,
            Self::List => SidebarBentoKind::ShortList,
            Self::CompactList => SidebarBentoKind::CompactList,
            Self::TypeDefault => SidebarBentoKind::TypeDefault,
        }
    }

    fn layout_token(self) -> Option<&'static str> {
        match self {
            Self::Calendar => Some("calendar"),
            Self::Board => Some("board"),
            Self::Gallery => Some("gallery"),
            _ => None,
        }
    }
}

/// Shell → vault sidebar commands.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "sidebar_intent", rename_all = "snake_case")]
pub enum SidebarIntent {
    SetHome {
        space_id: String,
        home: SpaceHome,
    },
    SetDefaultType {
        space_id: String,
        type_key: String,
    },
    CreateObject {
        type_id: String,
        template_id: Option<String>,
    },
    TogglePin {
        object_id: String,
    },
    ToggleFavorite {
        object_id: String,
    },
    SetBento {
        id: String,
        kind: BentoKind,
        target_id: String,
    },
    ReorderBentos {
        ordered: Vec<String>,
    },
    RemoveBento {
        id: String,
    },
    OpenBin,
    CloseBin,
    RestoreFromBin {
        ids: Vec<String>,
    },
    PurgeFromBin {
        ids: Vec<String>,
    },
    SelectAllBin,
    ToggleBinSelection {
        object_id: String,
    },
    SetShowEmptyTypes {
        show: bool,
    },
    SetRailTypeShown {
        type_key: String,
        shown: bool,
    },
    DeleteSpace {
        space_id: String,
        confirm: bool,
    },
    /// Confirm token is the typed space name when `confirm` is true.
    DeleteSpaceNamed {
        space_id: String,
        typed_name: String,
    },
    DropBlocks {
        target_object_id: String,
        block_ids: Vec<String>,
    },
    SetCreateSearch {
        query: String,
    },
    SetSidebarMode {
        mode: String,
    },
    OpenBento {
        bento_id: String,
    },
    BentoFromOpenObject,
    BentoFromDrop {
        object_id: String,
    },
    CycleBentoLayout {
        bento_id: String,
    },
    /// Pick a bento's layout from its appearance menu (SHL.BNT.410.101).
    SetBentoLayout {
        bento_id: String,
        kind: BentoKind,
    },
    SetBentosEditOpen {
        open: bool,
    },
    MoveSidebarSection {
        source_id: String,
        target_id: String,
    },
    SetSidebarSectionHidden {
        section_id: String,
        hidden: bool,
    },
    MoveSidebarBento {
        source_id: String,
        target_id: String,
    },
}

/// Template id that `SidebarIntent::CreateObject` reads as "start blank" (CVS.SCM.400.102).
pub const BLANK_TEMPLATE_ID: &str = "blank";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SidebarSectionSlot {
    pub id: String,
    pub title: String,
    pub visible: bool,
}

/// Reactive sidebar session projected into `SidebarUiBridge`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct SidebarSession {
    pub space_id: String,
    pub home_label: String,
    pub show_empty_types: bool,
    pub create_menu_open: bool,
    pub create_search: String,
    pub create_type_key: String,
    pub create_template_id: String,
    pub create_result_id: String,
    pub create_used_template: bool,
    pub bin_open: bool,
    pub bin_selected_csv: String,
    pub bin_digest: String,
    pub types_digest: String,
    pub pins_csv: String,
    pub favorites_csv: String,
    pub recent_csv: String,
    pub bentos_digest: String,
    pub bento_kinds_digest: String,
    pub opened_bento: String,
    pub sidebar_mode: String,
    pub delete_confirm_open: bool,
    pub delete_space_result: String,
    pub drop_digest: String,
    pub last_error: String,
    pub default_type_key: String,
    pub bentos_edit_open: bool,
    pub sections_digest: String,
    pub section_slots: Vec<SidebarSectionSlot>,
    pub hidden_sections: Vec<SidebarSectionSlot>,
}

impl SidebarSession {
    pub fn refresh(&mut self, vault: &VaultManager, space_id: &str) {
        self.space_id = space_id.to_string();
        self.home_label = read_home(vault, space_id).label(vault);
        self.show_empty_types = read_show_empty(vault, space_id);
        self.default_type_key = vault
            .space_default_type(space_id)
            .map(|t| t.canonical_name().to_string())
            .unwrap_or_else(|_| "note".to_string());
        self.sidebar_mode = vault
            .sidebar_view_mode(space_id)
            .map(|m| m.as_token().to_string())
            .unwrap_or_else(|_| "bentos".to_string());

        let capability = QueryCapability::owner();
        let docs = vault
            .query_objects(space_id, None, &[], Some(&capability))
            .unwrap_or_default();

        let mut pins = Vec::new();
        let mut recent = Vec::new();
        for doc in &docs {
            if matches!(
                doc.public_properties.get(PINNED_PROP),
                Some(PropertyValue::Boolean(true))
            ) {
                pins.push(doc.title().to_string());
            }
            recent.push((doc.updated_at, doc.title().to_string(), doc.id.clone()));
        }
        pins.sort();
        self.pins_csv = pins.join(",");
        recent.sort_by(|a, b| b.0.cmp(&a.0).then(a.2.cmp(&b.2)));
        self.recent_csv = recent
            .into_iter()
            .take(12)
            .map(|(_, title, _)| title)
            .collect::<Vec<_>>()
            .join(",");

        let fav_ids = vault.list_favorite_ids(space_id).unwrap_or_default();
        let mut fav_titles = Vec::new();
        for id in &fav_ids {
            if let Ok(Some(doc)) = vault.get_object(id) {
                fav_titles.push(doc.title().to_string());
            }
        }
        self.favorites_csv = fav_titles.join(",");

        self.types_digest = types_digest(vault, space_id, self.show_empty_types);
        self.bin_digest = bin_digest(vault, space_id, &self.bin_selected_csv);
        refresh_bentos(self, vault, space_id);
        self.sections_digest = vault
            .sidebar_sections_summary(space_id)
            .unwrap_or_else(|_| "order:|hidden:".to_string());
        let slots = vault.sidebar_section_slots(space_id).unwrap_or_default();
        let mut all_slots = Vec::new();
        let mut hidden = Vec::new();
        for (id, shown) in slots {
            let title = sidebar_bento_section_title(&id).to_string();
            let row = SidebarSectionSlot {
                id: id.clone(),
                title,
                visible: shown,
            };
            if !shown {
                hidden.push(row.clone());
            }
            all_slots.push(row);
        }
        self.section_slots = all_slots;
        self.hidden_sections = hidden;
    }
}

fn types_digest(vault: &VaultManager, space_id: &str, show_empty: bool) -> String {
    let types = vault.list_types_with_counts(space_id).unwrap_or_default();
    let mut shown = Vec::new();
    let mut empty = Vec::new();
    for (layout, count) in types {
        let key = layout.object_type.canonical_name().to_string();
        if count == 0 {
            empty.push(key.clone());
            if show_empty {
                shown.push(format!("{key}:0"));
            }
        } else {
            shown.push(format!("{key}:{count}"));
        }
    }
    shown.sort();
    empty.sort();
    format!(
        "show-empty:{}|shown:{}|empty:{}",
        if show_empty { 1 } else { 0 },
        shown.join(","),
        empty.join(",")
    )
}

fn bin_digest(vault: &VaultManager, space_id: &str, selected_csv: &str) -> String {
    let items = vault.list_bin_items(space_id).unwrap_or_default();
    let titles = items
        .iter()
        .map(|e| e.object_title.clone())
        .collect::<Vec<_>>()
        .join(",");
    let selected = selected_csv
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "count:{}|titles:{}|selected:{}",
        items.len(),
        titles,
        selected
    )
}

fn refresh_bentos(session: &mut SidebarSession, vault: &VaultManager, space_id: &str) {
    let bentos = vault.list_sidebar_bentos(space_id).unwrap_or_default();
    let mut kinds = Vec::new();
    let mut rows = Vec::new();
    for w in &bentos {
        let layout = bento_layout(vault, &w.id);
        let kind = layout
            .as_deref()
            .and_then(BentoKind::parse)
            .unwrap_or(match w.kind {
                SidebarBentoKind::SingleLink => BentoKind::Link,
                SidebarBentoKind::Tree => BentoKind::Tree,
                SidebarBentoKind::ShortList => BentoKind::List,
                SidebarBentoKind::CompactList => BentoKind::CompactList,
                SidebarBentoKind::TypeDefault => BentoKind::TypeDefault,
            });
        kinds.push(kind.as_str().to_string());
        rows.push(format!("{}:{}:{}", w.id, kind.as_str(), w.target));
    }
    session.bento_kinds_digest = format!("ready:{}", kinds.join(","));
    session.bentos_digest = rows.join("|");
}

/// The id for a bento made from an object, reusing one saved under the old name.
fn saved_bento_id(vault: &VaultManager, way: &str, object_id: &str) -> Result<String, VaultError> {
    let old = format!("widget-{way}-{object_id}");
    if vault.get_object(&old)?.is_some() {
        Ok(old)
    } else {
        Ok(format!("bento-{way}-{object_id}"))
    }
}

fn bento_layout(vault: &VaultManager, bento_id: &str) -> Option<String> {
    let doc = vault.get_object(bento_id).ok().flatten()?;
    let saved = doc
        .public_properties
        .get(BENTO_LAYOUT_PROP)
        .or_else(|| doc.public_properties.get(OLD_BENTO_LAYOUT_PROP));
    match saved {
        Some(PropertyValue::Text(s)) if !s.is_empty() => Some(s.clone()),
        _ => None,
    }
}

fn ensure_space_meta(vault: &VaultManager, space_id: &str) -> Result<String, VaultError> {
    let fav = vault.ensure_favorites_object(space_id)?;
    Ok(fav.id)
}

fn read_home(vault: &VaultManager, space_id: &str) -> SpaceHome {
    let Ok(id) = ensure_space_meta(vault, space_id) else {
        return SpaceHome::LastOpened;
    };
    let Ok(Some(doc)) = vault.get_object(&id) else {
        return SpaceHome::LastOpened;
    };
    match doc.public_properties.get(HOME_PROP) {
        Some(PropertyValue::Text(s)) => SpaceHome::parse(s),
        _ => SpaceHome::LastOpened,
    }
}

fn write_home(vault: &VaultManager, space_id: &str, home: &SpaceHome) -> Result<(), VaultError> {
    let id = ensure_space_meta(vault, space_id)?;
    vault.set_typed_property(&id, HOME_PROP, PropertyValue::Text(home.as_token()), true)?;
    Ok(())
}

fn read_show_empty(vault: &VaultManager, space_id: &str) -> bool {
    let Ok(id) = ensure_space_meta(vault, space_id) else {
        return false;
    };
    let Ok(Some(doc)) = vault.get_object(&id) else {
        return false;
    };
    matches!(
        doc.public_properties.get(SHOW_EMPTY_PROP),
        Some(PropertyValue::Boolean(true))
    )
}

fn write_show_empty(vault: &VaultManager, space_id: &str, show: bool) -> Result<(), VaultError> {
    let id = ensure_space_meta(vault, space_id)?;
    vault.set_typed_property(&id, SHOW_EMPTY_PROP, PropertyValue::Boolean(show), true)?;
    Ok(())
}

/// The types a person switched on and off in this space's rail.
pub(crate) fn rail_type_choices(
    vault: &VaultManager,
    space_id: &str,
) -> (BTreeSet<String>, BTreeSet<String>) {
    let doc = ensure_space_meta(vault, space_id)
        .ok()
        .and_then(|id| vault.get_object(&id).ok().flatten());
    let read = |prop: &str| match doc.as_ref().and_then(|d| d.public_properties.get(prop)) {
        Some(PropertyValue::MultiSelect(keys)) => keys.iter().cloned().collect(),
        _ => BTreeSet::new(),
    };
    (read(RAIL_SHOWN_PROP), read(RAIL_HIDDEN_PROP))
}

fn write_rail_type(
    vault: &VaultManager,
    space_id: &str,
    type_key: &str,
    shown: bool,
) -> Result<(), VaultError> {
    let (mut on, mut off) = rail_type_choices(vault, space_id);
    on.remove(type_key);
    off.remove(type_key);
    if shown {
        on.insert(type_key.to_string());
    } else {
        off.insert(type_key.to_string());
    }
    let id = ensure_space_meta(vault, space_id)?;
    for (prop, keys) in [(RAIL_SHOWN_PROP, on), (RAIL_HIDDEN_PROP, off)] {
        vault.set_typed_property(
            &id,
            prop,
            PropertyValue::MultiSelect(keys.into_iter().collect()),
            true,
        )?;
    }
    Ok(())
}

fn remove_favorite(
    vault: &VaultManager,
    space_id: &str,
    object_id: &str,
) -> Result<(), VaultError> {
    let fav_id = ensure_space_meta(vault, space_id)?;
    let mut ids = vault.list_favorite_ids(space_id)?;
    ids.retain(|id| id != object_id);
    vault.set_typed_property(
        &fav_id,
        FAVORITE_IDS_KEY,
        PropertyValue::MultiSelect(ids),
        true,
    )?;
    Ok(())
}

fn is_favorite(vault: &VaultManager, space_id: &str, object_id: &str) -> bool {
    vault
        .list_favorite_ids(space_id)
        .unwrap_or_default()
        .iter()
        .any(|id| id == object_id)
}

fn is_pinned(vault: &VaultManager, object_id: &str) -> bool {
    vault
        .get_object(object_id)
        .ok()
        .flatten()
        .is_some_and(|doc| {
            matches!(
                doc.public_properties.get(PINNED_PROP),
                Some(PropertyValue::Boolean(true))
            )
        })
}

fn selected_set(csv: &str) -> BTreeSet<String> {
    csv.split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect()
}

fn selected_csv(set: &BTreeSet<String>) -> String {
    set.iter().cloned().collect::<Vec<_>>().join(",")
}

/// Apply one sidebar intent; updates `session` projection fields.
pub fn apply_sidebar_intent(
    vault: &mut VaultManager,
    session: &mut SidebarSession,
    intent: &SidebarIntent,
    active_object_id: Option<&str>,
) -> Result<(), VaultError> {
    let space_id = if session.space_id.is_empty() {
        "space-personal-vault".to_string()
    } else {
        session.space_id.clone()
    };

    match intent {
        SidebarIntent::SetHome { space_id, home } => {
            write_home(vault, space_id, home)?;
            session.home_label = home.label(vault);
        }
        SidebarIntent::SetDefaultType { space_id, type_key } => {
            let target_space = if space_id.is_empty() {
                session.space_id.as_str()
            } else {
                space_id.as_str()
            };
            if let Some(type_doc) = vault.type_object_by_key(target_space, type_key)? {
                vault.set_space_default_type(target_space, &type_doc.id)?;
                session.default_type_key = vault
                    .space_default_type(target_space)?
                    .canonical_name()
                    .to_string();
            }
        }
        SidebarIntent::CreateObject {
            type_id,
            template_id,
        } => {
            let type_key = type_id.trim();
            let type_key = if type_key.is_empty() {
                session.default_type_key.as_str()
            } else {
                type_key
            };
            // CVS.SCM.400.102 — "blank" asks for an empty object: no template at all,
            // not even the type's default.
            let blank = template_id.as_deref().map(str::trim) == Some(BLANK_TEMPLATE_ID);
            let template = template_id
                .as_ref()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty() && s != BLANK_TEMPLATE_ID)
                .or_else(|| {
                    if blank {
                        return None;
                    }
                    vault
                        .default_template_id(&space_id, type_key)
                        .ok()
                        .flatten()
                })
                .or_else(|| {
                    if blank {
                        return None;
                    }
                    // Fall back to the type object's `default_template_id` property
                    // when the install row is empty (sprint 38/44 schema path).
                    let type_doc = vault
                        .type_object_by_key(&space_id, type_key)
                        .ok()
                        .flatten()?;
                    match type_doc.public_properties.get("default_template_id") {
                        Some(PropertyValue::Text(s)) if !s.is_empty() => Some(s.clone()),
                        _ => None,
                    }
                });
            let obj_type = vault.resolve_type_from_key(&space_id, type_key);
            let create_title = if matches!(obj_type, ObjectType::Note) {
                String::new()
            } else {
                format!("Untitled {type_key}")
            };
            let doc = if let Some(template_id) = template.as_deref() {
                session.create_used_template = true;
                session.create_template_id = template_id.to_string();
                let made = vault.create_object_from_type_template(
                    &space_id,
                    template_id,
                    Some(create_title.as_str()),
                )?;
                crate::templates::copy_template_blocks(vault, template_id, &made.id)?;
                made
            } else {
                session.create_used_template = false;
                session.create_template_id.clear();
                vault.create_object(&space_id, obj_type, &create_title, None)?
            };
            session.create_result_id = doc.id.clone();
            session.create_type_key = type_key.to_string();
            session.create_menu_open = false;
        }
        SidebarIntent::TogglePin { object_id } => {
            let next = !is_pinned(vault, object_id);
            vault.set_object_property(
                object_id,
                PINNED_PROP,
                "checkbox",
                if next { "true" } else { "false" },
                true,
            )?;
        }
        SidebarIntent::ToggleFavorite { object_id } => {
            if is_favorite(vault, &space_id, object_id) {
                remove_favorite(vault, &space_id, object_id)?;
            } else {
                vault.add_favorite(&space_id, object_id)?;
            }
        }
        SidebarIntent::SetBento {
            id,
            kind,
            target_id,
        } => {
            let title = vault
                .get_object(target_id)
                .ok()
                .flatten()
                .map(|d| d.title().to_string())
                .unwrap_or_else(|| kind.as_str().to_string());
            let order = vault.list_sidebar_bentos(&space_id)?.len() as i64;
            vault.upsert_sidebar_bento(
                &space_id,
                id,
                &title,
                kind.storage_kind(),
                target_id,
                order,
            )?;
            if let Some(layout) = kind.layout_token() {
                let _ = vault.set_typed_property(
                    id,
                    BENTO_LAYOUT_PROP,
                    PropertyValue::Text(layout.to_string()),
                    true,
                );
            }
        }
        SidebarIntent::ReorderBentos { ordered } => {
            let existing = vault.list_sidebar_bentos(&space_id)?;
            for (index, id) in ordered.iter().enumerate() {
                if let Some(w) = existing.iter().find(|w| &w.id == id) {
                    vault.upsert_sidebar_bento(
                        &space_id,
                        &w.id,
                        &w.title,
                        w.kind,
                        &w.target,
                        index as i64,
                    )?;
                }
            }
        }
        SidebarIntent::RemoveBento { id } => {
            let _ = vault.move_object_to_bin(id);
            let _ = vault.purge_object_from_bin(id);
        }
        SidebarIntent::OpenBin => {
            session.bin_open = true;
        }
        SidebarIntent::CloseBin => {
            session.bin_open = false;
        }
        SidebarIntent::RestoreFromBin { ids } => {
            for id in ids {
                let _ = vault.restore_object_from_bin(id);
            }
            let mut selected = selected_set(&session.bin_selected_csv);
            for id in ids {
                selected.remove(id);
            }
            session.bin_selected_csv = selected_csv(&selected);
        }
        SidebarIntent::PurgeFromBin { ids } => {
            for id in ids {
                let _ = vault.purge_object_from_bin(id);
            }
            let mut selected = selected_set(&session.bin_selected_csv);
            for id in ids {
                selected.remove(id);
            }
            session.bin_selected_csv = selected_csv(&selected);
        }
        SidebarIntent::SelectAllBin => {
            let items = vault.list_bin_items(&space_id)?;
            let selected = selected_set(&session.bin_selected_csv);
            // Ticking the header again, with everything ticked, clears it.
            session.bin_selected_csv = if items.iter().all(|e| selected.contains(&e.object_id)) {
                String::new()
            } else {
                items
                    .into_iter()
                    .map(|e| e.object_id)
                    .collect::<Vec<_>>()
                    .join(",")
            };
            session.bin_open = true;
        }
        SidebarIntent::ToggleBinSelection { object_id } => {
            let mut selected = selected_set(&session.bin_selected_csv);
            if !selected.remove(object_id) {
                selected.insert(object_id.clone());
            }
            session.bin_selected_csv = selected_csv(&selected);
        }
        SidebarIntent::SetShowEmptyTypes { show } => {
            write_show_empty(vault, &space_id, *show)?;
            session.show_empty_types = *show;
        }
        SidebarIntent::SetRailTypeShown { type_key, shown } => {
            write_rail_type(vault, &space_id, type_key, *shown)?;
        }
        SidebarIntent::DeleteSpace { space_id, confirm } => {
            if !*confirm {
                session.delete_confirm_open = true;
                session.delete_space_result = "confirm_required".to_string();
            } else {
                // Prefer typed-name path when confirm is true without a name —
                // treat as confirmed only when the space still exists and we
                // can read its profile name.
                let name = vault
                    .space_profile(space_id)
                    .map(|p| p.name)
                    .unwrap_or_default();
                let deleted = vault.try_delete_space(space_id, &name)?;
                session.delete_confirm_open = false;
                session.delete_space_result = if deleted {
                    "deleted".to_string()
                } else {
                    "refused".to_string()
                };
            }
        }
        SidebarIntent::DeleteSpaceNamed {
            space_id,
            typed_name,
        } => {
            let deleted = vault.try_delete_space(space_id, typed_name)?;
            session.delete_confirm_open = false;
            session.delete_space_result = if deleted {
                "deleted".to_string()
            } else {
                "refused".to_string()
            };
        }
        SidebarIntent::DropBlocks {
            target_object_id,
            block_ids,
        } => {
            let Some(source_id) = active_object_id
                .map(str::to_string)
                .filter(|s| !s.is_empty())
            else {
                session.drop_digest = "missing_source".to_string();
                session.refresh(vault, &space_id);
                return Ok(());
            };
            let source_doc = vault
                .get_object(&source_id)?
                .ok_or_else(|| VaultError::ObjectNotFound(source_id.clone()))?;
            let target_doc = vault
                .get_object(target_object_id)?
                .ok_or_else(|| VaultError::ObjectNotFound(target_object_id.clone()))?;
            let mut source_sm =
                BlockTreeStateMachine::from_automerge_bytes(&source_doc.automerge_bytes)
                    .unwrap_or_else(|_| BlockTreeStateMachine::new());
            let mut target_sm =
                BlockTreeStateMachine::from_automerge_bytes(&target_doc.automerge_bytes)
                    .unwrap_or_else(|_| BlockTreeStateMachine::new());
            let refs: Vec<&str> = block_ids.iter().map(String::as_str).collect();
            let _ = source_sm.move_blocks_to(&refs, &mut target_sm);
            let _ = vault.save_object_automerge_bytes(&source_id, source_sm.to_automerge_bytes());
            let _ =
                vault.save_object_automerge_bytes(target_object_id, target_sm.to_automerge_bytes());
            session.drop_digest = format!(
                "dropped:{}->{}|blocks:{}",
                source_id,
                target_object_id,
                block_ids.join(",")
            );
        }
        SidebarIntent::SetCreateSearch { query } => {
            session.create_search = query.clone();
            session.create_menu_open = true;
        }
        SidebarIntent::SetSidebarMode { mode } => {
            if let Some(parsed) = db_core::SidebarViewMode::from_token(mode) {
                session.sidebar_mode = parsed.as_token().to_string();
                vault.set_sidebar_view_mode(&space_id, parsed)?;
            }
        }
        SidebarIntent::OpenBento { bento_id } => {
            if bento_id.is_empty() {
                let bentos = vault.list_sidebar_bentos(&space_id)?;
                if let Some(first) = bentos.first() {
                    session.opened_bento = vault.open_sidebar_bento(&space_id, &first.id)?;
                }
            } else {
                session.opened_bento = vault.open_sidebar_bento(&space_id, bento_id)?;
            }
        }
        SidebarIntent::BentoFromOpenObject => {
            let Some(object_id) = active_object_id
                .map(str::to_string)
                .filter(|s| !s.is_empty())
            else {
                session.refresh(vault, &space_id);
                return Ok(());
            };
            let bento_id = saved_bento_id(vault, "from", &object_id)?;
            apply_sidebar_intent(
                vault,
                session,
                &SidebarIntent::SetBento {
                    id: bento_id.clone(),
                    kind: BentoKind::Link,
                    target_id: object_id,
                },
                None,
            )?;
            session.opened_bento = format!("from-object:{bento_id}");
        }
        SidebarIntent::BentoFromDrop { object_id } => {
            let bento_id = saved_bento_id(vault, "drop", &object_id)?;
            apply_sidebar_intent(
                vault,
                session,
                &SidebarIntent::SetBento {
                    id: bento_id.clone(),
                    kind: BentoKind::Link,
                    target_id: object_id.clone(),
                },
                None,
            )?;
            session.opened_bento = format!("from-drop:{bento_id}");
        }
        SidebarIntent::CycleBentoLayout { bento_id } => {
            let current = bento_layout(vault, bento_id).unwrap_or_else(|| "calendar".into());
            let next = match current.as_str() {
                "calendar" => "board",
                "board" => "gallery",
                _ => "calendar",
            };
            let _ = vault.set_typed_property(
                bento_id,
                BENTO_LAYOUT_PROP,
                PropertyValue::Text(next.to_string()),
                true,
            );
            session.opened_bento = format!("layout:{next}|stored:{current}");
        }
        SidebarIntent::SetBentoLayout { bento_id, kind } => {
            // Keep the bento's place and target; only its layout changes.
            let bentos = vault.list_sidebar_bentos(&space_id)?;
            if let Some(w) = bentos.iter().find(|w| &w.id == bento_id) {
                vault.upsert_sidebar_bento(
                    &space_id,
                    &w.id,
                    &w.title,
                    kind.storage_kind(),
                    &w.target,
                    w.order,
                )?;
            }
        }
        SidebarIntent::SetBentosEditOpen { open } => {
            session.bentos_edit_open = *open;
        }
        SidebarIntent::MoveSidebarSection {
            source_id,
            target_id,
        } => {
            vault.move_sidebar_section_before(&space_id, source_id, target_id)?;
        }
        SidebarIntent::SetSidebarSectionHidden { section_id, hidden } => {
            vault.set_sidebar_section_hidden(&space_id, section_id, *hidden)?;
        }
        SidebarIntent::MoveSidebarBento {
            source_id,
            target_id,
        } => {
            let bentos = vault.list_sidebar_bentos(&space_id)?;
            if source_id == target_id {
                session.refresh(vault, &space_id);
                return Ok(());
            }
            let mut order: Vec<String> = bentos.iter().map(|w| w.id.clone()).collect();
            if !order.iter().any(|id| id == source_id) || !order.iter().any(|id| id == target_id) {
                session.refresh(vault, &space_id);
                return Ok(());
            }
            order.retain(|id| id != source_id);
            let insert_at = order
                .iter()
                .position(|id| id == target_id)
                .unwrap_or(order.len());
            order.insert(insert_at, source_id.clone());
            apply_sidebar_intent(
                vault,
                session,
                &SidebarIntent::ReorderBentos { ordered: order },
                active_object_id,
            )?;
            session.refresh(vault, &space_id);
            return Ok(());
        }
    }

    session.refresh(vault, &space_id);
    Ok(())
}
