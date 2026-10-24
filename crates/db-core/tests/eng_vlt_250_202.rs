//! Dewey: `ENG.VLT.250.202.COR` — wiki tree on ordinary pages: parent, order, folder flag.

use db_core::{ObjectType, VaultManager};

#[test]
fn eng_vlt_250_202_wiki_tree_parent_order_folder() {
    let dir = tempfile::tempdir().expect("vault dir");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let space = "space-personal-vault";

    let guides = vault
        .create_object_with_id("page-guides", space, ObjectType::Page, "Guides", None)
        .expect("guides");
    let setup = vault
        .create_object_with_id("page-setup", space, ObjectType::Page, "Setup", None)
        .expect("setup");
    let later = vault
        .create_object_with_id("page-later", space, ObjectType::Page, "Later", None)
        .expect("later");
    let loose = vault
        .create_object(space, ObjectType::Note, "Loose note", None)
        .expect("note");
    let task = vault
        .create_object(space, ObjectType::Task, "Not a page", None)
        .expect("task");

    vault
        .set_wiki_placement(&guides.id, "", 0, true)
        .expect("folder");
    vault
        .set_wiki_placement(&later.id, &guides.id, 0, false)
        .expect("first child");
    vault
        .set_wiki_placement(&setup.id, &guides.id, 1, false)
        .expect("second child");
    assert!(vault.set_wiki_placement(&task.id, "", 0, false).is_err());

    let tree = vault.wiki_tree(space).expect("tree");
    assert_eq!(tree.len(), 3);
    assert!(tree.iter().all(|node| node.id != loose.id));
    assert!(tree.iter().all(|node| node.id != task.id));

    let folder = tree
        .iter()
        .find(|node| node.id == guides.id)
        .expect("guides");
    assert!(folder.is_folder);
    assert_eq!(folder.parent_id, "");
    assert_eq!(folder.order, 0);
    assert_eq!(folder.title, "Guides");

    let children = tree
        .iter()
        .filter(|node| node.parent_id == guides.id)
        .collect::<Vec<_>>();
    assert_eq!(children.len(), 2);
    assert_eq!(children[0].id, later.id);
    assert_eq!(children[0].order, 0);
    assert!(!children[0].is_folder);
    assert_eq!(children[1].id, setup.id);
    assert_eq!(children[1].order, 1);
    assert_eq!(children[1].parent_id, guides.id);
}
