//! View storage, `query_view`, and related VaultManager APIs (`ENG.VLT.340.*.COR`).

use automerge::transaction::Transactable;
use automerge::{AutoCommit, ObjType, ReadDoc, ScalarValue, Value};
use chrono::{Datelike, TimeZone};
use std::collections::{BTreeMap, BTreeSet};

use crate::library::object_uses_property;
use crate::model::date_span::{self, DateSpan};
use crate::model::dates::{self, DateObject, DATE_KEY_PROP, SYSTEM_DATE_TYPE};
use crate::model::file_object::{self, FILE_CID_KEY, FILE_MIME_KEY, FILE_NAME_KEY, FILE_SIZE_KEY};
use crate::model::links;
use crate::model::property_object::property_key_of;
use crate::model::view::{
    filter_group_to_tree, filter_tree_to_group, predicates_to_tree, tree_to_predicates, Condition,
    FilterTree, FilterValue, RelativeDate, SortRule, Summary, ViewColumn, ViewContext, ViewDef,
    ViewGroup, ViewLayout, ViewResult, ViewWindow,
};
use crate::schema_objects::type_uses_property;
use crate::sprint22::FilterGroup;
use crate::sprint32::CalendarDay;
use crate::types::{
    Blake3Hash, FilterPredicate, LegacyViewMode, ObjectDoc, ObjectType, PropertyValue,
    QueryCapability, ViewProperties,
};
use crate::vault::{VaultError, VaultManager};

pub const VIEW_PROP_PREFIX: &str = "__view__";
pub const VIEW_ORDER_KEY: &str = "view_order";
pub const MEMBERS_KEY: &str = "members";
pub const ARCHIVED_KEY: &str = "archived";
pub const FAVORITES_TYPE: &str = "system/favorites";
pub const FAVORITES_IDS_KEY: &str = "favorite_ids";
pub const SOURCE_TYPE_IDS_KEY: &str = "source_type_ids";
pub const SOURCE_PROPERTY_IDS_KEY: &str = "source_property_ids";
pub const VIEWS_PROP_MIRROR: &str = "views_json";

fn view_prop_key(view_id: &str) -> String {
    format!("{VIEW_PROP_PREFIX}{view_id}")
}

impl VaultManager {
    /// List view definitions stored on a type, query, or collection owner object.
    pub fn views_of(&self, owner_id: &str) -> Result<Vec<ViewDef>, VaultError> {
        let doc = self
            .get_object(owner_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(owner_id.to_string()))?;
        Ok(read_views_from_doc(&doc))
    }

    /// Insert or replace a view by id on the owner object.
    ///
    /// Each view is a distinct public property (`__view__<id>`), so two devices
    /// adding different views merge without conflicting on one map object.
    pub fn save_view(&self, owner_id: &str, view: &ViewDef) -> Result<(), VaultError> {
        if view.id.trim().is_empty() {
            return Err(VaultError::InvalidInput("view id required".into()));
        }
        let encoded = serde_json::to_string(view)?;
        let key = view_prop_key(&view.id);
        self.apply_local(owner_id, |managed| {
            managed.set_property(false, key, PropertyValue::Text(encoded))?;
            let mut order = read_id_list(managed, VIEW_ORDER_KEY);
            if !order.iter().any(|id| id == &view.id) {
                order.push(view.id.clone());
                // Prefer list-append when possible for merge-friendly order.
                append_id_to_list_prop(managed, VIEW_ORDER_KEY, &view.id)?;
            }
            let _ = order;
            Ok(())
        })?;
        Ok(())
    }

    /// Delete a view; refuses to delete the last remaining view.
    pub fn delete_view(&self, owner_id: &str, view_id: &str) -> Result<(), VaultError> {
        let current = self.views_of(owner_id)?;
        if current.len() <= 1 {
            return Err(VaultError::InvalidInput(
                "cannot delete the last view".into(),
            ));
        }
        if !current.iter().any(|v| v.id == view_id) {
            return Err(VaultError::ObjectNotFound(view_id.to_string()));
        }
        let key = view_prop_key(view_id);
        self.apply_local(owner_id, |managed| {
            managed.doc.public_properties.remove(&key);
            // Clear the property in Automerge by writing empty then removing from map via set empty text + order update.
            managed.set_property(false, key, PropertyValue::Text(String::new()))?;
            let order: Vec<String> = read_id_list(managed, VIEW_ORDER_KEY)
                .into_iter()
                .filter(|id| id != view_id)
                .collect();
            managed.set_property(false, VIEW_ORDER_KEY, PropertyValue::MultiSelect(order))?;
            Ok(())
        })?;
        Ok(())
    }

    /// Reorder views on the owner object.
    pub fn reorder_views(&self, owner_id: &str, ordered_ids: &[String]) -> Result<(), VaultError> {
        let existing: BTreeSet<String> =
            self.views_of(owner_id)?.into_iter().map(|v| v.id).collect();
        for id in ordered_ids {
            if !existing.contains(id) {
                return Err(VaultError::ObjectNotFound(id.clone()));
            }
        }
        let mut order = ordered_ids.to_vec();
        for id in existing {
            if !order.iter().any(|x| x == &id) {
                order.push(id);
            }
        }
        self.set_typed_property(
            owner_id,
            VIEW_ORDER_KEY,
            PropertyValue::MultiSelect(order),
            true,
        )?;
        Ok(())
    }

    /// Evaluate one saved view: source, filters, sorts, manual order, groups, summaries, paging.
    ///
    /// Calendar days are the device's local days.
    pub fn query_view(
        &self,
        owner_id: &str,
        view_id: &str,
        ctx: &ViewContext,
        offset: usize,
        limit: usize,
        capability: Option<&QueryCapability>,
    ) -> Result<ViewResult, VaultError> {
        self.query_view_in_zone(
            owner_id,
            view_id,
            ctx,
            offset,
            limit,
            &chrono::Local,
            capability,
        )
    }

    /// [`Self::query_view`] with Calendar days worked out in `tz`.
    pub fn query_view_in_zone<Tz: TimeZone>(
        &self,
        owner_id: &str,
        view_id: &str,
        ctx: &ViewContext,
        offset: usize,
        limit: usize,
        tz: &Tz,
        capability: Option<&QueryCapability>,
    ) -> Result<ViewResult, VaultError> {
        let (owner, view) = self.owner_and_view(owner_id, view_id)?;
        let (docs, total) =
            self.rows_for_view(&owner, &view, ctx, Some((offset, limit)), capability)?;

        let summaries = compute_summaries(&docs, &view.columns);
        let groups = if matches!(view.layout, ViewLayout::Calendar) {
            let dates = self.view_dates(&owner.space_id, &view)?;
            build_calendar_groups(&docs, &dates, tz)
        } else {
            build_groups(&docs, &view)
        };

        Ok(ViewResult {
            rows: docs,
            total,
            groups,
            summaries,
        })
    }

    /// The view's rows whose start to end overlaps `[from_ms, to_ms)`, plus its rows with no start.
    ///
    /// Filters and sorts are the view's own. Schedule always orders by time; the other layouts
    /// order by start only when the view has no sorts or manual order. Days begin at midnight in
    /// `tz`. `limit` applies to `rows` and to `undated` separately.
    pub fn query_view_window<Tz: TimeZone>(
        &self,
        owner_id: &str,
        view_id: &str,
        ctx: &ViewContext,
        from_ms: i64,
        to_ms: i64,
        limit: usize,
        tz: &Tz,
        capability: Option<&QueryCapability>,
    ) -> Result<ViewWindow, VaultError> {
        if from_ms >= to_ms {
            return Err(VaultError::InvalidInput(
                "view window must end after it starts".into(),
            ));
        }
        let (owner, view) = self.owner_and_view(owner_id, view_id)?;
        let (docs, _) = self.rows_for_view(&owner, &view, ctx, None, capability)?;
        let dates = self.view_dates(&owner.space_id, &view)?;

        let mut dated = Vec::new();
        let mut undated = Vec::new();
        for doc in docs {
            match dates.span_of(&doc, tz) {
                Some(span) if span.overlaps(from_ms, to_ms) => dated.push((span, doc)),
                Some(_) => {}
                None => undated.push(doc),
            }
        }
        let by_time = matches!(view.layout, ViewLayout::Schedule)
            || (view.sorts.is_empty() && view.manual_order.is_empty());
        if by_time {
            dated.sort_by(|(a, a_doc), (b, b_doc)| {
                (a.start_ms, a.end_ms, a_doc.title(), &a_doc.id).cmp(&(
                    b.start_ms,
                    b.end_ms,
                    b_doc.title(),
                    &b_doc.id,
                ))
            });
        }
        let truncated = dated.len() > limit || undated.len() > limit;
        dated.truncate(limit);
        undated.truncate(limit);
        Ok(ViewWindow {
            rows: dated.into_iter().map(|(_, doc)| doc).collect(),
            undated,
            truncated,
        })
    }

    fn owner_and_view(
        &self,
        owner_id: &str,
        view_id: &str,
    ) -> Result<(ObjectDoc, ViewDef), VaultError> {
        let owner = self
            .get_object(owner_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(owner_id.to_string()))?;
        let view = read_views_from_doc(&owner)
            .into_iter()
            .find(|v| v.id == view_id)
            .ok_or_else(|| VaultError::ObjectNotFound(view_id.to_string()))?;
        Ok((owner, view))
    }

    /// Start and End bindings of a date layout, with what the library says about their values.
    fn view_dates(&self, space_id: &str, view: &ViewDef) -> Result<ViewDates, VaultError> {
        let binding = |key: &str| -> Result<DateBinding, VaultError> {
            let library_key = match key {
                "due" | "due_at" => crate::DUE_DATE_KEY,
                other => other,
            };
            Ok(DateBinding {
                key: key.to_string(),
                includes_time: self
                    .library_property(space_id, library_key)?
                    .map(|record| record.date_includes_time),
            })
        };
        Ok(ViewDates {
            layout: view.layout,
            start: binding(view.date_property.as_deref().unwrap_or(crate::DUE_DATE_KEY))?,
            end: view.end_property.as_deref().map(binding).transpose()?,
        })
    }

    /// The view's filtered and ordered rows, one page or all of them, with the full count.
    fn rows_for_view(
        &self,
        owner: &ObjectDoc,
        view: &ViewDef,
        ctx: &ViewContext,
        page: Option<(usize, usize)>,
        capability: Option<&QueryCapability>,
    ) -> Result<(Vec<ObjectDoc>, usize), VaultError> {
        let include_archived = filter_asks_for_archived(&view.filter);
        let mut docs;
        if matches!(
            owner.object_type,
            ObjectType::Query | ObjectType::TypeObject
        ) {
            let sql_ready = crate::model::view::filter_tree_is_sql_ready(&view.filter);
            let types = self.source_types_for_owner(owner)?;
            if types.is_empty() {
                return Ok((Vec::new(), 0));
            }
            let filters = if sql_ready {
                crate::model::view::tree_to_predicates(&view.filter)
            } else {
                Vec::new()
            };
            let sort: Vec<(String, bool)> = view
                .sorts
                .iter()
                .map(|rule| (rule.property_key.clone(), !rule.descending))
                .collect();
            let mut query = crate::store::projection::ObjectQuery::in_space(&owner.space_id)
                .with_types(types)
                .with_filters(filters)
                .with_sort(sort);
            if let (true, Some((offset, limit))) = (sql_ready, page) {
                query = query.with_page(offset, limit);
            }
            let result = self.query_page(&query, capability)?;
            docs = result.rows;
            if sql_ready {
                apply_manual_order(&mut docs, &view.manual_order);
                return Ok((docs, result.total));
            }
        } else {
            docs = self.resolve_view_source(owner, capability)?;
        }
        if !include_archived {
            docs.retain(|doc| !is_archived(doc));
        }
        docs.retain(|doc| eval_filter_tree(doc, &view.filter, ctx));
        sort_docs(&mut docs, &view.sorts);
        apply_manual_order(&mut docs, &view.manual_order);
        let total = docs.len();
        if let Some((offset, limit)) = page {
            docs = docs.into_iter().skip(offset).take(limit).collect();
        }
        Ok((docs, total))
    }

    pub fn links_of(&self, object_id: &str) -> Result<Vec<String>, VaultError> {
        links::links_of(self.indexer.connection(), object_id)
    }

    pub fn backlinks_of(&self, object_id: &str) -> Result<Vec<String>, VaultError> {
        links::backlinks_of(self.indexer.connection(), object_id)
    }

    /// Addressable date page listing the four day groups. Creates `date/<YYYY-MM-DD>` only when written.
    pub fn date_object(&self, space_id: &str, day: CalendarDay) -> Result<DateObject, VaultError> {
        let day_str = day.as_str().to_string();
        let key = DateObject::key_for_day(&day);
        let (start_ms, end_ms) = dates::day_window_ms(&day).unwrap_or((0, 0));
        let all = self.query_objects(space_id, None, &[], Some(&QueryCapability::owner()))?;

        let existing = all.iter().find(|doc| doc.id == key).cloned();

        let mut mentions = Vec::new();
        let mut date_property_hits = Vec::new();
        let mut created_that_day = Vec::new();
        let mut modified_that_day = Vec::new();

        for doc in all {
            if doc.id == key {
                continue;
            }
            if dates::doc_mentions_day(&doc, &day_str) {
                mentions.push(doc.clone());
            }
            if dates::doc_has_date_property_on_day(&doc, &day_str, start_ms, end_ms) {
                date_property_hits.push(doc.clone());
            }
            if doc.created_at >= start_ms && doc.created_at < end_ms {
                created_that_day.push(doc.clone());
            }
            if doc.updated_at >= start_ms && doc.updated_at < end_ms {
                modified_that_day.push(doc.clone());
            }
        }

        Ok(DateObject {
            day: day_str,
            object_id: existing.map(|d| d.id),
            mentions,
            date_property_hits,
            created_that_day,
            modified_that_day,
        })
    }

    /// Create a file/image/video/audio object pointing at CAS bytes (no SQLite blob table).
    pub fn create_file_object(
        &self,
        space_id: &str,
        name: &str,
        mime: &str,
        cid: &str,
        size: u64,
    ) -> Result<ObjectDoc, VaultError> {
        let object_type = file_object::object_type_for_mime(mime);
        let doc = self.create_object(space_id, object_type, name, None)?;
        let doc = self.set_typed_property(
            &doc.id,
            FILE_CID_KEY,
            PropertyValue::CidAttachment(Blake3Hash::from_hex(cid)),
            true,
        )?;
        let doc = self.set_typed_property(
            &doc.id,
            FILE_MIME_KEY,
            PropertyValue::Text(mime.into()),
            true,
        )?;
        let doc = self.set_typed_property(
            &doc.id,
            FILE_SIZE_KEY,
            PropertyValue::Number(size as f64),
            true,
        )?;
        let doc = self.set_typed_property(
            &doc.id,
            FILE_NAME_KEY,
            PropertyValue::Text(name.into()),
            true,
        )?;
        Ok(doc)
    }

    /// Write bytes into CAS (sealed with the space read key) and create a file object.
    pub fn create_file_object_from_bytes(
        &self,
        space_id: &str,
        name: &str,
        mime: &str,
        bytes: &[u8],
    ) -> Result<ObjectDoc, VaultError> {
        let keys = self
            .space_keys_for(space_id)
            .ok_or_else(|| VaultError::InvalidInput(format!("no space keys for {space_id}")))?;
        let cid = file_object::put_cas_bytes_sealed(self.data_dir(), space_id, &keys, bytes)?;
        self.create_file_object(space_id, name, mime, cid.as_str(), bytes.len() as u64)
    }

    /// Ensure a writable date object exists (`date/<YYYY-MM-DD>`).
    pub fn ensure_date_object(
        &self,
        space_id: &str,
        day: &CalendarDay,
    ) -> Result<ObjectDoc, VaultError> {
        let key = DateObject::key_for_day(day);
        if let Some(existing) = self.get_object(&key)? {
            return Ok(existing);
        }
        let created = self.create_object_with_id(
            &key,
            space_id,
            ObjectType::Custom(SYSTEM_DATE_TYPE.into()),
            day.as_str(),
            None,
        )?;
        self.set_typed_property(
            &created.id,
            DATE_KEY_PROP,
            PropertyValue::Text(key.clone()),
            true,
        )?;
        self.get_object(&key)?
            .ok_or_else(|| VaultError::ObjectNotFound(key))
    }

    /// Mark archived (bin) state on the object document.
    pub fn set_archived(&self, object_id: &str, archived: bool) -> Result<ObjectDoc, VaultError> {
        self.set_typed_property(
            object_id,
            ARCHIVED_KEY,
            PropertyValue::Boolean(archived),
            true,
        )
    }

    pub fn is_object_archived(&self, object_id: &str) -> Result<bool, VaultError> {
        let doc = self
            .get_object(object_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))?;
        Ok(is_archived(&doc))
    }

    /// Favourites list on the per-space `system/favorites` object.
    pub fn favorites_object_id(space_id: &str) -> String {
        format!("favorites-{space_id}")
    }

    pub fn ensure_favorites_object(&self, space_id: &str) -> Result<ObjectDoc, VaultError> {
        let id = Self::favorites_object_id(space_id);
        if let Some(doc) = self.get_object(&id)? {
            return Ok(doc);
        }
        self.create_object_with_id(
            &id,
            space_id,
            ObjectType::Custom(FAVORITES_TYPE.into()),
            "Favorites",
            None,
        )
    }

    pub fn add_favorite(&self, space_id: &str, object_id: &str) -> Result<(), VaultError> {
        let fav = self.ensure_favorites_object(space_id)?;
        self.apply_local(&fav.id, |managed| {
            let mut ids = read_id_list(managed, FAVORITES_IDS_KEY);
            if !ids.iter().any(|id| id == object_id) {
                ids.push(object_id.to_string());
            }
            managed.set_property(false, FAVORITES_IDS_KEY, PropertyValue::MultiSelect(ids))?;
            Ok(())
        })?;
        Ok(())
    }

    pub fn list_favorite_ids(&self, space_id: &str) -> Result<Vec<String>, VaultError> {
        let id = Self::favorites_object_id(space_id);
        let Some(doc) = self.get_object(&id)? else {
            return Ok(Vec::new());
        };
        Ok(match doc.public_properties.get(FAVORITES_IDS_KEY) {
            Some(PropertyValue::MultiSelect(ids)) => ids.clone(),
            Some(PropertyValue::MultiValueConflict(branches)) => {
                let mut out = BTreeSet::new();
                for branch in branches {
                    if let PropertyValue::MultiSelect(ids) = branch {
                        out.extend(ids.iter().cloned());
                    }
                }
                out.into_iter().collect()
            }
            _ => Vec::new(),
        })
    }

    /// Append a member id onto a collection's Automerge members list (merge-friendly).
    pub fn append_collection_member(
        &self,
        collection_id: &str,
        member_id: &str,
    ) -> Result<ObjectDoc, VaultError> {
        self.apply_local(collection_id, |managed| {
            append_id_to_list_prop(managed, MEMBERS_KEY, member_id)?;
            Ok(())
        })
    }

    pub fn refill_object_links(&self, doc: &ObjectDoc) -> Result<(), VaultError> {
        links::refill_links_for_object(self.indexer.connection(), doc)
    }

    /// The object types whose objects `owner`'s views list. Empty for a collection.
    pub fn source_types_for_owner(&self, owner: &ObjectDoc) -> Result<Vec<ObjectType>, VaultError> {
        match &owner.object_type {
            ObjectType::Collection => Ok(Vec::new()),
            ObjectType::Query => {
                if let Some(PropertyValue::MultiSelect(type_ids)) =
                    owner.public_properties.get(SOURCE_TYPE_IDS_KEY)
                {
                    if !type_ids.is_empty() {
                        return Ok(type_ids
                            .iter()
                            .map(|type_name| {
                                ObjectType::from_canonical_name(type_name)
                                    .unwrap_or_else(|| ObjectType::Custom(type_name.clone()))
                            })
                            .collect());
                    }
                }
                if let Some(PropertyValue::Text(raw)) = owner.public_properties.get("source_types")
                {
                    if let Ok(types) = serde_json::from_str::<Vec<ObjectType>>(raw) {
                        return Ok(types);
                    }
                }
                Ok(Vec::new())
            }
            ObjectType::View => {
                let target = owner
                    .public_properties
                    .get("target_type")
                    .and_then(PropertyValue::as_text)
                    .map(|name| {
                        ObjectType::from_canonical_name(name)
                            .unwrap_or_else(|| ObjectType::Custom(name.to_string()))
                    });
                Ok(target.into_iter().collect())
            }
            // CVS.SCM.010.003 — a type's own page shows its objects.
            ObjectType::TypeObject => Ok(crate::model::type_object::type_key_of(owner)
                .map(|key| self.resolve_type_from_key(&owner.space_id, &key))
                .into_iter()
                .collect()),
            // SHL.RAL.230.002 — a property's page shows objects of the types that use it.
            ObjectType::PropertyObject => {
                let key = property_key_of(owner).unwrap_or_default();
                Ok(self
                    .type_objects(&owner.space_id)?
                    .iter()
                    .filter(|doc| type_uses_property(doc, &owner.id, &key))
                    .filter_map(crate::model::type_object::type_key_of)
                    .map(|key| self.resolve_type_from_key(&owner.space_id, &key))
                    .collect())
            }
            other => Ok(vec![other.clone()]),
        }
    }

    fn resolve_view_source(
        &self,
        owner: &ObjectDoc,
        capability: Option<&QueryCapability>,
    ) -> Result<Vec<ObjectDoc>, VaultError> {
        match &owner.object_type {
            ObjectType::Collection => self.collection_members(&owner.id, capability),
            ObjectType::Query => Ok(self.evaluate_query_object(&owner.id, capability)?.objects),
            ObjectType::View => {
                let types = self.source_types_for_owner(owner)?;
                let query = crate::store::projection::ObjectQuery::in_space(&owner.space_id)
                    .with_types(types);
                Ok(self.query_page(&query, capability)?.rows)
            }
            ObjectType::PropertyObject => {
                let key = property_key_of(owner).unwrap_or_default();
                let types = self.source_types_for_owner(owner)?;
                let mut docs = self.query_objects(&owner.space_id, None, &[], capability)?;
                docs.retain(|doc| {
                    types.contains(&doc.object_type.clone().folded())
                        || (!doc.object_type.canonical_name().starts_with("system/")
                            && object_uses_property(doc, &key))
                });
                Ok(docs)
            }
            other => self.query_objects(&owner.space_id, Some(other), &[], capability),
        }
    }

    /// One Grid view for a type's or a property's own page, created the first time it opens.
    ///
    /// It has no columns of its own, so it follows the type until someone changes them.
    pub fn ensure_schema_default_view(&self, owner_id: &str) -> Result<(), VaultError> {
        let owner = self
            .get_object(owner_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(owner_id.to_string()))?;
        if !read_views_from_doc(&owner).is_empty() {
            return Ok(());
        }
        let name = match owner.object_type {
            ObjectType::TypeObject => format!(
                "All {}",
                crate::model::type_object::type_plural_name(&owner).to_lowercase()
            ),
            ObjectType::PropertyObject => "All objects".to_string(),
            _ => {
                return Err(VaultError::InvalidInput(
                    "only a type or a property has its own page".into(),
                ))
            }
        };
        self.save_view(owner_id, &ViewDef::new("view-all", &name, ViewLayout::Grid))
    }
}

pub fn read_views_from_doc(doc: &ObjectDoc) -> Vec<ViewDef> {
    let mut by_id: BTreeMap<String, ViewDef> = BTreeMap::new();
    for (key, value) in doc
        .public_properties
        .iter()
        .chain(doc.private_properties.iter())
    {
        if key.starts_with(VIEW_PROP_PREFIX) {
            match value {
                PropertyValue::Text(json) if !json.trim().is_empty() => {
                    if let Ok(view) = serde_json::from_str::<ViewDef>(json) {
                        by_id.insert(view.id.clone(), view);
                    }
                }
                PropertyValue::MultiValueConflict(branches) => {
                    for branch in branches {
                        if let PropertyValue::Text(json) = branch {
                            if let Ok(view) = serde_json::from_str::<ViewDef>(json) {
                                by_id.entry(view.id.clone()).or_insert(view);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }
    // Also accept a mirrored JSON list when present (legacy / migration).
    if by_id.is_empty() {
        if let Some(PropertyValue::Text(json)) = doc.public_properties.get(VIEWS_PROP_MIRROR) {
            if let Ok(views) = serde_json::from_str::<Vec<ViewDef>>(json) {
                for view in views {
                    by_id.insert(view.id.clone(), view);
                }
            }
        }
    }

    let order = match doc.public_properties.get(VIEW_ORDER_KEY) {
        Some(PropertyValue::MultiSelect(ids)) => ids.clone(),
        Some(PropertyValue::MultiValueConflict(branches)) => {
            let mut out = Vec::new();
            let mut seen = BTreeSet::new();
            for branch in branches {
                if let PropertyValue::MultiSelect(ids) = branch {
                    for id in ids {
                        if seen.insert(id.clone()) {
                            out.push(id.clone());
                        }
                    }
                }
            }
            out
        }
        _ => Vec::new(),
    };

    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for id in order {
        if let Some(view) = by_id.remove(&id) {
            seen.insert(view.id.clone());
            out.push(view);
        }
    }
    for (id, view) in by_id {
        if seen.insert(id) {
            out.push(view);
        }
    }
    out
}

fn read_id_list(managed: &crate::crdt::ManagedDoc, key: &str) -> Vec<String> {
    match managed.doc.public_properties.get(key) {
        Some(PropertyValue::MultiSelect(ids)) => ids.clone(),
        Some(PropertyValue::MultiValueConflict(branches)) => {
            let mut out = BTreeSet::new();
            for branch in branches {
                if let PropertyValue::MultiSelect(ids) = branch {
                    out.extend(ids.iter().cloned());
                }
            }
            out.into_iter().collect()
        }
        _ => Vec::new(),
    }
}

fn append_id_to_list_prop(
    managed: &mut crate::crdt::ManagedDoc,
    key: &str,
    id: &str,
) -> Result<(), VaultError> {
    let am = managed.automerge_mut();
    let map_id = match am
        .get(automerge::ROOT, "public_props")
        .map_err(|e| VaultError::InvalidInput(e.to_string()))?
    {
        Some((Value::Object(ObjType::Map), id)) => id,
        _ => am
            .put_object(automerge::ROOT, "public_props", ObjType::Map)
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?,
    };
    let list_id = match am
        .get(&map_id, key)
        .map_err(|e| VaultError::InvalidInput(e.to_string()))?
    {
        Some((Value::Object(ObjType::List), id)) => id,
        _ => am
            .put_object(&map_id, key, ObjType::List)
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?,
    };
    let len = am.length(&list_id);
    for i in 0..len {
        if let Ok(Some((Value::Scalar(s), _))) = am.get(&list_id, i) {
            if let ScalarValue::Str(text) = s.as_ref() {
                if text.as_str() == id {
                    am.commit();
                    managed.sync_doc_from_automerge()?;
                    return Ok(());
                }
            }
        }
    }
    am.insert(&list_id, len, id)
        .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
    am.commit();
    managed.sync_doc_from_automerge()?;
    Ok(())
}

pub fn is_archived(doc: &ObjectDoc) -> bool {
    doc.public_properties
        .get(ARCHIVED_KEY)
        .and_then(PropertyValue::as_bool)
        .unwrap_or(false)
}

fn filter_asks_for_archived(tree: &FilterTree) -> bool {
    match tree {
        FilterTree::Rule {
            property_key,
            condition,
            value,
        } => {
            property_key == ARCHIVED_KEY
                && (matches!(
                    (condition, value),
                    (Condition::Equal, FilterValue::Bool(true))
                ) || matches!(
                    (condition, value),
                    (Condition::Equal, FilterValue::Text(t)) if t == "true"
                ))
        }
        FilterTree::All { children } | FilterTree::Any { children } => {
            children.iter().any(filter_asks_for_archived)
        }
    }
}

pub fn eval_filter_tree(doc: &ObjectDoc, tree: &FilterTree, ctx: &ViewContext) -> bool {
    match tree {
        FilterTree::All { children } => {
            children.is_empty() || children.iter().all(|c| eval_filter_tree(doc, c, ctx))
        }
        FilterTree::Any { children } => {
            !children.is_empty() && children.iter().any(|c| eval_filter_tree(doc, c, ctx))
        }
        FilterTree::Rule {
            property_key,
            condition,
            value,
        } => eval_rule(doc, property_key, *condition, value, ctx),
    }
}

fn eval_rule(
    doc: &ObjectDoc,
    property_key: &str,
    condition: Condition,
    value: &FilterValue,
    ctx: &ViewContext,
) -> bool {
    let resolved = resolve_dynamic(value, ctx);
    let actual = prop(doc, property_key);
    match condition {
        Condition::Empty => is_empty(actual),
        Condition::NotEmpty => !is_empty(actual),
        Condition::Equal => values_equal(actual, &resolved, ctx),
        Condition::NotEqual => !values_equal(actual, &resolved, ctx),
        Condition::Greater => cmp_ord(actual, &resolved) == Some(std::cmp::Ordering::Greater),
        Condition::Less => cmp_ord(actual, &resolved) == Some(std::cmp::Ordering::Less),
        Condition::GreaterOrEqual => matches!(
            cmp_ord(actual, &resolved),
            Some(std::cmp::Ordering::Greater | std::cmp::Ordering::Equal)
        ),
        Condition::LessOrEqual => matches!(
            cmp_ord(actual, &resolved),
            Some(std::cmp::Ordering::Less | std::cmp::Ordering::Equal)
        ),
        Condition::Contains => text_contains(actual, &resolved),
        Condition::NotContains => !text_contains(actual, &resolved),
        Condition::In => value_in(actual, &resolved),
        Condition::NotIn => !value_in(actual, &resolved),
        Condition::AllIn => all_in(actual, &resolved),
    }
}

fn resolve_dynamic(value: &FilterValue, ctx: &ViewContext) -> FilterValue {
    match value {
        FilterValue::CurrentUser => FilterValue::Text(
            ctx.current_member_id
                .clone()
                .unwrap_or_else(|| "__no_user__".into()),
        ),
        FilterValue::ThisObject => FilterValue::Text(
            ctx.this_object_id
                .clone()
                .unwrap_or_else(|| "__no_object__".into()),
        ),
        other => other.clone(),
    }
}

fn prop<'a>(doc: &'a ObjectDoc, key: &str) -> Option<&'a PropertyValue> {
    match key {
        "due" | "due_at" | "due_date" => crate::doc_property(doc, crate::DUE_DATE_KEY)
            .or_else(|| crate::doc_property(doc, crate::DUE_DATE_LEGACY_KEY)),
        "title" | "name" => {
            crate::doc_property(doc, "title").or_else(|| crate::doc_property(doc, "name"))
        }
        other => crate::doc_property(doc, other),
    }
}

fn is_empty(value: Option<&PropertyValue>) -> bool {
    match value {
        None => true,
        Some(
            PropertyValue::Text(t)
            | PropertyValue::Select(t)
            | PropertyValue::Object(t)
            | PropertyValue::Url(t)
            | PropertyValue::Email(t)
            | PropertyValue::Phone(t),
        ) => t.trim().is_empty(),
        Some(
            PropertyValue::MultiSelect(v) | PropertyValue::Objects(v) | PropertyValue::Files(v),
        ) => v.is_empty(),
        Some(PropertyValue::CidAttachment(h)) => h.as_str().is_empty(),
        Some(PropertyValue::MultiValueConflict(v)) => v.is_empty(),
        Some(PropertyValue::Number(_) | PropertyValue::Boolean(_) | PropertyValue::DateTime(_)) => {
            false
        }
    }
}

fn values_equal(actual: Option<&PropertyValue>, expected: &FilterValue, ctx: &ViewContext) -> bool {
    if let FilterValue::RelativeDate(rel) = expected {
        return relative_date_matches(actual, rel, ctx.now_ms);
    }
    match (actual, expected) {
        (Some(PropertyValue::Number(n)), FilterValue::Number(e)) => (n - e).abs() < f64::EPSILON,
        (Some(PropertyValue::Boolean(b)), FilterValue::Bool(e)) => b == e,
        (Some(PropertyValue::DateTime(ts)), FilterValue::Date(e)) => ts == e,
        (Some(PropertyValue::MultiSelect(ids)), FilterValue::Ids(e)) => ids == e,
        (Some(PropertyValue::Select(s)), FilterValue::Select(e)) => s == e,
        (
            Some(actual),
            FilterValue::Text(e) | FilterValue::TextEquals(e) | FilterValue::Select(e),
        ) => {
            actual.as_text() == Some(e.as_str())
                || match actual {
                    PropertyValue::Object(id) => id == e,
                    PropertyValue::Select(s) => s == e,
                    PropertyValue::MultiSelect(ids)
                    | PropertyValue::Objects(ids)
                    | PropertyValue::Files(ids) => ids.iter().any(|id| id == e),
                    _ => false,
                }
        }
        (None, FilterValue::None) => true,
        (None, FilterValue::Bool(false)) => true,
        _ => false,
    }
}

fn cmp_ord(actual: Option<&PropertyValue>, expected: &FilterValue) -> Option<std::cmp::Ordering> {
    match (actual, expected) {
        (Some(PropertyValue::Number(n)), FilterValue::Number(e)) => n.partial_cmp(e),
        (Some(PropertyValue::DateTime(ts)), FilterValue::Date(e)) => Some(ts.cmp(e)),
        (Some(PropertyValue::DateTime(ts)), FilterValue::Number(e)) => Some(ts.cmp(&(*e as i64))),
        (Some(a), FilterValue::Text(e)) => a.as_text().map(|t| t.cmp(e.as_str())),
        _ => None,
    }
}

fn text_contains(actual: Option<&PropertyValue>, expected: &FilterValue) -> bool {
    let needle = match expected {
        FilterValue::Text(s)
        | FilterValue::Select(s)
        | FilterValue::TextEquals(s)
        | FilterValue::TextStartsWith(s) => s.as_str(),
        _ => return false,
    };
    if matches!(expected, FilterValue::TextStartsWith(_)) {
        return match actual {
            Some(PropertyValue::Text(t) | PropertyValue::Select(t)) => t.starts_with(needle),
            Some(PropertyValue::MultiSelect(items)) => items.iter().any(|i| i.starts_with(needle)),
            _ => false,
        };
    }
    match actual {
        Some(PropertyValue::Text(t) | PropertyValue::Select(t) | PropertyValue::Object(t)) => {
            t.contains(needle)
        }
        Some(
            PropertyValue::MultiSelect(items)
            | PropertyValue::Objects(items)
            | PropertyValue::Files(items),
        ) => items.iter().any(|i| i == needle || i.contains(needle)),
        _ => false,
    }
}

fn value_in(actual: Option<&PropertyValue>, expected: &FilterValue) -> bool {
    let ids = match expected {
        FilterValue::Ids(ids) => ids,
        FilterValue::Text(s) => {
            return actual.and_then(PropertyValue::as_text) == Some(s.as_str());
        }
        _ => return false,
    };
    match actual {
        Some(PropertyValue::Text(t) | PropertyValue::Select(t) | PropertyValue::Object(t)) => {
            ids.iter().any(|id| id == t)
        }
        Some(
            PropertyValue::MultiSelect(items)
            | PropertyValue::Objects(items)
            | PropertyValue::Files(items),
        ) => items.iter().any(|i| ids.contains(i)),
        _ => false,
    }
}

fn all_in(actual: Option<&PropertyValue>, expected: &FilterValue) -> bool {
    let ids = match expected {
        FilterValue::Ids(ids) => ids,
        _ => return false,
    };
    match actual {
        Some(
            PropertyValue::MultiSelect(items)
            | PropertyValue::Objects(items)
            | PropertyValue::Files(items),
        ) => ids.iter().all(|id| items.contains(id)),
        _ => false,
    }
}

fn relative_date_matches(
    actual: Option<&PropertyValue>,
    relative: &RelativeDate,
    now_ms: i64,
) -> bool {
    let Some(date) = actual.and_then(property_date) else {
        return false;
    };
    let Some(today) = chrono::DateTime::from_timestamp_millis(now_ms).map(|t| t.date_naive())
    else {
        return false;
    };
    match relative {
        RelativeDate::Today => date == today,
        RelativeDate::Yesterday => date == shift_days(today, -1),
        RelativeDate::Tomorrow => date == shift_days(today, 1),
        RelativeDate::ThisWeek => {
            let a = date.iso_week();
            let b = today.iso_week();
            a.year() == b.year() && a.week() == b.week()
        }
        RelativeDate::DaysAgo { days } => date == shift_days(today, -i64::from(*days)),
        RelativeDate::DaysFromNow { days } => date == shift_days(today, i64::from(*days)),
        RelativeDate::Exact { day } => chrono::NaiveDate::parse_from_str(day, "%Y-%m-%d")
            .map(|d| d == date)
            .unwrap_or(false),
    }
}

fn property_date(value: &PropertyValue) -> Option<chrono::NaiveDate> {
    match value {
        PropertyValue::DateTime(ms) => {
            chrono::DateTime::from_timestamp_millis(*ms).map(|t| t.date_naive())
        }
        PropertyValue::Number(n) => {
            chrono::DateTime::from_timestamp_millis(*n as i64).map(|t| t.date_naive())
        }
        PropertyValue::Text(text) | PropertyValue::Select(text) => {
            let text = text.trim();
            if text.len() >= 10 {
                chrono::NaiveDate::parse_from_str(&text[..10], "%Y-%m-%d").ok()
            } else {
                None
            }
        }
        _ => None,
    }
}

fn shift_days(date: chrono::NaiveDate, days: i64) -> chrono::NaiveDate {
    if days >= 0 {
        date.checked_add_days(chrono::Days::new(days as u64))
            .unwrap_or(date)
    } else {
        date.checked_sub_days(chrono::Days::new((-days) as u64))
            .unwrap_or(date)
    }
}

fn sort_docs(docs: &mut [ObjectDoc], sorts: &[SortRule]) {
    if sorts.is_empty() {
        docs.sort_by(|a, b| a.title().cmp(b.title()).then(a.id.cmp(&b.id)));
        return;
    }
    docs.sort_by(|a, b| {
        for rule in sorts {
            let av = prop(a, &rule.property_key);
            let bv = prop(b, &rule.property_key);
            let a_empty = is_empty(av);
            let b_empty = is_empty(bv);
            if a_empty || b_empty {
                if a_empty && b_empty {
                    continue;
                }
                if rule.empty_last {
                    return if a_empty {
                        std::cmp::Ordering::Greater
                    } else {
                        std::cmp::Ordering::Less
                    };
                }
                return if a_empty {
                    std::cmp::Ordering::Less
                } else {
                    std::cmp::Ordering::Greater
                };
            }
            let ord = cmp_props(av, bv).unwrap_or(std::cmp::Ordering::Equal);
            let ord = if rule.descending { ord.reverse() } else { ord };
            if ord != std::cmp::Ordering::Equal {
                return ord;
            }
        }
        a.id.cmp(&b.id)
    });
}

fn cmp_props(
    left: Option<&PropertyValue>,
    right: Option<&PropertyValue>,
) -> Option<std::cmp::Ordering> {
    match (left, right) {
        (Some(PropertyValue::Number(a)), Some(PropertyValue::Number(b))) => a.partial_cmp(b),
        (Some(PropertyValue::DateTime(a)), Some(PropertyValue::DateTime(b))) => Some(a.cmp(b)),
        (Some(PropertyValue::Boolean(a)), Some(PropertyValue::Boolean(b))) => Some(a.cmp(b)),
        (Some(a), Some(b)) => match (a.as_text(), b.as_text()) {
            (Some(a), Some(b)) => Some(a.cmp(b)),
            _ => None,
        },
        _ => None,
    }
}

fn apply_manual_order(docs: &mut Vec<ObjectDoc>, manual_order: &[String]) {
    if manual_order.is_empty() {
        return;
    }
    let mut by_id: BTreeMap<String, ObjectDoc> =
        docs.drain(..).map(|d| (d.id.clone(), d)).collect();
    let mut ordered = Vec::new();
    for id in manual_order {
        if let Some(doc) = by_id.remove(id) {
            ordered.push(doc);
        }
    }
    let mut rest: Vec<_> = by_id.into_values().collect();
    rest.sort_by(|a, b| a.title().cmp(b.title()).then(a.id.cmp(&b.id)));
    ordered.append(&mut rest);
    *docs = ordered;
}

struct DateBinding {
    key: String,
    /// `None` when the library has no such property.
    includes_time: Option<bool>,
}

struct ViewDates {
    layout: ViewLayout,
    start: DateBinding,
    end: Option<DateBinding>,
}

impl ViewDates {
    fn span_of<Tz: TimeZone>(&self, doc: &ObjectDoc, tz: &Tz) -> Option<DateSpan> {
        let read = |binding: &DateBinding| {
            prop(doc, &binding.key)
                .and_then(|value| date_span::date_mark(value, binding.includes_time))
        };
        let start = read(&self.start)?;
        let end = self.end.as_ref().and_then(read);
        date_span::date_span(start, end, self.layout, tz)
    }
}

/// One group per local day. A row with an End is in the group of every day it covers.
fn build_calendar_groups<Tz: TimeZone>(
    docs: &[ObjectDoc],
    dates: &ViewDates,
    tz: &Tz,
) -> Vec<ViewGroup> {
    let mut map: BTreeMap<String, Vec<ObjectDoc>> = BTreeMap::new();
    for doc in docs {
        let Some(span) = dates.span_of(doc, tz) else {
            continue;
        };
        for day in span.days(tz) {
            map.entry(day.format("%Y-%m-%d").to_string())
                .or_default()
                .push(doc.clone());
        }
    }
    map.into_iter()
        .map(|(key, rows)| ViewGroup { key, rows })
        .collect()
}

fn build_groups(docs: &[ObjectDoc], view: &ViewDef) -> Vec<ViewGroup> {
    match view.layout {
        ViewLayout::Kanban => {
            let Some(group_by) = view.group_by.as_deref() else {
                return Vec::new();
            };
            let mut map: BTreeMap<String, Vec<ObjectDoc>> = BTreeMap::new();
            for doc in docs {
                let key = prop(doc, group_by)
                    .and_then(|v| match v {
                        PropertyValue::Text(s) | PropertyValue::Select(s) => Some(s.clone()),
                        PropertyValue::Boolean(b) => Some(b.to_string()),
                        PropertyValue::Number(n) => Some(n.to_string()),
                        _ => v.as_text().map(str::to_string),
                    })
                    .unwrap_or_else(|| "(empty)".into());
                let key = if group_by == "status" {
                    crate::canonical_task_status_owned(&key)
                } else {
                    key
                };
                if view.hidden_groups.iter().any(|g| g == &key) {
                    continue;
                }
                map.entry(key).or_default().push(doc.clone());
            }
            map.into_iter()
                .map(|(key, rows)| ViewGroup { key, rows })
                .collect()
        }
        _ => Vec::new(),
    }
}

fn compute_summaries(docs: &[ObjectDoc], columns: &[ViewColumn]) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for col in columns {
        if matches!(col.summary, Summary::None) {
            continue;
        }
        let values: Vec<Option<&PropertyValue>> =
            docs.iter().map(|d| prop(d, &col.property_key)).collect();
        let label = summary_label(col.summary, &values);
        out.push((col.property_key.clone(), label));
    }
    out
}

fn summary_label(kind: Summary, values: &[Option<&PropertyValue>]) -> String {
    let total = values.len();
    let empty = values.iter().filter(|v| is_empty(**v)).count();
    let filled = total.saturating_sub(empty);
    let mut numbers: Vec<f64> = values
        .iter()
        .filter_map(|v| v.and_then(PropertyValue::as_number))
        .collect();
    numbers.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    match kind {
        Summary::None => String::new(),
        Summary::Count => total.to_string(),
        Summary::CountUnique => {
            let mut set = BTreeSet::new();
            for v in values.iter().flatten() {
                set.insert(format!("{v:?}"));
            }
            set.len().to_string()
        }
        Summary::CountEmpty => empty.to_string(),
        Summary::CountNotEmpty => filled.to_string(),
        Summary::PercentEmpty => {
            if total == 0 {
                "0".into()
            } else {
                format!("{}", (empty as f64 * 100.0 / total as f64).round() as i64)
            }
        }
        Summary::PercentNotEmpty => {
            if total == 0 {
                "0".into()
            } else {
                format!("{}", (filled as f64 * 100.0 / total as f64).round() as i64)
            }
        }
        Summary::Sum => format_num(numbers.iter().sum()),
        Summary::Average => {
            if numbers.is_empty() {
                "0".into()
            } else {
                format_num(numbers.iter().sum::<f64>() / numbers.len() as f64)
            }
        }
        Summary::Median => {
            if numbers.is_empty() {
                "0".into()
            } else {
                let mid = numbers.len() / 2;
                if numbers.len() % 2 == 0 {
                    format_num((numbers[mid - 1] + numbers[mid]) / 2.0)
                } else {
                    format_num(numbers[mid])
                }
            }
        }
        Summary::Min => numbers
            .first()
            .map(|n| format_num(*n))
            .unwrap_or_else(|| "0".into()),
        Summary::Max => numbers
            .last()
            .map(|n| format_num(*n))
            .unwrap_or_else(|| "0".into()),
        Summary::Range => {
            if numbers.is_empty() {
                "0".into()
            } else {
                format_num(numbers[numbers.len() - 1] - numbers[0])
            }
        }
    }
}

fn format_num(n: f64) -> String {
    if !n.is_finite() {
        return "0".into();
    }
    if (n - n.round()).abs() < 1e-9 {
        format!("{}", n.round() as i64)
    } else {
        let text = format!("{n:.4}");
        text.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

/// Helpers used when re-backing legacy APIs onto object-stored views.
pub fn view_props_to_def(view: &ViewProperties) -> ViewDef {
    let layout = ViewLayout::from_legacy_slug(view.layout_mode.as_slug());
    let mut def = ViewDef::new(view.view_id.clone(), view.name.clone(), layout);
    def.filter = predicates_to_tree(&view.filters);
    def.sorts = view
        .sorts
        .iter()
        .map(|s| SortRule {
            property_key: s.property_key.clone(),
            descending: matches!(s.order, crate::types::SortOrder::Desc),
            empty_last: true,
        })
        .collect();
    def.group_by = view.group_by.clone();
    def.default_type_id = view
        .target_type
        .as_ref()
        .map(|t| t.canonical_name().to_string());
    def
}

pub fn save_filter_group_as_tree(
    vault: &VaultManager,
    owner_id: &str,
    view_id: &str,
    filter: &FilterGroup,
) -> Result<(), VaultError> {
    let mut views = vault.views_of(owner_id)?;
    if let Some(existing) = views.iter_mut().find(|v| v.id == view_id) {
        existing.filter = filter_group_to_tree(filter);
        vault.save_view(owner_id, existing)?;
    } else {
        let mut def = ViewDef::new(view_id, view_id, ViewLayout::Grid);
        def.filter = filter_group_to_tree(filter);
        vault.save_view(owner_id, &def)?;
    }
    Ok(())
}

pub fn load_filter_group_from_tree(
    vault: &VaultManager,
    owner_id: &str,
    view_id: &str,
) -> Result<FilterGroup, VaultError> {
    let views = vault.views_of(owner_id)?;
    let view = views
        .into_iter()
        .find(|v| v.id == view_id)
        .ok_or_else(|| VaultError::ObjectNotFound(view_id.to_string()))?;
    Ok(filter_tree_to_group(&view.filter))
}

pub fn legacy_predicates_from_view(view: &ViewDef) -> Vec<FilterPredicate> {
    tree_to_predicates(&view.filter)
}
