//! CNTRL-F-272: starter templates for a new Space.

use db_core::{ObjectDoc, QueryCapability, SearchOpts, StarterTemplate, VaultManager};

const ALL: [StarterTemplate; 4] = [
    StarterTemplate::Blank,
    StarterTemplate::Projects,
    StarterTemplate::Wiki,
    StarterTemplate::Journal,
];

fn vault() -> (tempfile::TempDir, VaultManager) {
    let dir = tempfile::tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    (dir, vault)
}

fn new_space(vault: &VaultManager) -> String {
    vault.create_space("Starter", false).unwrap().space_id
}

fn objects(vault: &VaultManager, space: &str) -> Vec<ObjectDoc> {
    vault
        .query_objects(space, None, &[], Some(&QueryCapability::owner()))
        .unwrap()
}

/// Title, type and block text of every page, without the Space id.
fn content(vault: &VaultManager, space: &str, ids: &[String]) -> Vec<String> {
    ids.iter()
        .map(|id| {
            let doc = vault.get_object(id).unwrap().unwrap();
            let blocks = db_core::search::plain_blocks(&doc);
            assert!(!blocks.is_empty(), "{id} has no text");
            format!("{} {:?} {blocks:?}", doc.title(), doc.object_type).replace(space, "SPACE")
        })
        .collect()
}

#[test]
fn cntrl_f_272_blank_adds_nothing() {
    let (_dir, vault) = vault();
    let space = new_space(&vault);
    let before = objects(&vault, &space).len();
    let ids = vault
        .apply_starter_template(&space, StarterTemplate::Blank)
        .unwrap();
    assert!(ids.is_empty());
    assert_eq!(objects(&vault, &space).len(), before);
}

#[test]
fn cntrl_f_272_same_content_every_time() {
    let (_dir_a, vault_a) = vault();
    let (_dir_b, vault_b) = vault();
    let (space_a, space_b) = (new_space(&vault_a), new_space(&vault_b));
    for (template, pages) in ALL.into_iter().zip([0, 2, 3, 3]) {
        let ids_a = vault_a.apply_starter_template(&space_a, template).unwrap();
        let ids_b = vault_b.apply_starter_template(&space_b, template).unwrap();
        assert_eq!(ids_a.len(), pages, "{template:?}");
        assert_eq!(
            content(&vault_a, &space_a, &ids_a),
            content(&vault_b, &space_b, &ids_b)
        );
    }
}

#[test]
fn cntrl_f_272_applying_twice_keeps_one_copy_and_user_edits() {
    let (_dir, vault) = vault();
    let space = new_space(&vault);
    for template in ALL {
        let first = vault.apply_starter_template(&space, template).unwrap();
        if let Some(home) = first.first() {
            vault.update_object_title(home, "Renamed").unwrap();
        }
        let count = objects(&vault, &space).len();
        let text = content(&vault, &space, &first);
        let second = vault.apply_starter_template(&space, template).unwrap();
        assert_eq!(first, second);
        assert_eq!(objects(&vault, &space).len(), count);
        assert_eq!(content(&vault, &space, &second), text);
    }
}

#[test]
fn cntrl_f_272_deleted_pages_stay_deleted() {
    let (_dir, vault) = vault();
    let space = new_space(&vault);
    let apply = || {
        vault
            .apply_starter_template(&space, StarterTemplate::Wiki)
            .unwrap()
    };
    let ids = apply();
    vault.move_object_to_bin(&ids[1]).unwrap();
    vault.delete_object(&ids[2]).unwrap();
    let count = objects(&vault, &space).len();
    assert_eq!(apply(), ids[..2]);
    assert_eq!(objects(&vault, &space).len(), count);
    assert_eq!(vault.list_bin_items(&space).unwrap().len(), 1);
    assert!(vault.get_object(&ids[2]).unwrap().is_none());
}

#[test]
fn cntrl_f_272_pages_survive_restart_and_are_searchable() {
    let (dir, vault) = vault();
    let space = new_space(&vault);
    let ids = vault
        .apply_starter_template(&space, StarterTemplate::Projects)
        .unwrap();
    let before = content(&vault, &space, &ids);
    drop(vault);
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    assert_eq!(content(&vault, &space, &ids), before);
    let hits = vault
        .search(
            "decisions",
            SearchOpts::default(),
            Some(&QueryCapability::owner()),
        )
        .unwrap();
    assert!(hits.iter().any(|hit| hit.object_id == ids[1]));
}

#[test]
fn cntrl_f_272_unknown_space_is_an_error() {
    let (_dir, vault) = vault();
    assert!(vault
        .apply_starter_template("space-missing", StarterTemplate::Wiki)
        .is_err());
}
