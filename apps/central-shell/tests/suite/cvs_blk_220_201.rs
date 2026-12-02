//! Dewey: `CVS.BLK.220.201.DSK` — inline query or collection block inside a page.

mod common;

use std::cell::RefCell;
use std::rc::Rc;

use common::{click_label, label, show_sprint17, SPACE};
use db_core::{ObjectType, PropertyValue, QueryCapability, QuerySource, VaultManager};

/// Dewey: `CVS.BLK.220.201.DSK`
pub fn cvs_blk_220_201_inline_query_or_collection_block() {
    let dir = tempfile::tempdir().expect("vault dir");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let owner = QueryCapability::owner();
    vault
        .create_object(SPACE, ObjectType::Task, "Apple", Some("Todo"))
        .expect("apple");
    let berry = vault
        .create_object(SPACE, ObjectType::Task, "Berry", Some("Todo"))
        .expect("berry");
    let query = vault
        .create_query_object(
            SPACE,
            "Tasks",
            &QuerySource {
                types: vec![ObjectType::Task],
                properties: vec!["status".to_string()],
            },
        )
        .expect("query");
    let collection = vault
        .create_collection_object(SPACE, "Pinned", std::slice::from_ref(&berry.id))
        .expect("collection");
    // Apple is created first; pin Berry before Apple.
    let apple_id = vault
        .query_objects(SPACE, Some(&ObjectType::Task), &[], Some(&owner))
        .expect("tasks")
        .into_iter()
        .find(|doc| doc.title() == "Apple")
        .expect("apple id")
        .id;
    vault
        .set_collection_order(&collection.id, &[berry.id.clone(), apple_id])
        .expect("order");
    let page = vault
        .create_object(SPACE, ObjectType::Page, "Field notes", None)
        .expect("page");
    vault
        .set_page_inline_block(&page.id, db_core::InlineBlockKind::Query, &query.id)
        .expect("block");
    let block = vault
        .page_inline_rows(&page.id, Some(&owner))
        .expect("rows");
    assert_eq!(block.kind, db_core::InlineBlockKind::Query);

    let page_id = page.id.clone();
    let query_id = query.id.clone();
    let collection_id = collection.id.clone();
    let vault = Rc::new(RefCell::new(vault));
    let vault_ui = vault.clone();
    common::with_shell(move |window| async move {
        show_sprint17(&window);
        central_shell::publish_inline(&window, "Field notes", &block);
        central_shell::wire_inline_toggle(
            &window,
            vault_ui.clone(),
            page_id.clone(),
            query_id,
            collection_id.clone(),
        );
        let control = label(&window, "CVS.BLK.220.201.DSK");
        assert_eq!(control.len(), 1);
        assert_eq!(
            control[0].accessible_value().as_deref(),
            Some("page:Field notes|query:Apple,Berry")
        );
        assert!(control[0].size().height > 20.0);
        click_label(&window, "CVS.BLK.220.201.DSK").await;
        let control = label(&window, "CVS.BLK.220.201.DSK");
        assert_eq!(
            control[0].accessible_value().as_deref(),
            Some("page:Field notes|collection:Berry,Apple")
        );
        {
            let vault = vault_ui.borrow_mut();
            vault
                .create_object(SPACE, ObjectType::Task, "Cherry", Some("Todo"))
                .expect("cherry");
        }
        click_label(&window, "CVS.BLK.220.201.DSK").await;
        let control = label(&window, "CVS.BLK.220.201.DSK");
        assert_eq!(
            control[0].accessible_value().as_deref(),
            Some("page:Field notes|query:Apple,Berry,Cherry")
        );
        let members = vault_ui
            .borrow()
            .collection_members(&collection_id, Some(&QueryCapability::owner()))
            .expect("members");
        assert!(members.iter().all(|doc| doc.title() != "Cherry"));
        let page = vault_ui
            .borrow()
            .get_object(&page_id)
            .expect("page")
            .expect("some");
        assert!(matches!(
            page.public_properties.get("inline_block"),
            Some(PropertyValue::Text(value)) if value.starts_with("query:")
        ));
    });
}
