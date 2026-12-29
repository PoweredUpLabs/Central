//! Sprint 17 — a live query, a stored collection, saved-view sharing, and links.
//!
//! Object lists are read only through [`crate::VaultManager::query_objects`].
//! Device display choices are stored beside the vault, not on the view object.

use crate::model::{query::SOURCE_TYPE_IDS_KEY, Summary, ViewColumn, ViewDef, ViewLayout};
use crate::types::{
    FilterPredicate, ObjectDoc, ObjectType, PropertyValue, QueryCapability, SortRule,
};
use crate::vault::{VaultError, VaultManager};
use automerge::transaction::Transactable;
use automerge::ReadDoc;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

const SOURCE_TYPES: &str = "source_types";
const SOURCE_PROPERTIES: &str = "source_properties";
const MEMBERS: &str = "members";
const FILTERS: &str = "filters";
const SORTS: &str = "sorts";
const COLUMNS: &str = "columns";
const LINKS: &str = "links";
const INLINE_BLOCK: &str = "inline_block";
use crate::store::side_file::{read_side_file, write_side_file, SideFileKey};

const DEVICE_FILE: &str = "device-display.json";
const SPACE_HOME_FILE: &str = "space-home.json";

/// Types and properties a query object watches. Evaluation does not store the hits.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuerySource {
    pub types: Vec<ObjectType>,
    pub properties: Vec<String>,
}

/// Live result of evaluating a query object.
#[derive(Debug, Clone, PartialEq)]
pub struct QueryEvaluation {
    pub query_id: String,
    pub source: QuerySource,
    pub objects: Vec<ObjectDoc>,
}

/// One calendar day after grouping a query by a single date property.
#[derive(Debug, Clone, PartialEq)]
pub struct CalendarDayGroup {
    pub day: String,
    pub objects: Vec<ObjectDoc>,
}

/// Directed link drawn in the object graph.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkEdge {
    pub source_id: String,
    pub source_title: String,
    pub target_id: String,
    pub target_title: String,
}

/// Links between objects in one Space.
#[derive(Debug, Clone, PartialEq)]
pub struct LinkGraph {
    pub nodes: Vec<ObjectDoc>,
    pub edges: Vec<LinkEdge>,
}

/// Outgoing links and incoming backlinks for one open object.
#[derive(Debug, Clone, PartialEq)]
pub struct ObjectLinkPanel {
    pub object_id: String,
    pub links: Vec<ObjectDoc>,
    pub backlinks: Vec<ObjectDoc>,
}

/// Which stored block a page is showing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InlineBlockKind {
    Query,
    Collection,
}

impl InlineBlockKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Query => "query",
            Self::Collection => "collection",
        }
    }
}

/// Rows for the inline query or collection block on a page.
#[derive(Debug, Clone, PartialEq)]
pub struct InlineBlockRows {
    pub kind: InlineBlockKind,
    pub source_id: String,
    pub rows: Vec<ObjectDoc>,
}

/// Shared view fields. These live on the view object and travel with it.
#[derive(Debug, Clone, PartialEq)]
pub struct SavedViewRecord {
    pub view_id: String,
    pub name: String,
    pub filters: Vec<FilterPredicate>,
    pub sorts: Vec<SortRule>,
    pub columns: Vec<String>,
}

/// Display choices that stay on this device and are not written onto the view.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceDisplay {
    pub density: String,
    pub show_icons: bool,
}

impl DeviceDisplay {
    pub fn on_device_default() -> Self {
        Self {
            density: "comfortable".to_string(),
            show_icons: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct DeviceDisplayFile {
    views: BTreeMap<String, DeviceDisplay>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct SpaceHomeFile {
    homes: BTreeMap<String, String>,
}

/// UTC midnight for a calendar day, used by tests and date grouping.
pub fn utc_day_millis(year: i32, month: u32, day: u32) -> i64 {
    chrono::NaiveDate::from_ymd_opt(year, month, day)
        .and_then(|date| date.and_hms_opt(0, 0, 0))
        .map(|naive| naive.and_utc().timestamp_millis())
        .unwrap_or(0)
}

impl VaultManager {
    /// Stores a query object whose source is types and properties, not a member snapshot.
    pub fn create_query_object(
        &self,
        space_id: &str,
        title: &str,
        source: &QuerySource,
    ) -> Result<ObjectDoc, VaultError> {
        let doc = self.create_object(space_id, ObjectType::Query, title, None)?;
        let doc = self.set_query_source(&doc.id, source)?;
        self.ensure_query_default_views(&doc.id)?;
        Ok(doc)
    }

    /// Writes Query source (`ENG.VLT.320.262.COR`) as types the query watches.
    pub fn set_query_source(
        &self,
        query_id: &str,
        source: &QuerySource,
    ) -> Result<ObjectDoc, VaultError> {
        let _ = self.require_object(query_id, &ObjectType::Query)?;
        let types_json = serde_json::to_string(&source.types)?;
        let type_ids: Vec<String> = source
            .types
            .iter()
            .map(|t| t.canonical_name().to_string())
            .collect();
        let doc = self.set_typed_property(
            query_id,
            SOURCE_TYPES,
            PropertyValue::Text(types_json),
            true,
        )?;
        let doc = self.set_typed_property(
            query_id,
            SOURCE_TYPE_IDS_KEY,
            PropertyValue::MultiSelect(type_ids),
            true,
        )?;
        self.set_typed_property(
            query_id,
            SOURCE_PROPERTIES,
            PropertyValue::MultiSelect(dedupe_ids(&source.properties)),
            true,
        )?;
        let _ = doc;
        self.ensure_query_default_views(query_id)?;
        self.require_object(query_id, &ObjectType::Query)
    }

    /// Grid and List views with property columns, created once per Query.
    pub fn ensure_query_default_views(&self, query_id: &str) -> Result<(), VaultError> {
        let existing = self.views_of(query_id)?;
        if !existing.is_empty() {
            return Ok(());
        }
        let columns = default_query_columns();
        let mut grid = ViewDef::new("view-grid", "Grid", ViewLayout::Grid);
        grid.columns = columns.clone();
        self.save_view(query_id, &grid)?;
        let mut list = ViewDef::new("view-list", "List", ViewLayout::List);
        list.columns = columns;
        self.save_view(query_id, &list)?;
        Ok(())
    }

    /// Evaluates a query with one [`Self::query_page`] over every source type.
    pub fn evaluate_query_object(
        &self,
        query_id: &str,
        capability: Option<&QueryCapability>,
    ) -> Result<QueryEvaluation, VaultError> {
        let doc = self.require_object(query_id, &ObjectType::Query)?;
        let source = load_source(&doc)?;
        let objects = if source.types.is_empty() {
            Vec::new()
        } else {
            let query = crate::store::projection::ObjectQuery::in_space(&doc.space_id)
                .with_types(source.types.clone());
            self.query_page(&query, capability)?.rows
        };
        Ok(QueryEvaluation {
            query_id: doc.id,
            source,
            objects,
        })
    }

    /// List-view rows for a query, in title order. This is not a collection snapshot.
    pub fn list_view(
        &self,
        query_id: &str,
        capability: Option<&QueryCapability>,
    ) -> Result<Vec<ObjectDoc>, VaultError> {
        let mut evaluation = self.evaluate_query_object(query_id, capability)?;
        evaluation
            .objects
            .sort_by(|left, right| left.title().cmp(right.title()).then(left.id.cmp(&right.id)));
        Ok(evaluation.objects)
    }

    /// Groups one query by a single date property. Objects with no date are omitted.
    pub fn calendar_view(
        &self,
        query_id: &str,
        date_property: &str,
        capability: Option<&QueryCapability>,
    ) -> Result<Vec<CalendarDayGroup>, VaultError> {
        let evaluation = self.evaluate_query_object(query_id, capability)?;
        Ok(group_by_date(&evaluation.objects, date_property))
    }

    /// Stores an ordered membership list on a collection object.
    pub fn create_collection_object(
        &self,
        space_id: &str,
        title: &str,
        member_ids: &[String],
    ) -> Result<ObjectDoc, VaultError> {
        let doc = self.create_object(space_id, ObjectType::Collection, title, None)?;
        self.set_collection_order(&doc.id, member_ids)
    }

    /// Replaces the collection's ordered membership list.
    pub fn set_collection_order(
        &self,
        collection_id: &str,
        member_ids: &[String],
    ) -> Result<ObjectDoc, VaultError> {
        let _doc = self.require_object(collection_id, &ObjectType::Collection)?;
        let ordered = dedupe_ids(member_ids);
        // Rewrite the Automerge list in place so concurrent appends can merge.
        self.apply_local(collection_id, |managed| {
            let am = managed.automerge_mut();
            let map_id = match am
                .get(automerge::ROOT, "public_props")
                .map_err(|e| VaultError::InvalidInput(e.to_string()))?
            {
                Some((automerge::Value::Object(automerge::ObjType::Map), id)) => id,
                _ => am
                    .put_object(automerge::ROOT, "public_props", automerge::ObjType::Map)
                    .map_err(|e| VaultError::InvalidInput(e.to_string()))?,
            };
            let list_id = match am
                .get(&map_id, MEMBERS)
                .map_err(|e| VaultError::InvalidInput(e.to_string()))?
            {
                Some((automerge::Value::Object(automerge::ObjType::List), id)) => id,
                _ => am
                    .put_object(&map_id, MEMBERS, automerge::ObjType::List)
                    .map_err(|e| VaultError::InvalidInput(e.to_string()))?,
            };
            let len = am.length(&list_id);
            for i in (0..len).rev() {
                let _ = am.delete(&list_id, i);
            }
            for (i, id) in ordered.iter().enumerate() {
                am.insert(&list_id, i, id.as_str())
                    .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
            }
            am.commit();
            managed.sync_doc_from_automerge()?;
            Ok(())
        })
    }

    /// Resolves the stored membership list through [`Self::query_objects`], in stored order.
    pub fn collection_members(
        &self,
        collection_id: &str,
        capability: Option<&QueryCapability>,
    ) -> Result<Vec<ObjectDoc>, VaultError> {
        let doc = self.require_object(collection_id, &ObjectType::Collection)?;
        let ids = member_ids(&doc);
        let all = self.query_objects(&doc.space_id, None, &[], capability)?;
        let by_id: BTreeMap<String, ObjectDoc> =
            all.into_iter().map(|doc| (doc.id.clone(), doc)).collect();
        let mut members = Vec::new();
        for id in ids {
            if let Some(member) = by_id.get(&id) {
                members.push(member.clone());
            }
        }
        Ok(members)
    }

    /// Records an inline query or collection block on a page.
    pub fn set_page_inline_block(
        &self,
        page_id: &str,
        kind: InlineBlockKind,
        source_id: &str,
    ) -> Result<ObjectDoc, VaultError> {
        let _page = self.require_object(page_id, &ObjectType::Page)?;
        let token = format!("{}:{source_id}", kind.as_str());
        self.set_typed_property(page_id, INLINE_BLOCK, PropertyValue::Text(token), true)
    }

    /// Loads the page's inline block and evaluates it through the query or collection API.
    pub fn page_inline_rows(
        &self,
        page_id: &str,
        capability: Option<&QueryCapability>,
    ) -> Result<InlineBlockRows, VaultError> {
        let page = self.require_object(page_id, &ObjectType::Page)?;
        let raw = text_prop(&page, INLINE_BLOCK)
            .ok_or_else(|| VaultError::ObjectNotFound(format!("{page_id} has no inline block")))?;
        let (kind, source_id) = parse_inline_block(raw).ok_or_else(|| {
            VaultError::ObjectNotFound(format!("inline block on {page_id} is invalid"))
        })?;
        let rows = match kind {
            InlineBlockKind::Query => self.evaluate_query_object(&source_id, capability)?.objects,
            InlineBlockKind::Collection => self.collection_members(&source_id, capability)?,
        };
        Ok(InlineBlockRows {
            kind,
            source_id,
            rows,
        })
    }

    /// Stores shared filters, sorts, and columns on a view object.
    pub fn save_shared_view(
        &self,
        space_id: &str,
        view_id: Option<&str>,
        name: &str,
        filters: &[FilterPredicate],
        sorts: &[SortRule],
        columns: &[String],
    ) -> Result<SavedViewRecord, VaultError> {
        let existing = view_id
            .map(str::trim)
            .filter(|id| !id.is_empty())
            .and_then(|id| self.get_object(id).ok().flatten());
        let doc = if let Some(existing) = existing {
            self.update_object_title(&existing.id, name)?
        } else {
            self.create_object(space_id, ObjectType::View, name, None)?
        };
        let doc = self.set_typed_property(
            &doc.id,
            FILTERS,
            PropertyValue::Text(serde_json::to_string(filters)?),
            true,
        )?;
        let doc = self.set_typed_property(
            &doc.id,
            SORTS,
            PropertyValue::Text(serde_json::to_string(sorts)?),
            true,
        )?;
        let doc = self.set_typed_property(
            &doc.id,
            COLUMNS,
            PropertyValue::MultiSelect(dedupe_ids(columns)),
            true,
        )?;
        shared_view_from_doc(&doc)
    }

    /// Reads the shared filters, sorts, and columns stored on a view object.
    pub fn read_shared_view(&self, view_id: &str) -> Result<SavedViewRecord, VaultError> {
        let doc = self.require_object(view_id, &ObjectType::View)?;
        shared_view_from_doc(&doc)
    }

    /// Writes device-only display choices. The view object is left unchanged.
    pub fn set_device_display(
        &self,
        view_id: &str,
        display: &DeviceDisplay,
    ) -> Result<(), VaultError> {
        write_device_display_file(self.side_key().as_ref(), self.data_dir(), view_id, display)
    }

    /// Reads device-only display choices. Missing entries use the device default.
    pub fn device_display(&self, view_id: &str) -> Result<DeviceDisplay, VaultError> {
        read_device_display_file(self.side_key().as_ref(), self.data_dir(), view_id)
    }

    /// Remembers that this Space's home surface is the link graph.
    pub fn set_space_home_graph(&self, space_id: &str) -> Result<(), VaultError> {
        let mut file = read_space_homes(self.side_key().as_ref(), self.data_dir())?;
        file.homes.insert(space_id.to_string(), "graph".to_string());
        write_json(
            self.side_key().as_ref(),
            self.data_dir(),
            SPACE_HOME_FILE,
            &file,
        )
    }

    /// The stored Space home kind, when one has been chosen.
    pub fn space_home_kind(&self, space_id: &str) -> Result<Option<String>, VaultError> {
        let file = read_space_homes(self.side_key().as_ref(), self.data_dir())?;
        Ok(file.homes.get(space_id).cloned())
    }

    /// Thin shim: stores targets on the `links` Objects property so derived links refill.
    /// Older vaults stored this as MultiSelect; those values are still read.
    pub fn set_object_links(
        &self,
        object_id: &str,
        target_ids: &[String],
    ) -> Result<ObjectDoc, VaultError> {
        let _doc = self
            .get_object(object_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))?;
        self.set_typed_property(
            object_id,
            LINKS,
            PropertyValue::Objects(dedupe_ids(target_ids)),
            true,
        )
    }

    /// Graph of links in a Space. Nodes and edges come from [`Self::query_objects`].
    pub fn link_graph(
        &self,
        space_id: &str,
        capability: Option<&QueryCapability>,
    ) -> Result<LinkGraph, VaultError> {
        let docs = self.query_objects(space_id, None, &[], capability)?;
        Ok(graph_from_docs(docs))
    }

    /// Links and backlinks for the open object, read from the derived link table.
    pub fn object_link_panel(
        &self,
        object_id: &str,
        capability: Option<&QueryCapability>,
    ) -> Result<ObjectLinkPanel, VaultError> {
        let focus = self
            .get_object(object_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))?;
        let docs = self.query_objects(&focus.space_id, None, &[], capability)?;
        let Some(focus) = docs.iter().find(|doc| doc.id == object_id) else {
            return Ok(ObjectLinkPanel {
                object_id: object_id.to_string(),
                links: Vec::new(),
                backlinks: Vec::new(),
            });
        };
        let by_id: BTreeMap<&str, &ObjectDoc> =
            docs.iter().map(|doc| (doc.id.as_str(), doc)).collect();
        let mut links = Vec::new();
        for target_id in self.links_of(object_id)? {
            if let Some(target) = by_id.get(target_id.as_str()) {
                links.push((*target).clone());
            }
        }
        let mut backlinks = Vec::new();
        for source_id in self.backlinks_of(object_id)? {
            if source_id == focus.id {
                continue;
            }
            if let Some(source) = by_id.get(source_id.as_str()) {
                backlinks.push((*source).clone());
            }
        }
        backlinks
            .sort_by(|left, right| left.title().cmp(right.title()).then(left.id.cmp(&right.id)));
        Ok(ObjectLinkPanel {
            object_id: focus.id.clone(),
            links,
            backlinks,
        })
    }

    fn require_object(
        &self,
        object_id: &str,
        expected: &ObjectType,
    ) -> Result<ObjectDoc, VaultError> {
        let doc = self
            .get_object(object_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))?;
        if &doc.object_type != expected {
            return Err(VaultError::ObjectNotFound(format!(
                "{object_id} is not {}",
                expected.canonical_name()
            )));
        }
        Ok(doc)
    }
}

pub fn read_device_display_file(
    key: Option<&SideFileKey>,
    dir: &Path,
    view_id: &str,
) -> Result<DeviceDisplay, VaultError> {
    let file = read_device_file(key, dir)?;
    Ok(file
        .views
        .get(view_id)
        .cloned()
        .unwrap_or_else(DeviceDisplay::on_device_default))
}

pub fn write_device_display_file(
    key: Option<&SideFileKey>,
    dir: &Path,
    view_id: &str,
    display: &DeviceDisplay,
) -> Result<(), VaultError> {
    let mut file = read_device_file(key, dir)?;
    file.views.insert(view_id.to_string(), display.clone());
    write_json(key, dir, DEVICE_FILE, &file)
}

fn graph_from_docs(docs: Vec<ObjectDoc>) -> LinkGraph {
    let by_id: BTreeMap<String, ObjectDoc> = docs
        .iter()
        .map(|doc| (doc.id.clone(), doc.clone()))
        .collect();
    let mut edges = Vec::new();
    let mut seen = BTreeSet::new();
    for doc in &docs {
        for target_id in outgoing_ids(doc) {
            if target_id == doc.id {
                continue;
            }
            let Some(target) = by_id.get(&target_id) else {
                continue;
            };
            if !seen.insert((doc.id.clone(), target_id.clone())) {
                continue;
            }
            edges.push(LinkEdge {
                source_id: doc.id.clone(),
                source_title: doc.title().to_string(),
                target_id: target.id.clone(),
                target_title: target.title().to_string(),
            });
        }
    }
    edges.sort_by(|left, right| {
        left.source_title
            .cmp(&right.source_title)
            .then(left.target_title.cmp(&right.target_title))
            .then(left.source_id.cmp(&right.source_id))
            .then(left.target_id.cmp(&right.target_id))
    });
    let mut node_ids = BTreeSet::new();
    for edge in &edges {
        node_ids.insert(edge.source_id.clone());
        node_ids.insert(edge.target_id.clone());
    }
    let mut nodes: Vec<ObjectDoc> = node_ids
        .into_iter()
        .filter_map(|id| by_id.get(&id).cloned())
        .collect();
    nodes.sort_by(|left, right| left.title().cmp(right.title()).then(left.id.cmp(&right.id)));
    LinkGraph { nodes, edges }
}

fn group_by_date(docs: &[ObjectDoc], date_property: &str) -> Vec<CalendarDayGroup> {
    let mut buckets: BTreeMap<String, Vec<ObjectDoc>> = BTreeMap::new();
    for doc in docs {
        let Some(day) = property(doc, date_property).and_then(calendar_day) else {
            continue;
        };
        buckets.entry(day).or_default().push(doc.clone());
    }
    buckets
        .into_iter()
        .map(|(day, mut objects)| {
            objects.sort_by(|left, right| {
                left.title().cmp(right.title()).then(left.id.cmp(&right.id))
            });
            CalendarDayGroup { day, objects }
        })
        .collect()
}

fn calendar_day(value: &PropertyValue) -> Option<String> {
    match value {
        PropertyValue::DateTime(millis) => day_from_millis(*millis),
        PropertyValue::Number(number) => day_from_millis(*number as i64),
        PropertyValue::Text(text) => {
            let text = text.trim();
            if text.len() >= 10
                && text.as_bytes().get(4) == Some(&b'-')
                && text.as_bytes().get(7) == Some(&b'-')
            {
                Some(text[..10].to_string())
            } else {
                None
            }
        }
        PropertyValue::Select(_)
        | PropertyValue::Boolean(_)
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

fn day_from_millis(millis: i64) -> Option<String> {
    chrono::DateTime::from_timestamp_millis(millis)
        .map(|instant| instant.format("%Y-%m-%d").to_string())
}

fn load_source(doc: &ObjectDoc) -> Result<QuerySource, VaultError> {
    let mut types = match text_prop(doc, SOURCE_TYPES) {
        Some(raw) if !raw.is_empty() => serde_json::from_str(raw).unwrap_or_default(),
        _ => Vec::new(),
    };
    if types.is_empty() {
        if let Some(PropertyValue::MultiSelect(ids)) = property(doc, SOURCE_TYPE_IDS_KEY) {
            types = ids
                .iter()
                .map(|name| {
                    ObjectType::from_canonical_name(name)
                        .unwrap_or_else(|| ObjectType::Custom(name.clone()))
                })
                .collect();
        }
    }
    let properties = match property(doc, SOURCE_PROPERTIES) {
        Some(PropertyValue::MultiSelect(values)) => values.clone(),
        Some(PropertyValue::Text(raw)) if !raw.is_empty() => serde_json::from_str(raw)?,
        _ => Vec::new(),
    };
    Ok(QuerySource { types, properties })
}

fn default_query_columns() -> Vec<ViewColumn> {
    ["name", "status", "done", "due_date", "priority"]
        .into_iter()
        .map(|key| ViewColumn {
            property_key: key.to_string(),
            visible: true,
            width: 160,
            summary: Summary::None,
        })
        .collect()
}

fn shared_view_from_doc(doc: &ObjectDoc) -> Result<SavedViewRecord, VaultError> {
    let filters = match text_prop(doc, FILTERS) {
        Some(raw) if !raw.is_empty() => serde_json::from_str(raw)?,
        _ => Vec::new(),
    };
    let sorts = match text_prop(doc, SORTS) {
        Some(raw) if !raw.is_empty() => serde_json::from_str(raw)?,
        _ => Vec::new(),
    };
    let columns = match property(doc, COLUMNS) {
        Some(PropertyValue::MultiSelect(values)) => values.clone(),
        Some(PropertyValue::Text(raw)) if !raw.is_empty() => serde_json::from_str(raw)?,
        _ => Vec::new(),
    };
    Ok(SavedViewRecord {
        view_id: doc.id.clone(),
        name: doc.title().to_string(),
        filters,
        sorts,
        columns,
    })
}

fn member_ids(doc: &ObjectDoc) -> Vec<String> {
    match property(doc, MEMBERS) {
        Some(PropertyValue::MultiSelect(values)) => values.clone(),
        _ => Vec::new(),
    }
}

fn outgoing_ids(doc: &ObjectDoc) -> Vec<String> {
    let mut ids = Vec::new();
    match property(doc, LINKS) {
        Some(PropertyValue::MultiSelect(values) | PropertyValue::Objects(values)) => {
            ids.extend(values.clone());
        }
        Some(PropertyValue::Object(target)) if !target.is_empty() => ids.push(target.clone()),
        _ => {}
    }
    let mut keys: Vec<&String> = doc
        .public_properties
        .keys()
        .chain(doc.private_properties.keys())
        .collect();
    keys.sort();
    keys.dedup();
    for key in keys {
        if key == LINKS {
            continue;
        }
        if let Some(value) = property(doc, key) {
            ids.extend(crate::library::linked_object_ids(value));
        }
    }
    dedupe_ids(&ids)
}

fn parse_inline_block(raw: &str) -> Option<(InlineBlockKind, String)> {
    if let Some(id) = raw.strip_prefix("query:") {
        if id.is_empty() {
            None
        } else {
            Some((InlineBlockKind::Query, id.to_string()))
        }
    } else if let Some(id) = raw.strip_prefix("collection:") {
        if id.is_empty() {
            None
        } else {
            Some((InlineBlockKind::Collection, id.to_string()))
        }
    } else {
        None
    }
}

fn property<'a>(doc: &'a ObjectDoc, key: &str) -> Option<&'a PropertyValue> {
    crate::doc_property(doc, key)
}

fn text_prop<'a>(doc: &'a ObjectDoc, key: &str) -> Option<&'a str> {
    match property(doc, key) {
        Some(PropertyValue::Text(value)) => Some(value.as_str()),
        _ => None,
    }
}

fn dedupe_ids(ids: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for id in ids {
        let id = id.trim();
        if id.is_empty() || out.iter().any(|existing| existing == id) {
            continue;
        }
        out.push(id.to_string());
    }
    out
}

fn read_device_file(
    key: Option<&SideFileKey>,
    dir: &Path,
) -> Result<DeviceDisplayFile, VaultError> {
    read_json(key, dir, DEVICE_FILE)
}

fn read_space_homes(key: Option<&SideFileKey>, dir: &Path) -> Result<SpaceHomeFile, VaultError> {
    read_json(key, dir, SPACE_HOME_FILE)
}

fn read_json<T: DeserializeOwned + Default>(
    key: Option<&SideFileKey>,
    dir: &Path,
    name: &str,
) -> Result<T, VaultError> {
    let Some(raw) = read_side_file(key, "state-json", &dir.join(name))? else {
        return Ok(T::default());
    };
    if raw.iter().all(u8::is_ascii_whitespace) {
        return Ok(T::default());
    }
    Ok(serde_json::from_slice(&raw)?)
}

fn write_json<T: Serialize>(
    key: Option<&SideFileKey>,
    dir: &Path,
    name: &str,
    value: &T,
) -> Result<(), VaultError> {
    fs::create_dir_all(dir)?;
    write_side_file(
        key,
        "state-json",
        &dir.join(name),
        &serde_json::to_vec(value)?,
    )
}
