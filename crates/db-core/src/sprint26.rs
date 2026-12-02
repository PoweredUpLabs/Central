//! Sprint 26 vault behavior for inline queries and template labels.
//!
//! An inline query keeps the source name and rules in sync. Its views are a
//! local copy. A template label is separate from the name new objects inherit.
//! The picker always offers a blank start that is not an editable template.
//!
//! Object lists go through [`VaultManager::query_objects`].

use crate::types::{
    FilterPredicate, ObjectDoc, ObjectType, PropertyValue, QueryCapability, SOURCE_TEMPLATE_ID_KEY,
    SOURCE_TEMPLATE_VERSION_KEY, SYSTEM_ROLE_KEY, TEMPLATE_VERSION_KEY,
};
use crate::vault::{VaultError, VaultManager};
use serde::{Deserialize, Serialize};

pub const TEMPLATE_LABEL_KEY: &str = "template_label";
pub const INHERITED_TITLE_KEY: &str = "inherited_title";
pub const QUERY_RULES_KEY: &str = "query_rules";
pub const SOURCE_VIEW_IDS_KEY: &str = "source_view_ids";
pub const INLINE_QUERY_SOURCE_KEY: &str = "inline_query_source";
pub const INLINE_QUERY_VIEWS_KEY: &str = "inline_query_views";
pub const BLANK_TEMPLATE_START: &str = "blank";

const SKIPPED_TEMPLATE_KEYS: &[&str] = &[
    "title",
    TEMPLATE_LABEL_KEY,
    INHERITED_TITLE_KEY,
    TEMPLATE_VERSION_KEY,
    SOURCE_TEMPLATE_ID_KEY,
    SOURCE_TEMPLATE_VERSION_KEY,
    SYSTEM_ROLE_KEY,
];

/// The label a template shows, and the name a new object inherits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TemplateFace {
    pub template_id: String,
    pub label: String,
    pub inherited_name: String,
}

/// One row in the template picker. Blank is always present and not editable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PickerRow {
    pub id: String,
    pub label: String,
    pub editable: bool,
    pub inherited_name: String,
}

/// A view copied onto the page. Edits here do not write the source view.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InlineQueryViewCopy {
    pub local_id: String,
    pub source_view_id: String,
    pub name: String,
    pub layout: String,
    pub columns: Vec<String>,
}

/// Live name and rules from the source, plus the page's local view copies.
#[derive(Clone, Debug, PartialEq)]
pub struct InlineQuerySnapshot {
    pub page_id: String,
    pub source_id: String,
    pub source_name: String,
    pub rules: Vec<FilterPredicate>,
    pub views: Vec<InlineQueryViewCopy>,
}

impl VaultManager {
    /// `CVS.SCM.220.205` — the label is not the name new objects inherit.
    pub fn set_template_label(
        &self,
        template_id: &str,
        label: &str,
        inherited_name: &str,
    ) -> Result<TemplateFace, VaultError> {
        if template_id == BLANK_TEMPLATE_START {
            return Err(VaultError::InvalidInput(
                "blank start is not an editable template".into(),
            ));
        }
        self.ensure_template_unlocked(template_id)?;
        let label = label.trim();
        if label.is_empty() {
            return Err(VaultError::InvalidInput("template label is empty".into()));
        }
        let _template = self.template_for_label(template_id)?;
        self.set_typed_property(
            template_id,
            TEMPLATE_LABEL_KEY,
            PropertyValue::Text(label.to_string()),
            true,
        )?;
        self.set_typed_property(
            template_id,
            INHERITED_TITLE_KEY,
            PropertyValue::Text(inherited_name.trim().to_string()),
            true,
        )?;
        Ok(TemplateFace {
            template_id: template_id.to_string(),
            label: label.to_string(),
            inherited_name: inherited_name.trim().to_string(),
        })
    }

    /// Create an object whose title is the inherited name, which may be blank.
    pub fn create_object_from_labeled_template(
        &self,
        space_id: &str,
        template_id: &str,
    ) -> Result<ObjectDoc, VaultError> {
        let template = self.template_for_label(template_id)?;
        if template.space_id != space_id {
            return Err(VaultError::ObjectNotFound(template_id.to_string()));
        }
        let inherited = text_of(&template, INHERITED_TITLE_KEY).unwrap_or_default();
        let mut created = if inherited.is_empty() {
            let created =
                self.create_object(space_id, template.object_type.clone(), "New", None)?;
            self.update_object_title(&created.id, "")?
        } else {
            self.create_object(space_id, template.object_type.clone(), &inherited, None)?
        };
        for (key, value) in &template.public_properties {
            if SKIPPED_TEMPLATE_KEYS.contains(&key.as_str()) {
                continue;
            }
            created = self.set_typed_property(&created.id, key, value.clone(), true)?;
        }
        let version = template
            .public_properties
            .get(TEMPLATE_VERSION_KEY)
            .and_then(PropertyValue::as_number)
            .unwrap_or(1.0);
        created = self.set_typed_property(
            &created.id,
            SOURCE_TEMPLATE_ID_KEY,
            PropertyValue::Text(template.id.clone()),
            true,
        )?;
        let stamped = self.set_typed_property(
            &created.id,
            SOURCE_TEMPLATE_VERSION_KEY,
            PropertyValue::Number(version),
            true,
        )?;
        self.open_template_switch(&stamped.id)
    }

    /// `CVS.SCM.400.102` — blank is always offered and is not an editable template.
    pub fn template_picker(
        &self,
        space_id: &str,
        type_key: &str,
        capability: &QueryCapability,
    ) -> Result<Vec<PickerRow>, VaultError> {
        let mut rows = vec![PickerRow {
            id: BLANK_TEMPLATE_START.to_string(),
            label: "Blank".to_string(),
            editable: false,
            inherited_name: String::new(),
        }];
        for doc in self.list_type_templates(space_id, type_key, capability)? {
            rows.push(PickerRow {
                id: doc.id.clone(),
                label: text_of(&doc, TEMPLATE_LABEL_KEY).unwrap_or_else(|| doc.title().to_string()),
                editable: true,
                inherited_name: text_of(&doc, INHERITED_TITLE_KEY).unwrap_or_default(),
            });
        }
        Ok(rows)
    }

    pub fn create_from_picker_row(
        &self,
        space_id: &str,
        type_key: &str,
        row_id: &str,
    ) -> Result<ObjectDoc, VaultError> {
        if row_id == BLANK_TEMPLATE_START {
            return self.create_blank_start(space_id, type_key);
        }
        self.create_object_from_labeled_template(space_id, row_id)
    }

    /// `CVS.BLK.220.203` — store the rules the inline query keeps in sync.
    pub fn set_query_rules(
        &self,
        query_id: &str,
        rules: &[FilterPredicate],
    ) -> Result<(), VaultError> {
        let doc = self
            .get_object(query_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(query_id.to_string()))?;
        if doc.object_type != ObjectType::Query {
            return Err(VaultError::ObjectNotFound(format!(
                "{query_id} is not a query"
            )));
        }
        self.set_typed_property(
            query_id,
            QUERY_RULES_KEY,
            PropertyValue::Text(serde_json::to_string(rules)?),
            true,
        )?;
        Ok(())
    }

    pub fn attach_query_view(&self, query_id: &str, view_id: &str) -> Result<(), VaultError> {
        let query = self
            .get_object(query_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(query_id.to_string()))?;
        if query.object_type != ObjectType::Query {
            return Err(VaultError::ObjectNotFound(format!(
                "{query_id} is not a query"
            )));
        }
        let view = self
            .get_object(view_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(view_id.to_string()))?;
        if view.object_type != ObjectType::View {
            return Err(VaultError::ObjectNotFound(format!(
                "{view_id} is not a view"
            )));
        }
        let mut ids = multi_of(&query, SOURCE_VIEW_IDS_KEY);
        if !ids.iter().any(|id| id == view_id) {
            ids.push(view_id.to_string());
        }
        self.set_typed_property(
            query_id,
            SOURCE_VIEW_IDS_KEY,
            PropertyValue::MultiSelect(ids),
            true,
        )?;
        Ok(())
    }

    /// Copy the source views locally. Name and rules are not copied.
    pub fn place_inline_query(
        &self,
        page_id: &str,
        source_id: &str,
        capability: &QueryCapability,
    ) -> Result<InlineQuerySnapshot, VaultError> {
        let page = self.page_doc(page_id)?;
        let source = self.source_query(&page.space_id, source_id, capability)?;
        let views = self.copy_source_views(&page.space_id, &source, capability)?;
        self.set_typed_property(
            page_id,
            INLINE_QUERY_SOURCE_KEY,
            PropertyValue::Text(source.id.clone()),
            true,
        )?;
        self.set_typed_property(
            page_id,
            INLINE_QUERY_VIEWS_KEY,
            PropertyValue::Text(serde_json::to_string(&views)?),
            true,
        )?;
        Ok(snapshot_from(&page.id, &source, views))
    }

    /// Name and rules are read from the source again. Views stay the local copy.
    pub fn read_inline_query(
        &self,
        page_id: &str,
        capability: &QueryCapability,
    ) -> Result<InlineQuerySnapshot, VaultError> {
        let page = self.page_doc(page_id)?;
        let source_id = text_of(&page, INLINE_QUERY_SOURCE_KEY)
            .ok_or_else(|| VaultError::ObjectNotFound(format!("{page_id} has no inline query")))?;
        let source = self.source_query(&page.space_id, &source_id, capability)?;
        let views = local_views(&page)?;
        Ok(snapshot_from(&page.id, &source, views))
    }

    /// Change the page-local view. The source view is left alone.
    pub fn update_local_inline_view(
        &self,
        page_id: &str,
        local_id: &str,
        layout: &str,
        columns: &[String],
        capability: &QueryCapability,
    ) -> Result<InlineQuerySnapshot, VaultError> {
        let page = self.page_doc(page_id)?;
        let mut views = local_views(&page)?;
        let view = views
            .iter_mut()
            .find(|view| view.local_id == local_id)
            .ok_or_else(|| VaultError::ObjectNotFound(local_id.to_string()))?;
        view.layout = layout.to_string();
        view.columns = columns.to_vec();
        self.set_typed_property(
            page_id,
            INLINE_QUERY_VIEWS_KEY,
            PropertyValue::Text(serde_json::to_string(&views)?),
            true,
        )?;
        self.read_inline_query(page_id, capability)
    }

    /// Rename and rewrite rules on the source, then read them back live.
    pub fn sync_inline_query_source(
        &self,
        page_id: &str,
        name: &str,
        rules: &[FilterPredicate],
        capability: &QueryCapability,
    ) -> Result<InlineQuerySnapshot, VaultError> {
        let page = self.page_doc(page_id)?;
        let source_id = text_of(&page, INLINE_QUERY_SOURCE_KEY)
            .ok_or_else(|| VaultError::ObjectNotFound(format!("{page_id} has no inline query")))?;
        let name = name.trim();
        if name.is_empty() {
            return Err(VaultError::InvalidInput("query name is empty".into()));
        }
        self.update_object_title(&source_id, name)?;
        self.set_query_rules(&source_id, rules)?;
        self.read_inline_query(page_id, capability)
    }

    fn create_blank_start(&self, space_id: &str, type_key: &str) -> Result<ObjectDoc, VaultError> {
        let object_type = self.resolve_type_from_key(space_id, type_key);
        let created = self.create_object(space_id, object_type, "New", None)?;
        let created = self.update_object_title(&created.id, "")?;
        if created
            .public_properties
            .contains_key(SOURCE_TEMPLATE_ID_KEY)
        {
            return Err(VaultError::InvalidInput(
                "blank start is not an editable template".into(),
            ));
        }
        Ok(created)
    }

    fn template_for_label(&self, template_id: &str) -> Result<ObjectDoc, VaultError> {
        let doc = self
            .get_object(template_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(template_id.to_string()))?;
        let collection_id = crate::library::hidden_template_collection_id(&doc.space_id);
        let filed = self
            .indexer
            .list_member_ids(&collection_id)?
            .into_iter()
            .any(|member| member == doc.id);
        if !filed {
            return Err(VaultError::ObjectNotFound(template_id.to_string()));
        }
        Ok(doc)
    }

    fn page_doc(&self, page_id: &str) -> Result<ObjectDoc, VaultError> {
        let page = self
            .get_object(page_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(page_id.to_string()))?;
        if page.object_type != ObjectType::Page {
            return Err(VaultError::ObjectNotFound(format!(
                "{page_id} is not a page"
            )));
        }
        Ok(page)
    }

    fn source_query(
        &self,
        space_id: &str,
        source_id: &str,
        capability: &QueryCapability,
    ) -> Result<ObjectDoc, VaultError> {
        let rows = self.query_objects(space_id, Some(&ObjectType::Query), &[], Some(capability))?;
        rows.into_iter()
            .find(|doc| doc.id == source_id)
            .ok_or_else(|| VaultError::ObjectNotFound(source_id.to_string()))
    }

    fn copy_source_views(
        &self,
        space_id: &str,
        source: &ObjectDoc,
        capability: &QueryCapability,
    ) -> Result<Vec<InlineQueryViewCopy>, VaultError> {
        let wanted = multi_of(source, SOURCE_VIEW_IDS_KEY);
        let views = self.query_objects(space_id, Some(&ObjectType::View), &[], Some(capability))?;
        let mut copies = Vec::new();
        for view_id in wanted {
            let view = views
                .iter()
                .find(|doc| doc.id == view_id)
                .ok_or_else(|| VaultError::ObjectNotFound(view_id.clone()))?;
            copies.push(InlineQueryViewCopy {
                local_id: format!("local:{view_id}"),
                source_view_id: view.id.clone(),
                name: view.title().to_string(),
                layout: text_of(view, "layout").unwrap_or_else(|| "table".to_string()),
                columns: multi_of(view, "columns"),
            });
        }
        Ok(copies)
    }
}

fn snapshot_from(
    page_id: &str,
    source: &ObjectDoc,
    views: Vec<InlineQueryViewCopy>,
) -> InlineQuerySnapshot {
    InlineQuerySnapshot {
        page_id: page_id.to_string(),
        source_id: source.id.clone(),
        source_name: source.title().to_string(),
        rules: rules_of(source),
        views,
    }
}

fn rules_of(doc: &ObjectDoc) -> Vec<FilterPredicate> {
    match text_of(doc, QUERY_RULES_KEY) {
        Some(raw) if !raw.is_empty() => serde_json::from_str(&raw).unwrap_or_default(),
        _ => Vec::new(),
    }
}

fn local_views(page: &ObjectDoc) -> Result<Vec<InlineQueryViewCopy>, VaultError> {
    match text_of(page, INLINE_QUERY_VIEWS_KEY) {
        Some(raw) if !raw.is_empty() => Ok(serde_json::from_str(&raw)?),
        _ => Ok(Vec::new()),
    }
}

fn text_of(doc: &ObjectDoc, key: &str) -> Option<String> {
    doc.public_properties
        .get(key)
        .and_then(PropertyValue::as_text)
        .map(str::to_string)
}

fn multi_of(doc: &ObjectDoc, key: &str) -> Vec<String> {
    match doc.public_properties.get(key) {
        Some(PropertyValue::MultiSelect(values)) => values.clone(),
        _ => Vec::new(),
    }
}
