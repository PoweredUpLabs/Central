//! Portable JSON bundle: directory (or zip layout) with manifest, objects, files.

use crate::io::{ExportScope, ImportOpts};
use crate::model::file_object::{
    get_cas_bytes_open, put_cas_bytes_sealed, FileObjectMeta, FILE_CID_KEY,
};
use crate::model::view::{ViewContext, ViewDef};
use crate::sprint24::{ImportFailure, ImportReport};
use crate::store::projection::ObjectQuery;
use crate::types::{
    Blake3Hash, FilterPredicate, ObjectDoc, ObjectType, ObjectTypeLayoutConfig, PropertyValue,
    QueryCapability, RegisteredProperty, SpaceConfig, SpaceMember,
};
use crate::vault::{VaultError, VaultManager};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

pub const BUNDLE_FORMAT: &str = "central-portable-bundle";
pub const BUNDLE_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct BundleManifest {
    format: String,
    version: u32,
    space_id: String,
    object_ids: Vec<String>,
    scope: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct BundleViewEntry {
    owner_id: String,
    view: ViewDef,
}

pub fn export_bundle(
    vault: &VaultManager,
    scope: ExportScope,
    dest: &Path,
) -> Result<(), VaultError> {
    fs::create_dir_all(dest)?;
    fs::create_dir_all(dest.join("objects"))?;
    fs::create_dir_all(dest.join("files"))?;

    let (space_id, docs, scope_label) = match &scope {
        ExportScope::Object { ids } => {
            let mut docs = Vec::new();
            let mut space = String::new();
            for id in ids {
                let doc = vault
                    .get_object(id)?
                    .ok_or_else(|| VaultError::ObjectNotFound(id.clone()))?;
                if space.is_empty() {
                    space = doc.space_id.clone();
                }
                docs.push(doc);
            }
            (space, docs, "object".to_string())
        }
        ExportScope::View { owner_id, view_id } => {
            let ctx = ViewContext {
                current_member_id: None,
                this_object_id: None,
                now_ms: chrono::Utc::now().timestamp_millis(),
            };
            let result = vault.query_view(
                owner_id,
                view_id,
                &ctx,
                0,
                usize::MAX,
                Some(&QueryCapability::owner()),
            )?;
            let space = result
                .rows
                .first()
                .map(|d| d.space_id.clone())
                .or_else(|| {
                    vault
                        .get_object(owner_id)
                        .ok()
                        .flatten()
                        .map(|d| d.space_id)
                })
                .unwrap_or_default();
            (space, result.rows, "view".to_string())
        }
        ExportScope::Space { space_id } => {
            let page = vault.query_page(
                &ObjectQuery {
                    space_id: space_id.clone(),
                    object_types: vec![],
                    filters: Vec::<FilterPredicate>::new(),
                    sort: Vec::new(),
                    offset: 0,
                    limit: usize::MAX,
                },
                Some(&QueryCapability::owner()),
            )?;
            // Also pull schema objects that query_page hides.
            let mut docs = page.rows;
            for kind in [
                ObjectType::TypeObject,
                ObjectType::PropertyObject,
                ObjectType::OptionObject,
                ObjectType::MemberObject,
                ObjectType::View,
            ] {
                let extra = vault.query_objects(
                    space_id,
                    Some(&kind),
                    &[],
                    Some(&QueryCapability::owner()),
                )?;
                for doc in extra {
                    if !docs.iter().any(|d| d.id == doc.id) {
                        docs.push(doc);
                    }
                }
            }
            (space_id.clone(), docs, "space".to_string())
        }
    };

    if space_id.is_empty() {
        return Err(VaultError::InvalidInput("bundle scope has no space".into()));
    }

    let space = vault
        .list_spaces()?
        .into_iter()
        .find(|s| s.space_id == space_id)
        .ok_or_else(|| VaultError::SpaceNotFound(space_id.clone()))?;

    let object_ids: Vec<String> = docs.iter().map(|d| d.id.clone()).collect();
    let manifest = BundleManifest {
        format: BUNDLE_FORMAT.to_string(),
        version: BUNDLE_VERSION,
        space_id: space_id.clone(),
        object_ids: object_ids.clone(),
        scope: scope_label,
    };
    write_json(dest.join("manifest.json"), &manifest)?;
    write_json(dest.join("space.json"), &space)?;

    // Types / properties / options / views / members for the space.
    let types = vault.list_types_with_counts(&space_id)?;
    let layouts: Vec<_> = types.into_iter().map(|(layout, _)| layout).collect();
    write_json(dest.join("types.json"), &layouts)?;

    let properties = vault.list_registered_properties(&space_id)?;
    write_json(dest.join("properties.json"), &properties)?;

    let mut options: Vec<ObjectDoc> = Vec::new();
    for prop in &properties {
        if let Ok(Some(prop_doc)) = vault.property_object_by_key(&space_id, &prop.key) {
            if let Ok(opts) = vault.option_objects(&prop_doc.id) {
                options.extend(opts);
            }
        }
    }
    write_json(dest.join("options.json"), &options)?;

    let mut views: Vec<BundleViewEntry> = Vec::new();
    // Views stored on type / collection / query owners in this space.
    for owner in vault.query_objects(&space_id, None, &[], Some(&QueryCapability::owner()))? {
        if let Ok(owner_views) = vault.views_of(&owner.id) {
            for view in owner_views {
                views.push(BundleViewEntry {
                    owner_id: owner.id.clone(),
                    view,
                });
            }
        }
    }
    write_json(dest.join("views.json"), &views)?;

    let members = vault.list_space_members(&space_id).unwrap_or_default();
    write_json(dest.join("members.json"), &members)?;

    let keys = vault.space_keys_for(&space_id);
    let mut exported_cids: BTreeSet<String> = BTreeSet::new();

    for doc in &docs {
        let safe_id = doc.id.replace(['/', '\\'], "_");
        write_json(dest.join("objects").join(format!("{safe_id}.json")), doc)?;
        collect_and_export_files(vault, dest, doc, keys.as_ref(), &mut exported_cids)?;
    }

    // For space scope, also export file objects that may have been filtered.
    if matches!(scope, ExportScope::Space { .. }) {
        for kind in [
            ObjectType::File,
            ObjectType::Image,
            ObjectType::Audio,
            ObjectType::Video,
        ] {
            let files = vault.query_objects(
                &space_id,
                Some(&kind),
                &[],
                Some(&QueryCapability::owner()),
            )?;
            for doc in files {
                let safe_id = doc.id.replace(['/', '\\'], "_");
                let path = dest.join("objects").join(format!("{safe_id}.json"));
                if !path.exists() {
                    write_json(path, &doc)?;
                }
                collect_and_export_files(vault, dest, &doc, keys.as_ref(), &mut exported_cids)?;
            }
        }
    }

    Ok(())
}

fn collect_and_export_files(
    vault: &VaultManager,
    dest: &Path,
    doc: &ObjectDoc,
    keys: Option<&vault_keys::SpaceKeys>,
    exported: &mut BTreeSet<String>,
) -> Result<(), VaultError> {
    let mut cids = Vec::new();
    if let Some(meta) = FileObjectMeta::from_doc(doc) {
        cids.push(meta.cid);
    }
    for value in doc
        .public_properties
        .values()
        .chain(doc.private_properties.values())
    {
        if let PropertyValue::CidAttachment(cid) = value {
            cids.push(cid.as_str().to_string());
        }
    }
    for cid_str in cids {
        if !exported.insert(cid_str.clone()) {
            continue;
        }
        let cid = Blake3Hash::from_hex(&cid_str);
        let bytes = if let Some(keys) = keys {
            get_cas_bytes_open(vault.data_dir(), &doc.space_id, keys, &cid)?
        } else {
            crate::model::file_object::get_cas_bytes(vault.data_dir(), &cid)?
        };
        if let Some(bytes) = bytes {
            fs::write(dest.join("files").join(&cid_str), bytes)?;
        }
    }
    Ok(())
}

pub fn import_bundle(vault: &VaultManager, path: &Path) -> Result<ImportReport, VaultError> {
    let root = resolve_bundle_root(path)?;
    let manifest_bytes = fs::read(root.join("manifest.json"))?;
    let manifest: BundleManifest = serde_json::from_slice(&manifest_bytes)
        .map_err(|err| VaultError::PortableFolder(format!("invalid bundle manifest: {err}")))?;

    if manifest.format != BUNDLE_FORMAT {
        return Err(VaultError::PortableFolder(format!(
            "unsupported bundle format {}",
            manifest.format
        )));
    }
    if manifest.version != BUNDLE_VERSION {
        return Err(VaultError::PortableFolder(format!(
            "unsupported manifest version {}; expected {BUNDLE_VERSION}",
            manifest.version
        )));
    }

    let space_bytes = fs::read(root.join("space.json"))?;
    let mut space: SpaceConfig = serde_json::from_slice(&space_bytes)?;
    if vault
        .list_spaces()?
        .iter()
        .any(|existing| existing.space_id == space.space_id)
    {
        space.space_id = format!("{}-imported", space.space_id);
    }
    vault.indexer.upsert_space(&space)?;
    let _ = vault.ensure_space_keys_for_all_spaces();
    let dest_space = space.space_id.clone();

    // Types
    if root.join("types.json").is_file() {
        let layouts: Vec<ObjectTypeLayoutConfig> =
            serde_json::from_slice(&fs::read(root.join("types.json"))?)?;
        for layout in layouts {
            let _ = vault.seed_type_object_for_layout(&dest_space, &layout);
            if vault.indexer.schema_table_exists("type_layouts")? {
                let _ = vault.indexer.upsert_type_layout(&dest_space, &layout);
            }
        }
    }

    // Properties
    if root.join("properties.json").is_file() {
        let mut properties: Vec<RegisteredProperty> =
            serde_json::from_slice(&fs::read(root.join("properties.json"))?)?;
        for property in &mut properties {
            property.space_id = dest_space.clone();
            if vault
                .property_object_by_key(&dest_space, &property.key)?
                .is_none()
            {
                let created = vault.create_property_object(
                    &dest_space,
                    &property.key,
                    &property.name,
                    property.format.clone(),
                )?;
                let _ = vault.apply_local(&created.id, |managed| {
                    managed.set_property(
                        false,
                        "is_system",
                        PropertyValue::Boolean(property.is_system),
                    )?;
                    Ok(())
                });
            }
            if vault.indexer.schema_table_exists("space_properties")? {
                let _ = vault.indexer.upsert_registered_property(property);
            }
        }
    }

    // Options (best-effort recreate)
    if root.join("options.json").is_file() {
        let options: Vec<ObjectDoc> =
            serde_json::from_slice(&fs::read(root.join("options.json"))?)?;
        for opt in options {
            let name = opt
                .public_properties
                .get("name")
                .or_else(|| opt.public_properties.get("title"))
                .and_then(PropertyValue::as_text)
                .unwrap_or("option")
                .to_string();
            let color = opt
                .public_properties
                .get("color")
                .and_then(PropertyValue::as_text)
                .unwrap_or("")
                .to_string();
            let prop_key = opt
                .public_properties
                .get("property_key")
                .and_then(PropertyValue::as_text)
                .map(str::to_string);
            let property_id = if let Some(key) = prop_key {
                vault
                    .property_object_by_key(&dest_space, &key)?
                    .map(|d| d.id)
            } else {
                opt.public_properties
                    .get("property_id")
                    .and_then(PropertyValue::as_text)
                    .and_then(|old| {
                        // Try to find a property whose old id suffix matches.
                        vault.property_objects(&dest_space).ok().and_then(|props| {
                            props
                                .into_iter()
                                .find(|p| p.id.ends_with(old) || p.id == old)
                                .map(|p| p.id)
                        })
                    })
            };
            if let Some(property_id) = property_id {
                let _ = vault.create_option_object(&property_id, &name, &color);
            }
        }
    }

    let keys = vault
        .space_keys_for(&dest_space)
        .ok_or_else(|| VaultError::InvalidInput(format!("no space keys for {dest_space}")))?;

    // Seal file bytes into destination space CAS.
    let files_dir = root.join("files");
    let mut cid_map: BTreeMap<String, String> = BTreeMap::new();
    if files_dir.is_dir() {
        for entry in fs::read_dir(&files_dir)? {
            let entry = entry?;
            if !entry.file_type()?.is_file() {
                continue;
            }
            let old_cid = entry.file_name().to_string_lossy().to_string();
            let bytes = fs::read(entry.path())?;
            let new_cid = put_cas_bytes_sealed(vault.data_dir(), &dest_space, &keys, &bytes)
                .map_err(|e| VaultError::Io(e))?;
            cid_map.insert(old_cid, new_cid.as_str().to_string());
        }
    }

    let mut created_ids = Vec::new();
    let failures = Vec::new();
    let skipped = Vec::new();
    let objects_dir = root.join("objects");
    if objects_dir.is_dir() {
        let automerge_dir = vault.data_dir().join("automerge");
        fs::create_dir_all(&automerge_dir)?;
        let mut entries: Vec<_> = fs::read_dir(&objects_dir)?.collect::<Result<Vec<_>, _>>()?;
        entries.sort_by_key(|e| e.file_name());
        for entry in entries {
            let path = entry.path();
            if path.extension().and_then(|ext| ext.to_str()) != Some("json") {
                continue;
            }
            let bytes = fs::read(&path)?;
            let mut doc: ObjectDoc = serde_json::from_slice(&bytes)?;
            // Skip pure schema objects that were recreated above when possible.
            if matches!(
                doc.object_type,
                ObjectType::TypeObject | ObjectType::PropertyObject | ObjectType::OptionObject
            ) {
                continue;
            }
            doc.space_id = dest_space.clone();
            remap_cids(&mut doc, &cid_map);
            if vault.get_object(&doc.id)?.is_some() {
                doc.id = format!("{}-imported", doc.id);
            }
            let safe_am_id = doc.id.replace(['/', '\\'], "_");
            let am_path = automerge_dir.join(format!("{safe_am_id}.am"));
            crate::store::side_file::write_side_file(
                vault.side_key().as_ref(),
                "automerge",
                &am_path,
                &doc.automerge_bytes,
            )?;
            vault.indexer.upsert_object(&doc)?;
            created_ids.push(doc.id);
        }
    }

    // Views
    if root.join("views.json").is_file() {
        let views: Vec<BundleViewEntry> =
            serde_json::from_slice(&fs::read(root.join("views.json"))?)?;
        for entry in views {
            let owner_id = if vault.get_object(&entry.owner_id)?.is_some() {
                entry.owner_id.clone()
            } else {
                // Prefer a type/collection owner in the destination space.
                vault
                    .query_objects(
                        &dest_space,
                        Some(&ObjectType::Collection),
                        &[],
                        Some(&QueryCapability::owner()),
                    )?
                    .into_iter()
                    .next()
                    .map(|d| d.id)
                    .unwrap_or(entry.owner_id)
            };
            if vault.get_object(&owner_id)?.is_some() {
                let _ = vault.save_view(&owner_id, &entry.view);
            }
        }
    }

    // Members (best-effort)
    if root.join("members.json").is_file() {
        let members: Vec<SpaceMember> =
            serde_json::from_slice(&fs::read(root.join("members.json"))?)?;
        for mut member in members {
            member.space_id = dest_space.clone();
            let _ = vault.indexer.upsert_space_member(&member);
        }
    }

    let _ = ImportOpts::default();
    Ok(ImportReport {
        created_ids,
        skipped,
        failures,
    })
}

fn remap_cids(doc: &mut ObjectDoc, cid_map: &BTreeMap<String, String>) {
    for value in doc
        .public_properties
        .values_mut()
        .chain(doc.private_properties.values_mut())
    {
        if let PropertyValue::CidAttachment(cid) = value {
            if let Some(new_cid) = cid_map.get(cid.as_str()) {
                *cid = Blake3Hash::from_hex(new_cid);
            }
        }
    }
    if let Some(PropertyValue::Text(name)) = doc.public_properties.get(FILE_CID_KEY).cloned() {
        let _ = name;
    }
    if let Some(PropertyValue::CidAttachment(cid)) = doc.public_properties.get_mut(FILE_CID_KEY) {
        if let Some(new_cid) = cid_map.get(cid.as_str()) {
            *cid = Blake3Hash::from_hex(new_cid);
        }
    }
}

fn resolve_bundle_root(path: &Path) -> Result<PathBuf, VaultError> {
    if path.is_dir() {
        return Ok(path.to_path_buf());
    }
    if path.is_file() && path.extension().and_then(|e| e.to_str()) == Some("json") {
        // Single manifest path is not supported; require a directory.
        return Err(VaultError::PortableFolder(
            "bundle path must be a directory (or zip) containing manifest.json".into(),
        ));
    }
    Err(VaultError::PortableFolder(format!(
        "bundle path missing: {}",
        path.display()
    )))
}

fn write_json<T: Serialize>(path: PathBuf, value: &T) -> Result<(), VaultError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, serde_json::to_vec_pretty(value)?)?;
    Ok(())
}
