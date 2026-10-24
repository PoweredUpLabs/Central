//! Dewey: `ENG.VLT.250.204.COR` — each Space has one conversation for its whole life.

use db_core::{ObjectType, QueryCapability, VaultError, VaultManager, SPACE_CONVERSATION_ROLE};

const PERSONAL: &str = "space-personal-vault";

#[test]
fn eng_vlt_250_204_space_conversation_stays_for_the_life_of_the_space() {
    let dir = tempfile::tempdir().expect("temp vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let owner = QueryCapability::owner();

    let personal = vault
        .space_conversation(PERSONAL, &owner)
        .expect("personal conversation");
    assert_eq!(
        personal.object_type,
        ObjectType::Custom("conversation".to_string())
    );
    assert_eq!(
        personal
            .public_properties
            .get(db_core::SYSTEM_ROLE_KEY)
            .and_then(db_core::PropertyValue::as_text),
        Some(SPACE_CONVERSATION_ROLE)
    );
    assert_eq!(vault.conversation_count(PERSONAL).expect("count"), 1);
    let again = vault
        .ensure_space_conversation(PERSONAL)
        .expect("second ensure");
    assert_eq!(again.id, personal.id);
    assert_eq!(vault.conversation_count(PERSONAL).expect("count"), 1);

    let field = vault.create_space("Field Lab", true).expect("field");
    let field_conversation = vault
        .space_conversation(&field.space_id, &owner)
        .expect("field conversation");
    assert_ne!(field_conversation.id, personal.id);
    assert_eq!(vault.conversation_count(&field.space_id).expect("count"), 1);

    let note = vault
        .create_object(PERSONAL, ObjectType::Note, "Scratch", None)
        .expect("note");
    let visible = vault
        .query_objects(PERSONAL, None, &[], Some(&owner))
        .expect("query");
    assert!(visible.iter().all(|doc| doc.id != personal.id));
    assert!(visible.iter().any(|doc| doc.id == note.id));
    assert!(vault
        .query_objects(PERSONAL, None, &[], None)
        .expect("no capability")
        .is_empty());

    let denied = QueryCapability::Ucan {
        allowed_space_ids: Vec::new(),
        allow_private_fields: false,
        allowed_object_ids: None,
    };
    assert!(matches!(
        vault.space_conversation(PERSONAL, &denied),
        Err(VaultError::ObjectNotFound(_))
    ));

    assert!(matches!(
        vault.move_object_to_bin(&personal.id),
        Err(VaultError::ConversationStays)
    ));
    assert!(matches!(
        vault.delete_object(&personal.id),
        Err(VaultError::ConversationStays)
    ));
    assert!(matches!(
        vault.purge_object_from_bin(&personal.id),
        Err(VaultError::ConversationStays)
    ));
    assert!(vault
        .get_object(&personal.id)
        .expect("still there")
        .is_some());
    assert!(vault.delete_object(&note.id).expect("delete note"));
    assert!(vault.get_object(&note.id).expect("note gone").is_none());

    assert!(!vault
        .try_delete_space(&field.space_id, "Nope")
        .expect("wrong name"));
    assert!(vault
        .list_spaces()
        .expect("spaces")
        .iter()
        .any(|space| space.space_id == field.space_id));

    let personal_id = personal.id.clone();
    let field_id = field_conversation.id.clone();
    drop(vault);
    let vault = VaultManager::init_or_load(dir.path()).expect("reload");
    assert_eq!(
        vault
            .space_conversation(PERSONAL, &owner)
            .expect("reloaded")
            .id,
        personal_id
    );
    assert_eq!(vault.conversation_count(PERSONAL).expect("count"), 1);

    assert!(vault
        .try_delete_space(&field.space_id, "Field Lab")
        .expect("typed name"));
    assert!(vault
        .list_spaces()
        .expect("spaces")
        .iter()
        .all(|space| space.space_id != field.space_id));
    assert!(vault
        .get_object(&field_id)
        .expect("field conversation")
        .is_none());
    assert_eq!(
        vault
            .space_conversation(PERSONAL, &owner)
            .expect("personal remains")
            .id,
        personal_id
    );
}
