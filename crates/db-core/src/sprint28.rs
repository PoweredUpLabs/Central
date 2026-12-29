//! Sprint 28 — view copy, in-view search, calendar drag, graph controls, and property reuse.
//!
//! Sprint 22 owns the filter builder and the first summaries. This module adds manual order,
//! Current user / This object, and spreadsheet export. One collection is an object's primary
//! face in search and in the graph.
//!
//! Object lists are read through [`VaultManager::query_objects`]. Confirming a manual order
//! clears a conflicting sort. Empty values sort last. With no sort, new rows use creation time.

use crate::query_collection::SavedViewRecord;
use crate::types::{
    FilterOperator, FilterPredicate, LibraryPropertyDraft, ObjectDoc, ObjectType, PropertyValue,
    QueryCapability, SelectOptionPill, SortOrder, SortRule,
};
use crate::vault::{VaultError, VaultManager};
use automerge::transaction::Transactable;
use automerge::{AutoCommit, ObjType, ReadDoc, ScalarValue, Value};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

const TARGET_TYPE: &str = "s28_target_type";
const MANUAL_ORDER: &str = "s28_manual_order";
const KANBAN_COVER: &str = "s28_kanban_cover";
const PLAYBACK: &str = "s28_playback";
const OPEN_OBJECT: &str = "s28_open_object";
const LIST_LAYOUT: &str = "s28_list_layout";
const ANCHOR_FILTER: &str = "s28_anchor_filter";
const PRIMARY_COLLECTION: &str = "s28_primary_collection";
const LINK_ORIGIN: &str = "s28_link_origin";
const LINKS: &str = "links";
use crate::store::side_file::{read_side_file, write_side_file, SideFileKey};

const SCOPE_FILE: &str = "sprint28-scopes.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MultiValueEdit {
    Add,
    Remove,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ListPropertyPlace {
    Beside,
    Before,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkOrigin {
    Menu,
    Graph,
}

impl LinkOrigin {
    fn as_str(self) -> &'static str {
        match self {
            Self::Menu => "menu",
            Self::Graph => "graph",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LibraryReuse {
    Property,
    Template,
    View,
}

impl LibraryReuse {
    fn as_str(self) -> &'static str {
        match self {
            Self::Property => "property",
            Self::Template => "template",
            Self::View => "view",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnchorKind {
    CurrentUser,
    ThisObject,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnchorFilter {
    pub property: String,
    pub kind: AnchorKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KanbanCover {
    pub show_cover: bool,
    pub cover_key: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KanbanCard {
    pub object_id: String,
    pub title: String,
    pub cover: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GalleryPlayback {
    pub object_id: String,
    pub kind: String,
    pub playing: bool,
    pub opened_object: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ListPropertyLayout {
    pub keys: Vec<String>,
    pub place: ListPropertyPlace,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListRowFace {
    pub object_id: String,
    pub title: String,
    pub before: Vec<String>,
    pub beside: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DragRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct GraphControls {
    pub type_name: String,
    pub cluster: bool,
    pub neighborhood_id: String,
    pub property_only: bool,
    pub drag: Option<DragRect>,
    pub fit_to_window: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GraphNodeFace {
    pub id: String,
    pub title: String,
    pub type_name: String,
    pub unlinked: bool,
    pub selected: bool,
    pub cluster: String,
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GraphEdgeFace {
    pub source_id: String,
    pub target_id: String,
    pub kind: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GraphScene {
    pub nodes: Vec<GraphNodeFace>,
    pub edges: Vec<GraphEdgeFace>,
    pub fitted: bool,
    pub scale: f32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectionLink {
    pub source_id: String,
    pub target_ids: Vec<String>,
    pub blocks_before: usize,
    pub blocks_after: usize,
    pub inserted_block: bool,
    pub edges_present: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BareLink {
    pub source_id: String,
    pub target_id: String,
    pub origin: String,
    pub blocks_before: usize,
    pub blocks_after: usize,
    pub inserted_block: bool,
    pub edge_present: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrderResult {
    pub ids: Vec<String>,
    pub titles: Vec<String>,
    pub sorts: Vec<SortRule>,
    pub basis: String,
    pub empty_last: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DroppedOnView {
    pub object_id: String,
    pub visible: bool,
    pub written: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimelineSpan {
    pub object_id: String,
    pub title: String,
    pub start_day: String,
    pub end_day: String,
    pub span_days: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatrixCell {
    pub row: String,
    pub column: String,
    pub titles: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatrixView {
    pub row_key: String,
    pub column_key: String,
    pub row_labels: Vec<String>,
    pub column_labels: Vec<String>,
    pub cells: Vec<MatrixCell>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpreadsheetExport {
    pub path: String,
    pub columns: Vec<String>,
    pub rows: usize,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReuseRecord {
    pub kind: String,
    pub source_id: String,
    pub dest_id: String,
    pub space_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollectionFace {
    pub object_id: String,
    pub object_title: String,
    pub collection_id: String,
    pub collection_title: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedSearchCollection {
    pub collection_id: String,
    pub title: String,
    pub member_ids: Vec<String>,
    pub member_titles: Vec<String>,
    pub created: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct StoredManualOrder {
    ids: Vec<String>,
    confirmed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct ScopeFile {
    limits: BTreeMap<String, String>,
}

impl VaultManager {
    /// Stores the shared view plus the type whose rows it lists.
    pub fn save_sprint28_view(
        &self,
        space_id: &str,
        view_id: Option<&str>,
        name: &str,
        target_type: Option<&ObjectType>,
        filters: &[FilterPredicate],
        sorts: &[SortRule],
        columns: &[String],
    ) -> Result<SavedViewRecord, VaultError> {
        let saved = self.save_shared_view(space_id, view_id, name, filters, sorts, columns)?;
        if let Some(target_type) = target_type {
            self.set_typed_property(
                &saved.view_id,
                TARGET_TYPE,
                PropertyValue::Text(target_type.canonical_name().to_string()),
                true,
            )?;
        }
        self.read_shared_view(&saved.view_id)
    }

    /// A new view starts as a copy of the current view's filters, sorts, and columns.
    pub fn copy_current_view(
        &self,
        source_id: &str,
        name: &str,
    ) -> Result<SavedViewRecord, VaultError> {
        let source = view_doc(self, source_id)?;
        let saved = self.read_shared_view(source_id)?;
        let target = text_of(&source, TARGET_TYPE).map(object_type_from_name);
        self.save_sprint28_view(
            &source.space_id,
            None,
            name,
            target.as_ref(),
            &saved.filters,
            &saved.sorts,
            &saved.columns,
        )
    }

    /// Search inside the open view matches titles and body text, after the view's filters.
    pub fn search_open_view(
        &self,
        view_id: &str,
        needle: &str,
        capability: Option<&QueryCapability>,
    ) -> Result<Vec<ObjectDoc>, VaultError> {
        let needle = needle.trim().to_lowercase();
        let mut docs = self.view_docs(view_id, capability)?;
        docs.retain(|doc| {
            !needle.is_empty()
                && (doc.title().to_lowercase().contains(&needle)
                    || body_text(doc).to_lowercase().contains(&needle))
        });
        docs.sort_by(|left, right| left.title().cmp(right.title()).then(left.id.cmp(&right.id)));
        Ok(docs)
    }

    /// Writes one block of body text without changing the object's properties.
    pub fn append_body_block(&self, object_id: &str, text: &str) -> Result<(), VaultError> {
        let doc = require_doc(self, object_id)?;
        let mut automerge = AutoCommit::load(&doc.automerge_bytes)
            .map_err(|err| VaultError::InvalidInput(err.to_string()))?;
        let list_id = match automerge
            .get(automerge::ROOT, "blocks")
            .map_err(|err| VaultError::InvalidInput(err.to_string()))?
        {
            Some((Value::Object(ObjType::List), id)) => id,
            _ => automerge
                .put_object(automerge::ROOT, "blocks", ObjType::List)
                .map_err(|err| VaultError::InvalidInput(err.to_string()))?,
        };
        let len = automerge.length(&list_id);
        automerge
            .insert(&list_id, len, text)
            .map_err(|err| VaultError::InvalidInput(err.to_string()))?;
        automerge.commit();
        self.save_object_automerge_bytes(object_id, automerge.save())?;
        Ok(())
    }

    /// Adds or removes one value on a multi-value property and leaves the other values alone.
    pub fn batch_edit_one_value(
        &self,
        object_ids: &[String],
        key: &str,
        value: &str,
        edit: MultiValueEdit,
    ) -> Result<Vec<ObjectDoc>, VaultError> {
        let mut saved = Vec::new();
        for object_id in object_ids {
            let doc = require_doc(self, object_id)?;
            let mut values = match prop(&doc, key) {
                Some(PropertyValue::MultiSelect(items)) => items.clone(),
                Some(_) => {
                    return Err(VaultError::InvalidInput(format!(
                        "{key} is not a multi-value property"
                    )))
                }
                None => Vec::new(),
            };
            match edit {
                MultiValueEdit::Add => {
                    if !values.iter().any(|item| item == value) {
                        values.push(value.to_string());
                    }
                }
                MultiValueEdit::Remove => values.retain(|item| item != value),
            }
            saved.push(self.set_typed_property(
                object_id,
                key,
                PropertyValue::MultiSelect(values),
                true,
            )?);
        }
        Ok(saved)
    }

    pub fn save_kanban_cover(&self, view_id: &str, cover: &KanbanCover) -> Result<(), VaultError> {
        let _view = view_doc(self, view_id)?;
        save_json(self, view_id, KANBAN_COVER, cover)
    }

    /// Kanban cards can show the object cover when the view asks for it.
    pub fn kanban_cards(
        &self,
        view_id: &str,
        capability: Option<&QueryCapability>,
    ) -> Result<Vec<KanbanCard>, VaultError> {
        let view = view_doc(self, view_id)?;
        let cover: KanbanCover = load_json(&view, KANBAN_COVER)?.unwrap_or(KanbanCover {
            show_cover: false,
            cover_key: String::new(),
        });
        let mut cards = Vec::new();
        for doc in self.view_docs(view_id, capability)? {
            let shown = if cover.show_cover {
                prop(&doc, &cover.cover_key)
                    .map(display_value)
                    .unwrap_or_default()
            } else {
                String::new()
            };
            cards.push(KanbanCard {
                object_id: doc.id.clone(),
                title: doc.title().to_string(),
                cover: shown,
            });
        }
        cards.sort_by(|left, right| {
            left.title
                .cmp(&right.title)
                .then(left.object_id.cmp(&right.object_id))
        });
        Ok(cards)
    }

    /// Plays audio or video from a gallery card and does not open the object.
    pub fn play_gallery_card(
        &self,
        view_id: &str,
        object_id: &str,
    ) -> Result<GalleryPlayback, VaultError> {
        let _view = view_doc(self, view_id)?;
        let doc = require_doc(self, object_id)?;
        let kind = if doc.object_type == ObjectType::Audio {
            "audio"
        } else if doc.object_type == ObjectType::Video {
            "video"
        } else {
            return Err(VaultError::InvalidInput(
                "gallery playback is for audio or video".into(),
            ));
        };
        self.set_typed_property(
            view_id,
            PLAYBACK,
            PropertyValue::Text(object_id.to_string()),
            true,
        )?;
        let view = view_doc(self, view_id)?;
        let opened = text_of(&view, OPEN_OBJECT).is_some_and(|value| !value.is_empty());
        Ok(GalleryPlayback {
            object_id: object_id.to_string(),
            kind: kind.to_string(),
            playing: true,
            opened_object: opened,
        })
    }

    pub fn save_list_layout(
        &self,
        view_id: &str,
        layout: &ListPropertyLayout,
    ) -> Result<(), VaultError> {
        let _view = view_doc(self, view_id)?;
        save_json(self, view_id, LIST_LAYOUT, layout)
    }

    pub fn list_row_faces(
        &self,
        view_id: &str,
        capability: Option<&QueryCapability>,
    ) -> Result<Vec<ListRowFace>, VaultError> {
        let view = view_doc(self, view_id)?;
        let layout: ListPropertyLayout =
            load_json(&view, LIST_LAYOUT)?.unwrap_or(ListPropertyLayout {
                keys: Vec::new(),
                place: ListPropertyPlace::Beside,
            });
        let mut rows = Vec::new();
        for doc in self.view_docs(view_id, capability)? {
            let shown = layout
                .keys
                .iter()
                .map(|key| format!("{key}={}", property_text(&doc, key)))
                .collect::<Vec<_>>();
            let (before, beside) = match layout.place {
                ListPropertyPlace::Before => (shown, Vec::new()),
                ListPropertyPlace::Beside => (Vec::new(), shown),
            };
            rows.push(ListRowFace {
                object_id: doc.id.clone(),
                title: doc.title().to_string(),
                before,
                beside,
            });
        }
        rows.sort_by(|left, right| {
            left.title
                .cmp(&right.title)
                .then(left.object_id.cmp(&right.object_id))
        });
        Ok(rows)
    }

    /// Edits a chosen list property in place and returns the row.
    pub fn edit_list_property_in_place(
        &self,
        view_id: &str,
        object_id: &str,
        key: &str,
        value: PropertyValue,
        capability: Option<&QueryCapability>,
    ) -> Result<ListRowFace, VaultError> {
        self.set_typed_property(object_id, key, value, true)?;
        self.list_row_faces(view_id, capability)?
            .into_iter()
            .find(|row| row.object_id == object_id)
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))
    }

    /// Dragging a calendar card writes that day's date onto the date property.
    pub fn drag_calendar_card(
        &self,
        object_id: &str,
        date_key: &str,
        day: &str,
    ) -> Result<ObjectDoc, VaultError> {
        let millis = parse_day(day)?;
        self.set_typed_property(object_id, date_key, PropertyValue::DateTime(millis), true)
    }

    /// Creates an object on a chosen calendar day and reads it back through the vault query.
    pub fn create_on_calendar_day(
        &self,
        space_id: &str,
        object_type: ObjectType,
        title: &str,
        date_key: &str,
        day: &str,
        capability: Option<&QueryCapability>,
    ) -> Result<ObjectDoc, VaultError> {
        let created = self.create_object(space_id, object_type.clone(), title, None)?;
        let doc = self.drag_calendar_card(&created.id, date_key, day)?;
        let visible = self.query_objects(space_id, Some(&object_type), &[], capability)?;
        if !visible.iter().any(|row| row.id == doc.id) {
            return Err(VaultError::ObjectNotFound(doc.id));
        }
        Ok(doc)
    }

    /// Graph controls: type filter, cluster, neighborhood, property edges, drag-select, fit,
    /// and unlinked objects.
    pub fn graph_scene(
        &self,
        space_id: &str,
        controls: &GraphControls,
        capability: Option<&QueryCapability>,
    ) -> Result<GraphScene, VaultError> {
        let docs = self.query_objects(space_id, None, &[], capability)?;
        let mut edges = graph_edges(&docs);
        let mut nodes: Vec<ObjectDoc> = docs
            .into_iter()
            .filter(|doc| {
                controls.type_name.is_empty()
                    || doc.object_type.canonical_name()
                        == ObjectType::current_key(&controls.type_name)
            })
            .collect();
        let node_ids: BTreeSet<String> = nodes.iter().map(|doc| doc.id.clone()).collect();
        edges.retain(|edge| {
            node_ids.contains(&edge.source_id) && node_ids.contains(&edge.target_id)
        });
        if controls.property_only {
            edges.retain(|edge| edge.kind == "property");
        }
        if !controls.neighborhood_id.is_empty() {
            let keep = neighborhood(&controls.neighborhood_id, &edges);
            nodes.retain(|doc| keep.contains(&doc.id));
            edges.retain(|edge| keep.contains(&edge.source_id) && keep.contains(&edge.target_id));
        }
        nodes.sort_by(|left, right| left.title().cmp(right.title()).then(left.id.cmp(&right.id)));
        let linked: BTreeSet<String> = edges
            .iter()
            .flat_map(|edge| [edge.source_id.clone(), edge.target_id.clone()])
            .collect();
        let count = nodes.len().max(1);
        let cols = (count as f32).sqrt().ceil() as usize;
        let max_x = cols.saturating_sub(1) as f32;
        let rows = count.div_ceil(cols).saturating_sub(1) as f32;
        let span = max_x.max(rows);
        let scale = if controls.fit_to_window && span > 0.0 {
            1.0 / span
        } else {
            1.0
        };
        let faces = nodes
            .iter()
            .enumerate()
            .map(|(index, doc)| {
                let col = (index % cols) as f32;
                let row = (index / cols) as f32;
                let x = col * scale;
                let y = row * scale;
                let selected = controls.drag.is_some_and(|rect| point_in_rect(rect, x, y));
                GraphNodeFace {
                    id: doc.id.clone(),
                    title: doc.title().to_string(),
                    type_name: doc.object_type.canonical_name().to_string(),
                    unlinked: !linked.contains(&doc.id),
                    selected,
                    cluster: if controls.cluster {
                        doc.object_type.canonical_name().to_string()
                    } else {
                        String::new()
                    },
                    x,
                    y,
                }
            })
            .collect();
        edges.sort_by(|left, right| {
            left.source_id
                .cmp(&right.source_id)
                .then(left.target_id.cmp(&right.target_id))
                .then(left.kind.cmp(&right.kind))
        });
        Ok(GraphScene {
            nodes: faces,
            edges,
            fitted: controls.fit_to_window,
            scale,
        })
    }

    /// Links the selected objects from the graph without inserting a block.
    pub fn link_graph_selection(
        &self,
        ids: &[String],
        capability: Option<&QueryCapability>,
    ) -> Result<SelectionLink, VaultError> {
        let source_id = ids
            .first()
            .cloned()
            .ok_or_else(|| VaultError::InvalidInput("selection is empty".into()))?;
        let targets: Vec<String> = ids.iter().skip(1).cloned().collect();
        let before = block_count(&require_doc(self, &source_id)?);
        let mut edges_present = !targets.is_empty();
        for target_id in &targets {
            let linked =
                self.link_without_block(&source_id, target_id, LinkOrigin::Graph, capability)?;
            edges_present = edges_present && linked.edge_present && !linked.inserted_block;
        }
        let after_doc = require_doc(self, &source_id)?;
        let after = block_count(&after_doc);
        Ok(SelectionLink {
            source_id,
            target_ids: targets,
            blocks_before: before,
            blocks_after: after,
            inserted_block: after != before || text_of(&after_doc, "inline_block").is_some(),
            edges_present,
        })
    }

    /// Deletes the selected graph objects. The next query leaves them out.
    pub fn delete_graph_selection(
        &self,
        space_id: &str,
        ids: &[String],
        capability: Option<&QueryCapability>,
    ) -> Result<Vec<String>, VaultError> {
        for id in ids {
            self.delete_object(id)?;
        }
        let docs = self.query_objects(space_id, None, &[], capability)?;
        Ok(docs.into_iter().map(|doc| doc.id).collect())
    }

    pub fn save_anchor_filter(
        &self,
        view_id: &str,
        filter: &AnchorFilter,
    ) -> Result<(), VaultError> {
        let _view = view_doc(self, view_id)?;
        save_json(self, view_id, ANCHOR_FILTER, filter)
    }

    /// A filter can use Current user or This object. The token is resolved when the view is read.
    pub fn rows_for_anchor(
        &self,
        view_id: &str,
        current_user: &str,
        this_object: &str,
        capability: Option<&QueryCapability>,
    ) -> Result<Vec<ObjectDoc>, VaultError> {
        let view = view_doc(self, view_id)?;
        let filter: AnchorFilter = load_json(&view, ANCHOR_FILTER)?
            .ok_or_else(|| VaultError::ObjectNotFound(format!("{view_id} has no anchor filter")))?;
        let resolved = match filter.kind {
            AnchorKind::CurrentUser => {
                if current_user.trim().is_empty() {
                    self.public_key_hex().to_string()
                } else {
                    current_user.to_string()
                }
            }
            AnchorKind::ThisObject => this_object.to_string(),
        };
        let mut docs = self.view_docs(view_id, capability)?;
        docs.retain(|doc| matches_anchor(doc, &filter.property, &resolved));
        docs.sort_by(|left, right| left.title().cmp(right.title()).then(left.id.cmp(&right.id)));
        Ok(docs)
    }

    /// Stores a manual order and clears every sort that would disagree with it.
    pub fn confirm_manual_order(
        &self,
        view_id: &str,
        manual_ids: &[String],
        capability: Option<&QueryCapability>,
    ) -> Result<OrderResult, VaultError> {
        let saved = self.read_shared_view(view_id)?;
        let docs = self.view_docs(view_id, capability)?;
        let kept: Vec<SortRule> = saved
            .sorts
            .into_iter()
            .filter(|rule| !sort_conflicts(manual_ids, &docs, std::slice::from_ref(rule)))
            .collect();
        self.write_sorts(view_id, &kept)?;
        save_json(
            self,
            view_id,
            MANUAL_ORDER,
            &StoredManualOrder {
                ids: manual_ids.to_vec(),
                confirmed: true,
            },
        )?;
        self.ordered_view_rows(view_id, capability)
    }

    /// Manual order when it is confirmed. Otherwise the view's sorts, with empty values last.
    /// With no sort, rows follow creation time.
    pub fn ordered_view_rows(
        &self,
        view_id: &str,
        capability: Option<&QueryCapability>,
    ) -> Result<OrderResult, VaultError> {
        let view = view_doc(self, view_id)?;
        let saved = self.read_shared_view(view_id)?;
        let docs = self.view_docs(view_id, capability)?;
        let manual: StoredManualOrder = load_json(&view, MANUAL_ORDER)?.unwrap_or_default();
        let (ids, basis) = if manual.confirmed {
            (order_manual(&docs, &manual.ids), "manual".to_string())
        } else if !saved.sorts.is_empty() {
            (
                sort_docs(&docs, &saved.sorts)
                    .into_iter()
                    .map(|doc| doc.id)
                    .collect(),
                "sort".to_string(),
            )
        } else {
            (order_created(&docs), "creation_time".to_string())
        };
        let empty_last = saved.sorts.is_empty() || empty_values_sort_last(&docs, &saved.sorts);
        let titles = titles_for(&docs, &ids);
        Ok(OrderResult {
            ids,
            titles,
            sorts: saved.sorts,
            basis,
            empty_last,
        })
    }

    /// Dropping an object onto a view writes the properties that view filters on.
    pub fn drop_object_onto_view(
        &self,
        object_id: &str,
        view_id: &str,
        capability: Option<&QueryCapability>,
    ) -> Result<DroppedOnView, VaultError> {
        let saved = self.read_shared_view(view_id)?;
        let mut written = Vec::new();
        for predicate in &saved.filters {
            match predicate.operator {
                FilterOperator::Eq
                | FilterOperator::NotEq
                | FilterOperator::Contains
                | FilterOperator::Gt
                | FilterOperator::Lt
                | FilterOperator::Gte
                | FilterOperator::Lte
                | FilterOperator::In => {
                    self.set_typed_property(
                        object_id,
                        &predicate.property_key,
                        predicate.value.clone(),
                        true,
                    )?;
                    written.push(predicate.property_key.clone());
                }
            }
        }
        let doc = require_doc(self, object_id)?;
        let visible = self
            .query_objects(
                &doc.space_id,
                Some(&doc.object_type),
                &saved.filters,
                capability,
            )?
            .iter()
            .any(|row| row.id == object_id);
        Ok(DroppedOnView {
            object_id: object_id.to_string(),
            visible,
            written,
        })
    }

    /// A timeline of ranges that cover more than one day.
    pub fn range_timeline(
        &self,
        space_id: &str,
        object_type: &ObjectType,
        start_key: &str,
        end_key: &str,
        capability: Option<&QueryCapability>,
    ) -> Result<Vec<TimelineSpan>, VaultError> {
        let docs = self.query_objects(space_id, Some(object_type), &[], capability)?;
        let mut spans = Vec::new();
        for doc in docs {
            let Some(start_day) = property_day(&doc, start_key) else {
                continue;
            };
            let Some(end_day) = property_day(&doc, end_key) else {
                continue;
            };
            let Some(span_days) = span_days(&start_day, &end_day) else {
                continue;
            };
            if span_days <= 1 {
                continue;
            }
            spans.push(TimelineSpan {
                object_id: doc.id.clone(),
                title: doc.title().to_string(),
                start_day,
                end_day,
                span_days,
            });
        }
        spans.sort_by(|left, right| {
            left.start_day
                .cmp(&right.start_day)
                .then(left.title.cmp(&right.title))
                .then(left.object_id.cmp(&right.object_id))
        });
        Ok(spans)
    }

    /// Matrix view that crosses two properties.
    pub fn matrix_view(
        &self,
        space_id: &str,
        object_type: &ObjectType,
        row_key: &str,
        column_key: &str,
        capability: Option<&QueryCapability>,
    ) -> Result<MatrixView, VaultError> {
        let docs = self.query_objects(space_id, Some(object_type), &[], capability)?;
        let mut buckets: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
        for doc in docs {
            let row = property_text(&doc, row_key);
            let column = property_text(&doc, column_key);
            buckets
                .entry((row, column))
                .or_default()
                .push(doc.title().to_string());
        }
        let mut row_labels = Vec::new();
        let mut column_labels = Vec::new();
        for (row, column) in buckets.keys() {
            if !row_labels.contains(row) {
                row_labels.push(row.clone());
            }
            if !column_labels.contains(column) {
                column_labels.push(column.clone());
            }
        }
        row_labels.sort_by(|left, right| axis_sort(left, right));
        column_labels.sort_by(|left, right| axis_sort(left, right));
        let mut cells = Vec::new();
        for ((row, column), mut titles) in buckets {
            titles.sort();
            cells.push(MatrixCell {
                row,
                column,
                titles,
            });
        }
        cells.sort_by(|left, right| {
            axis_sort(&left.row, &right.row).then(axis_sort(&left.column, &right.column))
        });
        Ok(MatrixView {
            row_key: row_key.to_string(),
            column_key: column_key.to_string(),
            row_labels,
            column_labels,
            cells,
        })
    }

    /// Writes the current view to a spreadsheet file. Columns, filters, and order are the view's.
    pub fn export_view_spreadsheet(
        &self,
        view_id: &str,
        path: &Path,
        capability: Option<&QueryCapability>,
    ) -> Result<SpreadsheetExport, VaultError> {
        let saved = self.read_shared_view(view_id)?;
        let ordered = self.ordered_view_rows(view_id, capability)?;
        let docs = self.view_docs(view_id, capability)?;
        let by_id: BTreeMap<String, ObjectDoc> =
            docs.into_iter().map(|doc| (doc.id.clone(), doc)).collect();
        let columns = if saved.columns.is_empty() {
            vec!["title".to_string()]
        } else {
            saved.columns.clone()
        };
        let mut lines = Vec::new();
        lines.push(
            columns
                .iter()
                .map(|column| csv_escape(column))
                .collect::<Vec<_>>()
                .join(","),
        );
        for id in &ordered.ids {
            let Some(doc) = by_id.get(id) else {
                continue;
            };
            let cells = columns
                .iter()
                .map(|column| {
                    let value = if column == "title" {
                        doc.title().to_string()
                    } else {
                        property_text(doc, column)
                    };
                    csv_escape(&value)
                })
                .collect::<Vec<_>>()
                .join(",");
            lines.push(cells);
        }
        let body = lines.join("\n");
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        fs::write(path, &body)?;
        Ok(SpreadsheetExport {
            path: path.display().to_string(),
            columns,
            rows: lines.len().saturating_sub(1),
            body,
        })
    }

    /// Reorders select options. Views read this saved order.
    pub fn reorder_select_options(
        &self,
        space_id: &str,
        property_key: &str,
        option_ids: &[String],
    ) -> Result<Vec<SelectOptionPill>, VaultError> {
        let current = self.select_menu(space_id, property_key)?;
        let mut ordered = Vec::new();
        let mut seen = BTreeSet::new();
        for option_id in option_ids {
            if let Some(option) = current.iter().find(|option| &option.option_id == option_id) {
                if seen.insert(option.option_id.clone()) {
                    ordered.push(option.clone());
                }
            }
        }
        for option in &current {
            if seen.insert(option.option_id.clone()) {
                ordered.push(option.clone());
            }
        }
        write_options(self, space_id, property_key, ordered)
    }

    /// Renames an option. The new name sticks on the menu and on values that used the old name.
    pub fn rename_select_option(
        &self,
        space_id: &str,
        property_key: &str,
        option_id: &str,
        new_name: &str,
        capability: Option<&QueryCapability>,
    ) -> Result<Vec<SelectOptionPill>, VaultError> {
        let new_name = new_name.trim();
        if new_name.is_empty() {
            return Err(VaultError::InvalidInput("option name is empty".into()));
        }
        let current = self.select_menu(space_id, property_key)?;
        let old_name = current
            .iter()
            .find(|option| option.option_id == option_id)
            .map(|option| option.name.clone())
            .ok_or_else(|| VaultError::ObjectNotFound(option_id.to_string()))?;
        // Option objects hold the display name; id-backed values keep their id.
        // Name-backed Select values still need a rewrite for older callers.
        let renamed = current
            .into_iter()
            .map(|mut option| {
                if option.option_id == option_id {
                    option.name = new_name.to_string();
                }
                option
            })
            .collect();
        let menu = write_options(self, space_id, property_key, renamed)?;
        if old_name != new_name {
            let owner = QueryCapability::owner();
            let docs =
                self.query_objects(space_id, None, &[], Some(capability.unwrap_or(&owner)))?;
            for doc in docs {
                let Some(value) = doc
                    .public_properties
                    .get(property_key)
                    .cloned()
                    .or_else(|| doc.private_properties.get(property_key).cloned())
                else {
                    continue;
                };
                let next = match value {
                    PropertyValue::Select(label) if label == old_name => {
                        Some(PropertyValue::Select(new_name.to_string()))
                    }
                    PropertyValue::MultiSelect(labels) => {
                        let rewritten: Vec<String> = labels
                            .into_iter()
                            .map(|label| {
                                if label == old_name {
                                    new_name.to_string()
                                } else {
                                    label
                                }
                            })
                            .collect();
                        Some(PropertyValue::MultiSelect(rewritten))
                    }
                    _ => None,
                };
                if let Some(next) = next {
                    let is_public = doc.public_properties.contains_key(property_key);
                    self.set_typed_property(&doc.id, property_key, next, is_public)?;
                }
            }
        }
        Ok(menu)
    }

    /// Deletes an option so it leaves the menus. The remaining saved order is unchanged.
    pub fn delete_select_option(
        &self,
        space_id: &str,
        property_key: &str,
        option_id: &str,
    ) -> Result<Vec<SelectOptionPill>, VaultError> {
        let remaining = self
            .select_menu(space_id, property_key)?
            .into_iter()
            .filter(|option| option.option_id != option_id)
            .collect();
        write_options(self, space_id, property_key, remaining)
    }

    /// The saved option order views use. Deleted options are absent.
    pub fn select_menu(
        &self,
        space_id: &str,
        property_key: &str,
    ) -> Result<Vec<SelectOptionPill>, VaultError> {
        let record = self
            .library_property(space_id, property_key)?
            .ok_or_else(|| VaultError::ObjectNotFound(property_key.to_string()))?;
        Ok(record.options)
    }

    /// Limits a property to one collection. Without a limit it stays available to the whole space.
    pub fn limit_property_to_collection(
        &self,
        space_id: &str,
        property_key: &str,
        collection_id: &str,
    ) -> Result<(), VaultError> {
        let _property = self
            .library_property(space_id, property_key)?
            .ok_or_else(|| VaultError::ObjectNotFound(property_key.to_string()))?;
        let collection = require_doc(self, collection_id)?;
        if collection.object_type != ObjectType::Collection || collection.space_id != space_id {
            return Err(VaultError::ObjectNotFound(format!(
                "{collection_id} is not a collection in {space_id}"
            )));
        }
        let mut file = read_scopes(self.side_key().as_ref(), self.data_dir())?;
        file.limits
            .insert(scope_key(space_id, property_key), collection_id.to_string());
        write_scopes(self.side_key().as_ref(), self.data_dir(), &file)
    }

    pub fn property_applies_to_object(
        &self,
        space_id: &str,
        property_key: &str,
        object_id: &str,
        capability: Option<&QueryCapability>,
    ) -> Result<bool, VaultError> {
        let file = read_scopes(self.side_key().as_ref(), self.data_dir())?;
        let Some(collection_id) = file.limits.get(&scope_key(space_id, property_key)) else {
            let doc = require_doc(self, object_id)?;
            return Ok(doc.space_id == space_id);
        };
        let members = self.collection_members(collection_id, capability)?;
        Ok(members.iter().any(|member| member.id == object_id))
    }

    pub fn properties_for_object(
        &self,
        space_id: &str,
        object_id: &str,
        capability: Option<&QueryCapability>,
    ) -> Result<Vec<String>, VaultError> {
        let mut keys = Vec::new();
        for record in self.list_library_properties(space_id, false)? {
            if self.property_applies_to_object(space_id, &record.key, object_id, capability)? {
                keys.push(record.key);
            }
        }
        keys.sort();
        Ok(keys)
    }

    /// Reuses a property, template, or view in another space this owner already belongs to.
    pub fn reuse_in_owner_space(
        &self,
        source_space: &str,
        dest_space: &str,
        kind: LibraryReuse,
        source_id: &str,
        capability: Option<&QueryCapability>,
    ) -> Result<ReuseRecord, VaultError> {
        if !self.owner_belongs_to_space(source_space)?
            || !self.owner_belongs_to_space(dest_space)?
        {
            return Err(VaultError::InvalidInput(
                "reuse stays inside spaces the owner already belongs to".into(),
            ));
        }
        let dest_id = match kind {
            LibraryReuse::Property => {
                let record = self
                    .library_property(source_space, source_id)?
                    .ok_or_else(|| VaultError::ObjectNotFound(source_id.to_string()))?;
                let created = self.define_library_property(
                    dest_space,
                    LibraryPropertyDraft {
                        name: record.name,
                        format: record.format,
                        options: record.options,
                        date_includes_time: record.date_includes_time,
                        allowed_type_keys: record.allowed_type_keys,
                        display_format: record.display_format,
                        type_keys: record.used_by_types,
                    },
                )?;
                created.key
            }
            LibraryReuse::Template => {
                let template = require_doc(self, source_id)?;
                if template.space_id != source_space {
                    return Err(VaultError::ObjectNotFound(source_id.to_string()));
                }
                let mut content = BTreeMap::new();
                for (key, value) in &template.public_properties {
                    if is_template_payload(key) {
                        content.insert(key.clone(), value.clone());
                    }
                }
                let created = self.create_type_template(
                    dest_space,
                    template.object_type.canonical_name(),
                    template.title(),
                    content,
                    false,
                )?;
                let owner = QueryCapability::owner();
                let listed = self.list_type_templates(
                    dest_space,
                    template.object_type.canonical_name(),
                    capability.unwrap_or(&owner),
                )?;
                if !listed.iter().any(|doc| doc.id == created.id) {
                    return Err(VaultError::ObjectNotFound(created.id));
                }
                created.id
            }
            LibraryReuse::View => {
                let saved = self.read_shared_view(source_id)?;
                let source = view_doc(self, source_id)?;
                if source.space_id != source_space {
                    return Err(VaultError::ObjectNotFound(source_id.to_string()));
                }
                let target = text_of(&source, TARGET_TYPE).map(object_type_from_name);
                let copied = self.save_sprint28_view(
                    dest_space,
                    None,
                    &saved.name,
                    target.as_ref(),
                    &saved.filters,
                    &saved.sorts,
                    &saved.columns,
                )?;
                copied.view_id
            }
        };
        Ok(ReuseRecord {
            kind: kind.as_str().to_string(),
            source_id: source_id.to_string(),
            dest_id,
            space_id: dest_space.to_string(),
        })
    }

    /// Marks one collection as the object's primary face.
    pub fn set_primary_collection(
        &self,
        object_id: &str,
        collection_id: &str,
        capability: Option<&QueryCapability>,
    ) -> Result<(), VaultError> {
        let collection = require_doc(self, collection_id)?;
        if collection.object_type != ObjectType::Collection {
            return Err(VaultError::ObjectNotFound(format!(
                "{collection_id} is not a collection"
            )));
        }
        let members = self.collection_members(collection_id, capability)?;
        if !members.iter().any(|member| member.id == object_id) {
            return Err(VaultError::ObjectNotFound(format!(
                "{object_id} is not in {collection_id}"
            )));
        }
        self.set_typed_property(
            object_id,
            PRIMARY_COLLECTION,
            PropertyValue::Text(collection_id.to_string()),
            true,
        )?;
        Ok(())
    }

    /// Search shows the primary collection as the object's face.
    pub fn search_primary_faces(
        &self,
        space_id: &str,
        needle: &str,
        capability: Option<&QueryCapability>,
    ) -> Result<Vec<CollectionFace>, VaultError> {
        let needle = needle.trim().to_lowercase();
        let docs = self.query_objects(space_id, None, &[], capability)?;
        let mut faces = Vec::new();
        for doc in docs {
            if doc.object_type == ObjectType::Collection || doc.object_type == ObjectType::View {
                continue;
            }
            let matched = doc.title().to_lowercase().contains(&needle)
                || body_text(&doc).to_lowercase().contains(&needle);
            if needle.is_empty() || !matched {
                continue;
            }
            if let Some(face) = self.collection_face(&doc)? {
                faces.push(face);
            }
        }
        faces.sort_by(|left, right| {
            left.object_title
                .cmp(&right.object_title)
                .then(left.object_id.cmp(&right.object_id))
        });
        Ok(faces)
    }

    /// The graph shows the same primary collection as the object's face.
    pub fn graph_primary_faces(
        &self,
        space_id: &str,
        capability: Option<&QueryCapability>,
    ) -> Result<Vec<CollectionFace>, VaultError> {
        let docs = self.query_objects(space_id, None, &[], capability)?;
        let mut faces = Vec::new();
        for doc in docs {
            if let Some(face) = self.collection_face(&doc)? {
                faces.push(face);
            }
        }
        faces.sort_by(|left, right| {
            left.object_title
                .cmp(&right.object_title)
                .then(left.object_id.cmp(&right.object_id))
        });
        Ok(faces)
    }

    /// Links two objects from the menu or the graph and does not insert a block.
    pub fn link_without_block(
        &self,
        source_id: &str,
        target_id: &str,
        origin: LinkOrigin,
        capability: Option<&QueryCapability>,
    ) -> Result<BareLink, VaultError> {
        let source = require_doc(self, source_id)?;
        let before = block_count(&source);
        let mut targets = link_ids(&source);
        if !targets.iter().any(|id| id == target_id) {
            targets.push(target_id.to_string());
        }
        self.set_object_links(source_id, &targets)?;
        self.set_typed_property(
            source_id,
            LINK_ORIGIN,
            PropertyValue::Text(origin.as_str().to_string()),
            true,
        )?;
        let after_doc = require_doc(self, source_id)?;
        let after = block_count(&after_doc);
        let graph = self.link_graph(&source.space_id, capability)?;
        let edge_present = graph
            .edges
            .iter()
            .any(|edge| edge.source_id == source_id && edge.target_id == target_id);
        Ok(BareLink {
            source_id: source_id.to_string(),
            target_id: target_id.to_string(),
            origin: origin.as_str().to_string(),
            blocks_before: before,
            blocks_after: after,
            inserted_block: after != before || text_of(&after_doc, "inline_block").is_some(),
            edge_present,
        })
    }

    /// Saves the current search as a new collection or replaces an existing collection's members.
    pub fn save_search_as_collection(
        &self,
        space_id: &str,
        query: &str,
        collection_id: Option<&str>,
        title: &str,
        capability: Option<&QueryCapability>,
    ) -> Result<SavedSearchCollection, VaultError> {
        let hits = self.search(
            query,
            crate::search::SearchOpts {
                space_id: Some(space_id.to_string()),
                type_key: None,
                limit: Some(500),
            },
            capability,
        )?;
        let mut member_ids = Vec::new();
        let mut member_titles = Vec::new();
        for hit in &hits {
            let Some(doc) = self.get_object(&hit.object_id)? else {
                continue;
            };
            if doc.object_type == ObjectType::Collection || doc.object_type == ObjectType::View {
                continue;
            }
            member_ids.push(hit.object_id.clone());
            member_titles.push(hit.title.clone());
        }
        // Stable title order for collection membership display.
        let mut paired: Vec<(String, String)> = member_ids.into_iter().zip(member_titles).collect();
        paired.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)));
        let member_ids: Vec<String> = paired.iter().map(|(id, _)| id.clone()).collect();
        let member_titles: Vec<String> = paired.into_iter().map(|(_, title)| title).collect();
        let (collection, created) =
            if let Some(collection_id) = collection_id.map(str::trim).filter(|id| !id.is_empty()) {
                let existing = require_doc(self, collection_id)?;
                if existing.object_type != ObjectType::Collection {
                    return Err(VaultError::ObjectNotFound(format!(
                        "{collection_id} is not a collection"
                    )));
                }
                (
                    self.set_collection_order(collection_id, &member_ids)?,
                    false,
                )
            } else {
                (
                    self.create_collection_object(space_id, title, &member_ids)?,
                    true,
                )
            };
        let members = self.collection_members(&collection.id, capability)?;
        if members.len() != member_ids.len() {
            return Err(VaultError::InvalidInput(
                "saved search members did not round-trip through the collection".into(),
            ));
        }
        Ok(SavedSearchCollection {
            collection_id: collection.id.clone(),
            title: collection.title().to_string(),
            member_ids,
            member_titles,
            created,
        })
    }

    fn owner_belongs_to_space(&self, space_id: &str) -> Result<bool, VaultError> {
        let owner = self.public_key_hex();
        let spaces = self.list_spaces()?;
        let Some(space) = spaces.iter().find(|space| space.space_id == space_id) else {
            return Ok(false);
        };
        if space.owner_pubkey == owner {
            return Ok(true);
        }
        let members = self.list_space_members(space_id)?;
        Ok(members
            .iter()
            .any(|member| member.is_active() && member.audience_pubkey == owner))
    }

    fn collection_face(&self, doc: &ObjectDoc) -> Result<Option<CollectionFace>, VaultError> {
        let Some(collection_id) = text_of(doc, PRIMARY_COLLECTION) else {
            return Ok(None);
        };
        let collection = require_doc(self, collection_id)?;
        if collection.object_type != ObjectType::Collection {
            return Ok(None);
        }
        Ok(Some(CollectionFace {
            object_id: doc.id.clone(),
            object_title: doc.title().to_string(),
            collection_id: collection.id.clone(),
            collection_title: collection.title().to_string(),
        }))
    }

    fn view_docs(
        &self,
        view_id: &str,
        capability: Option<&QueryCapability>,
    ) -> Result<Vec<ObjectDoc>, VaultError> {
        let view = view_doc(self, view_id)?;
        let saved = self.read_shared_view(view_id)?;
        let target = text_of(&view, TARGET_TYPE).map(object_type_from_name);
        let mut docs =
            self.query_objects(&view.space_id, target.as_ref(), &saved.filters, capability)?;
        docs.retain(|doc| doc.id != view_id);
        Ok(docs)
    }

    fn write_sorts(&self, view_id: &str, sorts: &[SortRule]) -> Result<(), VaultError> {
        let saved = self.read_shared_view(view_id)?;
        let view = view_doc(self, view_id)?;
        self.save_shared_view(
            &view.space_id,
            Some(view_id),
            &saved.name,
            &saved.filters,
            sorts,
            &saved.columns,
        )?;
        Ok(())
    }
}

/// Calendar day stored on a date property, when the value is a date.
pub fn property_day(doc: &ObjectDoc, key: &str) -> Option<String> {
    match prop(doc, key)? {
        PropertyValue::DateTime(millis) => chrono::DateTime::from_timestamp_millis(*millis)
            .map(|instant| instant.format("%Y-%m-%d").to_string()),
        PropertyValue::Number(number) => chrono::DateTime::from_timestamp_millis(*number as i64)
            .map(|instant| instant.format("%Y-%m-%d").to_string()),
        PropertyValue::Text(text) if text.len() >= 10 => Some(text[..10].to_string()),
        PropertyValue::Text(_)
        | PropertyValue::Boolean(_)
        | PropertyValue::Select(_)
        | PropertyValue::MultiSelect(_)
        | PropertyValue::Object(_)
        | PropertyValue::CidAttachment(_)
        | PropertyValue::Objects(_)
        | PropertyValue::Url(_)
        | PropertyValue::Email(_)
        | PropertyValue::Phone(_)
        | PropertyValue::Files(_)
        | PropertyValue::MultiValueConflict(_) => None,
    }
}

fn object_type_from_name(name: &str) -> ObjectType {
    match name {
        "profile" | "person" | "human" | "contact" => ObjectType::Profile,
        "task" => ObjectType::Task,
        "note" => ObjectType::Note,
        "project" => ObjectType::Project,
        "time_block" => ObjectType::TimeBlock,
        "media_file" => ObjectType::MediaFile,
        "book" => ObjectType::Book,
        "organization" | "company" => ObjectType::Organization,
        "document" => ObjectType::Document,
        "efforts" => ObjectType::Efforts,
        "errand" => ObjectType::Errand,
        "expense" => ObjectType::Expense,
        "goal" => ObjectType::Goal,
        "items" => ObjectType::Items,
        "movie" => ObjectType::Movie,
        "recipe" => ObjectType::Recipe,
        "audio" => ObjectType::Audio,
        "bookmark" => ObjectType::Bookmark,
        "collection" => ObjectType::Collection,
        "file" => ObjectType::File,
        "image" => ObjectType::Image,
        "page" => ObjectType::Page,
        "query" => ObjectType::Query,
        "video" => ObjectType::Video,
        "transaction" => ObjectType::Transaction,
        "invoice" => ObjectType::Invoice,
        "receipt" => ObjectType::Receipt,
        "user" => ObjectType::User,
        "event_ticket" => ObjectType::EventTicket,
        "show_log" => ObjectType::ShowLog,
        "voting_topic" => ObjectType::VotingTopic,
        "system/agent" => ObjectType::Agent,
        "system/view" => ObjectType::View,
        "system/template" => ObjectType::Template,
        "system/connector" => ObjectType::Connector,
        "system/pack" => ObjectType::Pack,
        "system/share_grant" => ObjectType::ShareGrant,
        other => ObjectType::Custom(other.to_string()),
    }
}

fn parse_day(day: &str) -> Result<i64, VaultError> {
    let date = chrono::NaiveDate::parse_from_str(day.trim(), "%Y-%m-%d")
        .map_err(|_| VaultError::InvalidInput(format!("calendar day {day}")))?;
    Ok(date
        .and_hms_opt(0, 0, 0)
        .ok_or_else(|| VaultError::InvalidInput(day.into()))?
        .and_utc()
        .timestamp_millis())
}

fn span_days(start: &str, end: &str) -> Option<i64> {
    let start = chrono::NaiveDate::parse_from_str(start, "%Y-%m-%d").ok()?;
    let end = chrono::NaiveDate::parse_from_str(end, "%Y-%m-%d").ok()?;
    Some((end - start).num_days() + 1)
}

fn graph_edges(docs: &[ObjectDoc]) -> Vec<GraphEdgeFace> {
    let ids: BTreeSet<&str> = docs.iter().map(|doc| doc.id.as_str()).collect();
    let mut seen = BTreeSet::new();
    let mut edges = Vec::new();
    for doc in docs {
        match prop(doc, LINKS) {
            Some(PropertyValue::MultiSelect(targets) | PropertyValue::Objects(targets)) => {
                for target_id in targets {
                    push_edge(&mut edges, &mut seen, &ids, &doc.id, target_id, "link");
                }
            }
            Some(PropertyValue::Object(target_id)) => {
                push_edge(&mut edges, &mut seen, &ids, &doc.id, target_id, "link");
            }
            _ => {}
        }
        for (key, value) in &doc.public_properties {
            if key == LINKS {
                continue;
            }
            for target_id in crate::library::linked_object_ids(value) {
                push_edge(&mut edges, &mut seen, &ids, &doc.id, &target_id, "property");
            }
        }
    }
    edges
}

fn push_edge(
    edges: &mut Vec<GraphEdgeFace>,
    seen: &mut BTreeSet<(String, String, String)>,
    ids: &BTreeSet<&str>,
    source_id: &str,
    target_id: &str,
    kind: &str,
) {
    if target_id.is_empty() || target_id == source_id || !ids.contains(target_id) {
        return;
    }
    if !seen.insert((
        source_id.to_string(),
        target_id.to_string(),
        kind.to_string(),
    )) {
        return;
    }
    edges.push(GraphEdgeFace {
        source_id: source_id.to_string(),
        target_id: target_id.to_string(),
        kind: kind.to_string(),
    });
}

fn neighborhood(center: &str, edges: &[GraphEdgeFace]) -> BTreeSet<String> {
    let mut adjacent: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for edge in edges {
        adjacent
            .entry(edge.source_id.clone())
            .or_default()
            .push(edge.target_id.clone());
        adjacent
            .entry(edge.target_id.clone())
            .or_default()
            .push(edge.source_id.clone());
    }
    let mut seen = BTreeSet::new();
    seen.insert(center.to_string());
    if let Some(neighbors) = adjacent.get(center) {
        for neighbor in neighbors {
            seen.insert(neighbor.clone());
        }
    }
    seen
}

fn point_in_rect(rect: DragRect, x: f32, y: f32) -> bool {
    x >= rect.x && y >= rect.y && x <= rect.x + rect.width && y <= rect.y + rect.height
}

fn matches_anchor(doc: &ObjectDoc, property: &str, resolved: &str) -> bool {
    match prop(doc, property) {
        Some(PropertyValue::Text(text) | PropertyValue::Select(text)) => text == resolved,
        Some(PropertyValue::Object(id)) => id == resolved,
        Some(PropertyValue::MultiSelect(values)) => values.iter().any(|value| value == resolved),
        Some(
            PropertyValue::Number(_)
            | PropertyValue::Boolean(_)
            | PropertyValue::DateTime(_)
            | PropertyValue::CidAttachment(_)
            | PropertyValue::Objects(_)
            | PropertyValue::Url(_)
            | PropertyValue::Email(_)
            | PropertyValue::Phone(_)
            | PropertyValue::Files(_)
            | PropertyValue::MultiValueConflict(_),
        )
        | None => false,
    }
}

fn sort_conflicts(manual: &[String], docs: &[ObjectDoc], rules: &[SortRule]) -> bool {
    let sorted = sort_docs(docs, rules);
    let positions: BTreeMap<&str, usize> = manual
        .iter()
        .enumerate()
        .map(|(index, id)| (id.as_str(), index))
        .collect();
    let mut last = None;
    for doc in sorted {
        if let Some(position) = positions.get(doc.id.as_str()) {
            if let Some(previous) = last {
                if *position < previous {
                    return true;
                }
            }
            last = Some(*position);
        }
    }
    false
}

fn sort_docs(docs: &[ObjectDoc], rules: &[SortRule]) -> Vec<ObjectDoc> {
    let mut sorted = docs.to_vec();
    sorted.sort_by(|left, right| {
        for rule in rules {
            let order = cmp_one(left, right, rule);
            if order != Ordering::Equal {
                return order;
            }
        }
        left.created_at
            .cmp(&right.created_at)
            .then(left.id.cmp(&right.id))
    });
    sorted
}

fn cmp_one(left: &ObjectDoc, right: &ObjectDoc, rule: &SortRule) -> Ordering {
    let left_empty = is_empty_prop(left, &rule.property_key);
    let right_empty = is_empty_prop(right, &rule.property_key);
    match (left_empty, right_empty) {
        (true, true) => Ordering::Equal,
        (true, false) => Ordering::Greater,
        (false, true) => Ordering::Less,
        (false, false) => {
            let order = cmp_present(left, right, &rule.property_key);
            match rule.order {
                SortOrder::Asc => order,
                SortOrder::Desc => order.reverse(),
            }
        }
    }
}

fn cmp_present(left: &ObjectDoc, right: &ObjectDoc, key: &str) -> Ordering {
    match (prop(left, key), prop(right, key)) {
        (Some(PropertyValue::Number(left_number)), Some(PropertyValue::Number(right_number))) => {
            left_number
                .partial_cmp(right_number)
                .unwrap_or(Ordering::Equal)
        }
        (Some(PropertyValue::DateTime(left_time)), Some(PropertyValue::DateTime(right_time))) => {
            left_time.cmp(right_time)
        }
        (Some(PropertyValue::Boolean(left_flag)), Some(PropertyValue::Boolean(right_flag))) => {
            left_flag.cmp(right_flag)
        }
        (Some(left_value), Some(right_value)) => {
            display_value(left_value).cmp(&display_value(right_value))
        }
        _ => Ordering::Equal,
    }
}

fn empty_values_sort_last(docs: &[ObjectDoc], rules: &[SortRule]) -> bool {
    let Some(rule) = rules.first() else {
        return true;
    };
    let sorted = sort_docs(docs, rules);
    let mut seen_empty = false;
    for doc in sorted {
        let empty = is_empty_prop(&doc, &rule.property_key);
        if seen_empty && !empty {
            return false;
        }
        if empty {
            seen_empty = true;
        }
    }
    true
}

fn order_manual(docs: &[ObjectDoc], manual: &[String]) -> Vec<String> {
    let present: BTreeSet<&str> = docs.iter().map(|doc| doc.id.as_str()).collect();
    let mut ids = Vec::new();
    for id in manual {
        if present.contains(id.as_str()) && !ids.iter().any(|saved: &String| saved == id) {
            ids.push(id.clone());
        }
    }
    let mut rest: Vec<&ObjectDoc> = docs
        .iter()
        .filter(|doc| !ids.iter().any(|id| id == &doc.id))
        .collect();
    rest.sort_by(|left, right| {
        left.created_at
            .cmp(&right.created_at)
            .then(left.id.cmp(&right.id))
    });
    ids.extend(rest.into_iter().map(|doc| doc.id.clone()));
    ids
}

fn order_created(docs: &[ObjectDoc]) -> Vec<String> {
    let mut ordered = docs.to_vec();
    ordered.sort_by(|left, right| {
        left.created_at
            .cmp(&right.created_at)
            .then(left.id.cmp(&right.id))
    });
    ordered.into_iter().map(|doc| doc.id).collect()
}

fn titles_for(docs: &[ObjectDoc], ids: &[String]) -> Vec<String> {
    let by_id: BTreeMap<&str, &str> = docs
        .iter()
        .map(|doc| (doc.id.as_str(), doc.title()))
        .collect();
    ids.iter()
        .map(|id| {
            by_id
                .get(id.as_str())
                .copied()
                .unwrap_or(id.as_str())
                .to_string()
        })
        .collect()
}

fn is_empty_prop(doc: &ObjectDoc, key: &str) -> bool {
    match prop(doc, key) {
        None => true,
        Some(value) => is_empty_value(value),
    }
}

fn is_empty_value(value: &PropertyValue) -> bool {
    match value {
        PropertyValue::Text(text)
        | PropertyValue::Select(text)
        | PropertyValue::Url(text)
        | PropertyValue::Email(text)
        | PropertyValue::Phone(text) => text.trim().is_empty(),
        PropertyValue::MultiSelect(values)
        | PropertyValue::Objects(values)
        | PropertyValue::Files(values) => values.is_empty(),
        PropertyValue::Object(id) => id.trim().is_empty(),
        PropertyValue::CidAttachment(hash) => hash.as_str().is_empty(),
        PropertyValue::Number(_) | PropertyValue::Boolean(_) | PropertyValue::DateTime(_) => false,
        PropertyValue::MultiValueConflict(values) => values.iter().all(is_empty_value),
    }
}

fn display_value(value: &PropertyValue) -> String {
    match value {
        PropertyValue::Text(text) | PropertyValue::Select(text) => text.clone(),
        PropertyValue::Number(number) => {
            if number.fract().abs() < f64::EPSILON {
                format!("{}", *number as i64)
            } else {
                format!("{number}")
            }
        }
        PropertyValue::Boolean(flag) => flag.to_string(),
        PropertyValue::DateTime(millis) => millis.to_string(),
        PropertyValue::MultiSelect(values) => values.join("|"),
        PropertyValue::Object(id) => id.clone(),
        PropertyValue::CidAttachment(hash) => hash.to_string(),
        PropertyValue::Objects(ids) => ids.join(", "),
        PropertyValue::Url(s) | PropertyValue::Email(s) | PropertyValue::Phone(s) => s.clone(),
        PropertyValue::Files(ids) => ids.join(", "),
        PropertyValue::MultiValueConflict(_) => "conflict".to_string(),
    }
}

fn property_text(doc: &ObjectDoc, key: &str) -> String {
    if key == "title" {
        return doc.title().to_string();
    }
    prop(doc, key).map(display_value).unwrap_or_default()
}

fn axis_sort(left: &str, right: &str) -> Ordering {
    match (left.is_empty(), right.is_empty()) {
        (true, true) => Ordering::Equal,
        (true, false) => Ordering::Greater,
        (false, true) => Ordering::Less,
        (false, false) => left.cmp(right),
    }
}

fn body_text(doc: &ObjectDoc) -> String {
    let mut parts = Vec::new();
    if let Some(text) = text_of(doc, "body") {
        parts.push(text.to_string());
    }
    if let Ok(automerge) = AutoCommit::load(&doc.automerge_bytes) {
        if let Ok(Some((Value::Object(ObjType::List), list_id))) =
            automerge.get(automerge::ROOT, "blocks")
        {
            let len = automerge.length(&list_id);
            for index in 0..len {
                if let Ok(Some((Value::Scalar(scalar), _))) = automerge.get(&list_id, index) {
                    if let ScalarValue::Str(text) = scalar.as_ref() {
                        parts.push(text.to_string());
                    }
                }
            }
        }
    }
    parts.join("\n")
}

fn block_count(doc: &ObjectDoc) -> usize {
    let Ok(automerge) = AutoCommit::load(&doc.automerge_bytes) else {
        return 0;
    };
    match automerge.get(automerge::ROOT, "blocks") {
        Ok(Some((Value::Object(ObjType::List), list_id))) => automerge.length(&list_id),
        _ => 0,
    }
}

fn link_ids(doc: &ObjectDoc) -> Vec<String> {
    match prop(doc, LINKS) {
        Some(PropertyValue::MultiSelect(values) | PropertyValue::Objects(values)) => values.clone(),
        Some(PropertyValue::Object(id)) if !id.is_empty() => vec![id.clone()],
        _ => Vec::new(),
    }
}

fn csv_escape(value: &str) -> String {
    if value.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

fn is_template_payload(key: &str) -> bool {
    !matches!(
        key,
        "title"
            | "status"
            | "priority"
            | "done"
            | "start_minute_24h"
            | "duration_minutes"
            | "template_version"
            | "source_template_id"
            | "source_template_version"
            | "system_role"
    )
}

fn scope_key(space_id: &str, property_key: &str) -> String {
    format!("{space_id}\u{1}{property_key}")
}

fn read_scopes(key: Option<&SideFileKey>, dir: &Path) -> Result<ScopeFile, VaultError> {
    let Some(raw) = read_side_file(key, "state-json", &dir.join(SCOPE_FILE))? else {
        return Ok(ScopeFile::default());
    };
    if raw.iter().all(u8::is_ascii_whitespace) {
        return Ok(ScopeFile::default());
    }
    Ok(serde_json::from_slice(&raw)?)
}

fn write_scopes(key: Option<&SideFileKey>, dir: &Path, file: &ScopeFile) -> Result<(), VaultError> {
    fs::create_dir_all(dir)?;
    write_side_file(
        key,
        "state-json",
        &dir.join(SCOPE_FILE),
        &serde_json::to_vec(file)?,
    )
}

fn write_options(
    vault: &VaultManager,
    space_id: &str,
    property_key: &str,
    options: Vec<SelectOptionPill>,
) -> Result<Vec<SelectOptionPill>, VaultError> {
    let property = vault
        .property_object_by_key(space_id, property_key)?
        .ok_or_else(|| VaultError::ObjectNotFound(property_key.to_string()))?;
    let existing = vault.option_objects(&property.id)?;
    let wanted: std::collections::BTreeSet<String> =
        options.iter().map(|opt| opt.option_id.clone()).collect();
    // Delete removed options (bin).
    for doc in &existing {
        if !wanted.contains(&doc.id) {
            let _ = vault.indexer().move_to_bin(&doc.id, "select-menu");
        }
    }
    let mut ordered = Vec::new();
    for (index, opt) in options.iter().enumerate() {
        let order = format!("a{index}");
        if let Some(doc) = existing.iter().find(|doc| doc.id == opt.option_id) {
            vault.apply_local(&doc.id, |managed| {
                managed.set_property(false, "name", PropertyValue::Text(opt.name.clone()))?;
                managed.set_property(false, "title", PropertyValue::Text(opt.name.clone()))?;
                managed.set_property(
                    false,
                    "color",
                    PropertyValue::Text(opt.color_token.clone()),
                )?;
                managed.set_property(false, "order", PropertyValue::Text(order.clone()))?;
                Ok(())
            })?;
            let _ = vault.indexer().restore_from_bin(&doc.id);
        } else {
            vault.create_option_object_with_id(
                &opt.option_id,
                &property.id,
                &opt.name,
                &opt.color_token,
                &order,
            )?;
        }
        ordered.push(opt.clone());
    }
    if vault.indexer().schema_table_exists("property_library")? {
        if let Ok(Some(mut record)) = vault.library_property(space_id, property_key) {
            record.options = ordered.clone();
            let _ = vault.indexer().upsert_property_library(&record);
        }
    }
    Ok(ordered)
}

fn prop<'a>(doc: &'a ObjectDoc, key: &str) -> Option<&'a PropertyValue> {
    crate::doc_property(doc, key)
}

fn text_of<'a>(doc: &'a ObjectDoc, key: &str) -> Option<&'a str> {
    prop(doc, key).and_then(PropertyValue::as_text)
}

fn require_doc(vault: &VaultManager, object_id: &str) -> Result<ObjectDoc, VaultError> {
    vault
        .get_object(object_id)?
        .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))
}

fn view_doc(vault: &VaultManager, view_id: &str) -> Result<ObjectDoc, VaultError> {
    let doc = require_doc(vault, view_id)?;
    if doc.object_type != ObjectType::View {
        return Err(VaultError::ObjectNotFound(format!(
            "{view_id} is not a view"
        )));
    }
    Ok(doc)
}

fn save_json<T: Serialize>(
    vault: &VaultManager,
    object_id: &str,
    key: &str,
    value: &T,
) -> Result<(), VaultError> {
    vault.set_typed_property(
        object_id,
        key,
        PropertyValue::Text(serde_json::to_string(value)?),
        true,
    )?;
    Ok(())
}

fn load_json<T: DeserializeOwned>(doc: &ObjectDoc, key: &str) -> Result<Option<T>, VaultError> {
    match text_of(doc, key) {
        Some(raw) if !raw.trim().is_empty() => Ok(Some(serde_json::from_str(raw)?)),
        _ => Ok(None),
    }
}
