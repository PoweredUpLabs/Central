//! Dewey: `ENG.VLT.260.404.COR` — a private read frontier for the account.
//! The owner's own edits start read. Agent writes on the owner's behalf start unread.
//! The frontier is shared with the owner's devices and kept off other members' views.

#[path = "support/saved_key.rs"]
mod saved_key;

use db_core::{FrontierAuthor, ObjectType, QueryCapability, VaultManager};

fn member(space: &str) -> QueryCapability {
    QueryCapability::Ucan {
        allowed_space_ids: vec![space.to_string()],
        allow_private_fields: true,
        allowed_object_ids: None,
    }
}

#[test]
fn eng_vlt_260_404_private_read_frontier_stays_off_member_views() {
    let dir = tempfile::tempdir().expect("temp vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let space = "space-personal-vault";
    let owner = QueryCapability::owner();
    let note = vault
        .create_object(space, ObjectType::Note, "Daily log", None)
        .expect("note");

    let own = vault
        .record_owner_edit(&note.id, "renamed the title")
        .expect("owner edit");
    assert_eq!(own.author, FrontierAuthor::Owner);
    assert!(own.read, "the owner's own edit starts read");

    let agent = vault
        .record_agent_write_on_behalf(&note.id, "agent drafted a paragraph")
        .expect("agent write");
    assert_eq!(agent.author, FrontierAuthor::AgentOnBehalf);
    assert!(!agent.read, "agent work starts unread");

    let later = vault
        .record_owner_edit(&note.id, "fixed a typo")
        .expect("later owner edit");
    assert!(later.read);
    assert!(later.seq > agent.seq);

    let unread = vault.unread_frontier(&owner).expect("unread");
    assert_eq!(unread.len(), 1);
    assert_eq!(unread[0].seq, agent.seq);
    assert_eq!(unread[0].summary, "agent drafted a paragraph");

    let member_view = vault
        .private_read_frontier(&member(space))
        .expect("member frontier");
    assert!(!member_view.visible_to_members);
    assert!(member_view.changes.is_empty());
    assert!(member_view.account_id.is_empty());
    assert!(vault
        .unread_frontier(&member(space))
        .expect("member unread")
        .is_empty());

    let docs = vault
        .query_objects(space, None, &[], Some(&member(space)))
        .expect("member objects");
    let leaked = docs.iter().any(|doc| {
        doc.public_properties
            .values()
            .chain(doc.private_properties.values())
            .any(|value| {
                value
                    .as_text()
                    .is_some_and(|text| text.contains("agent drafted"))
            })
    });
    assert!(
        !leaked,
        "the frontier is not on the object members can read"
    );

    let other_dir = tempfile::tempdir().expect("other device");
    vault
        .copy_owner_device_vault(other_dir.path())
        .expect("copy");
    saved_key::share_saved_key(dir.path(), other_dir.path());
    let other = VaultManager::init_or_load(other_dir.path()).expect("other device");
    let shared = other.unread_frontier(&owner).expect("shared unread");
    assert_eq!(shared.len(), 1);
    assert_eq!(shared[0].summary, "agent drafted a paragraph");
    assert!(!shared[0].read);

    let other_member = other
        .private_read_frontier(&member(space))
        .expect("other member");
    assert!(other_member.changes.is_empty());
}
