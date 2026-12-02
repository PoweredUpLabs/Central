//! Sprint 54 — persistent FTS search.
//! Dewey: `ENG.VLT.370.*.COR`

use automerge::transaction::Transactable;
use automerge::{AutoCommit, ObjType, ReadDoc};
use db_core::{
    ObjectType, PropertyValue, QueryCapability, SearchOpts, VaultManager, ACCOUNT_SPACE_ID,
};
use tempfile::tempdir;

fn space() -> &'static str {
    "space-personal-vault"
}

fn owner() -> QueryCapability {
    QueryCapability::owner()
}

#[test]
fn eng_vlt_370_201_index_updates_on_write() {
    let dir = tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let created = vault
        .create_object(space(), ObjectType::Note, "Aurora vault notes", None)
        .unwrap();
    let hits = vault
        .search(
            "Aurora",
            SearchOpts {
                space_id: Some(space().into()),
                ..SearchOpts::default()
            },
            Some(&owner()),
        )
        .unwrap();
    assert!(
        hits.iter().any(|h| h.object_id == created.id),
        "create should index title immediately: {hits:?}"
    );

    vault
        .set_typed_property(
            &created.id,
            "body",
            PropertyValue::Text("nebula ridge path".into()),
            true,
        )
        .unwrap();
    let body_hits = vault
        .search(
            "nebula",
            SearchOpts {
                space_id: Some(space().into()),
                ..SearchOpts::default()
            },
            Some(&owner()),
        )
        .unwrap();
    assert!(
        body_hits.iter().any(|h| h.object_id == created.id),
        "property write should refresh FTS: {body_hits:?}"
    );

    let rebuilt = vault.reindex_all().unwrap();
    assert!(rebuilt >= 1);
}

#[test]
fn eng_vlt_370_202_partial_and_non_latin() {
    let dir = tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let latin = vault
        .create_object(space(), ObjectType::Note, "Synchronisation guide", None)
        .unwrap();
    let cyrillic = vault
        .create_object(space(), ObjectType::Note, "Привет Централ", None)
        .unwrap();
    vault
        .append_body_block(&latin.id, "partial token meadowwalk")
        .unwrap();

    let partial = vault
        .search("Synchron", SearchOpts::default(), Some(&owner()))
        .unwrap();
    assert!(
        partial.iter().any(|h| h.object_id == latin.id),
        "partial title token should match: {partial:?}"
    );

    let body_partial = vault
        .search("meadow", SearchOpts::default(), Some(&owner()))
        .unwrap();
    assert!(
        body_partial.iter().any(|h| h.object_id == latin.id),
        "partial body token should match: {body_partial:?}"
    );

    let non_latin = vault
        .search("Привет", SearchOpts::default(), Some(&owner()))
        .unwrap();
    assert!(
        non_latin.iter().any(|h| h.object_id == cyrillic.id),
        "non-Latin title should match: {non_latin:?}"
    );
}

#[test]
fn eng_vlt_370_sprint_gate_search_after_remote_apply() {
    // Sprint gate: search immediately after applying a large remote batch finds a known title.
    let dir_a = tempdir().unwrap();
    let dir_b = tempdir().unwrap();
    let vault_a = VaultManager::init_or_load(dir_a.path()).unwrap();
    std::fs::create_dir_all(dir_b.path()).unwrap();
    let mut secrets_a = dir_a.path().as_os_str().to_os_string();
    secrets_a.push(".secrets");
    let mut secrets_b = dir_b.path().as_os_str().to_os_string();
    secrets_b.push(".secrets");
    std::fs::copy(secrets_a, secrets_b).unwrap();
    drop(vault_a);
    let vault_a = VaultManager::init_or_load(dir_a.path()).unwrap();
    let vault_b = VaultManager::init_or_load(dir_b.path()).unwrap();

    let mut known_id = String::new();
    let mut batch = Vec::new();
    for i in 0..1000 {
        let title = if i == 500 {
            "Known Needle Title".to_string()
        } else {
            format!("Bulk object {i:04}")
        };
        let doc = vault_a
            .create_object(space(), ObjectType::Note, &title, None)
            .unwrap();
        if i == 500 {
            known_id = doc.id.clone();
        }
        batch.extend(vault_a.changes_missing_from(&doc.id, &[]).unwrap());
        if batch.len() >= 100 || i == 999 {
            vault_b.apply_remote_changes(&batch).unwrap();
            batch.clear();
        }
    }

    let hits = vault_b
        .search(
            "Known Needle",
            SearchOpts {
                space_id: Some(space().into()),
                ..SearchOpts::default()
            },
            Some(&owner()),
        )
        .unwrap();
    assert!(
        hits.iter()
            .any(|h| h.object_id == known_id && h.title.contains("Known Needle")),
        "expected known title after syncing 1000 objects: {hits:?}"
    );
    let _ = ACCOUNT_SPACE_ID;
}

#[test]
fn eng_vlt_370_body_block_id_resolved() {
    let dir = tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let note = vault
        .create_object(space(), ObjectType::Note, "Quiet title", None)
        .unwrap();

    // Seed a BlockDoc tree body with a matching paragraph.
    let mut am =
        AutoCommit::load(&vault.get_object(&note.id).unwrap().unwrap().automerge_bytes).unwrap();
    let body = am
        .put_object(automerge::ROOT, "body", ObjType::Map)
        .unwrap();
    let blocks = am.put_object(&body, "blocks", ObjType::Map).unwrap();
    let root = am.put_object(&blocks, "root", ObjType::Map).unwrap();
    am.put(&root, "kind", "paragraph").unwrap();
    am.put_object(&root, "text", ObjType::Text).unwrap();
    am.put_object(&root, "props", ObjType::Map).unwrap();
    let root_children = am.put_object(&root, "children", ObjType::List).unwrap();
    let child_id = "blk-unique-needle";
    let child = am.put_object(&blocks, child_id, ObjType::Map).unwrap();
    am.put(&child, "kind", "paragraph").unwrap();
    let text = am.put_object(&child, "text", ObjType::Text).unwrap();
    am.splice_text(&text, 0, 0, "find the unique-needle phrase here")
        .unwrap();
    am.put_object(&child, "props", ObjType::Map).unwrap();
    am.put_object(&child, "children", ObjType::List).unwrap();
    am.insert(&root_children, 0, child_id).unwrap();
    am.commit();
    vault
        .save_object_automerge_bytes(&note.id, am.save())
        .unwrap();

    let hits = vault
        .search("unique-needle", SearchOpts::default(), Some(&owner()))
        .unwrap();
    let hit = hits
        .iter()
        .find(|h| h.object_id == note.id)
        .expect("body hit");
    assert_eq!(hit.block_id.as_deref(), Some(child_id));
    assert!(hit.snippet.to_lowercase().contains("unique-needle"));
}
