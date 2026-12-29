//! Dewey: `ENG.VLT.310.109.COR` — one Profile type: old data folds into it,
//! Account marks a real signed-in user, and Contacts is a view.

use db_core::model::view::ViewContext;
use db_core::model::{type_key_of, type_name};
use db_core::profile::{profile_account, SpaceStanding, PROFILE_OBJECT_ID};
use db_core::{
    ObjectLayout, ObjectType, PropertyValue, QueryCapability, UcanMemberCapability, VaultManager,
};

const PERSONAL: &str = "space-personal-vault";

fn profiles(vault: &VaultManager, space: &str) -> Vec<String> {
    let mut titles: Vec<String> = vault
        .query_objects(
            space,
            Some(&ObjectType::Profile),
            &[],
            Some(&QueryCapability::owner()),
        )
        .unwrap()
        .into_iter()
        .map(|doc| doc.title().to_string())
        .collect();
    titles.sort();
    titles
}

fn add(vault: &VaultManager, space: &str, name: &str) -> String {
    vault
        .create_object(space, ObjectType::Profile, name, None)
        .unwrap()
        .id
}

#[test]
fn stored_person_human_and_contact_objects_become_profiles() {
    let dir = tempfile::tempdir().unwrap();
    let ids = {
        let vault = VaultManager::init_or_load(dir.path()).unwrap();
        vault
            .create_type_object(
                PERSONAL,
                "person",
                "Person / Contact",
                "People",
                ObjectLayout::Profile,
            )
            .unwrap();
        vault.set_owner_display_name("Me").unwrap();
        [
            add(&vault, PERSONAL, "Ada"),
            add(&vault, PERSONAL, "Ben"),
            add(&vault, PERSONAL, "Cat"),
        ]
    };
    let conn = db_core::store::at_rest::open_database(dir.path()).unwrap();
    let old = [r#""person""#, r#""human""#, r#"{"custom":"contact"}"#];
    for (id, stored) in ids.iter().zip(old) {
        conn.execute(
            "UPDATE objects SET object_type = ?1 WHERE id = ?2",
            [stored, id.as_str()],
        )
        .unwrap();
    }
    conn.execute(
        "DELETE FROM sprint39_data_flags WHERE flag = 'data_profile_type'",
        [],
    )
    .unwrap();
    conn.execute(
        r#"INSERT INTO access_grants (grant_id, grantee_key, kind, label, scope_kind, scope_id,
               space_id, access, source, created_at, created_by)
           VALUES ('g1', 'key:x', 'ai', 'x', 'type', '"person"', '', 'read', 'test', 1, 'owner')"#,
        [],
    )
    .unwrap();
    drop(conn);

    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    assert_eq!(profiles(&vault, PERSONAL), ["Ada", "Ben", "Cat", "Me"]);
    let kept = vault
        .type_object_by_key(PERSONAL, "person")
        .unwrap()
        .expect("the old type object is kept");
    assert_eq!(type_key_of(&kept).as_deref(), Some("profile"));
    assert_eq!(type_name(&kept), "Profile");
    drop(vault);

    let conn = db_core::store::at_rest::open_database(dir.path()).unwrap();
    let scope: String = conn
        .query_row(
            "SELECT scope_id FROM access_grants WHERE grant_id = 'g1'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(scope, r#""profile""#);
    let excluded: String = conn
        .query_row(
            "SELECT object_id FROM access_exclusions WHERE grant_id = 'g1'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(excluded, PROFILE_OBJECT_ID);
}

#[test]
fn old_type_names_and_json_read_as_profile() {
    for key in ["person", "human", "contact", "profile"] {
        assert_eq!(
            ObjectType::from_canonical_name(key),
            Some(ObjectType::Profile)
        );
        assert_eq!(ObjectType::Custom(key.into()).folded(), ObjectType::Profile);
    }
    for json in [r#""person""#, r#""human""#, r#""profile""#] {
        assert_eq!(
            serde_json::from_str::<ObjectType>(json).unwrap(),
            ObjectType::Profile
        );
    }
}

#[test]
fn account_marks_members_and_cannot_be_edited() {
    let dir = tempfile::tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let space = vault.create_space("Field", true).unwrap().space_id;
    let plain = add(&vault, &space, "Ada");
    let member = vault
        .invite_space_member(&space, "Ben", "ben-key", UcanMemberCapability::Write)
        .unwrap();
    let ben = format!("{space}-profile-ben-key");
    let doc = vault.get_object(&ben).unwrap().unwrap();
    assert_eq!(profile_account(&doc), Some("ben-key"));
    assert_eq!(
        vault.profile_standing(&space, &ben).unwrap(),
        Some(SpaceStanding::Member)
    );
    assert_eq!(vault.profile_standing(&space, &plain).unwrap(), None);
    vault.set_owner_display_name("Me").unwrap();
    assert_eq!(
        vault.profile_standing(&space, PROFILE_OBJECT_ID).unwrap(),
        Some(SpaceStanding::Owner)
    );

    let forged = PropertyValue::Text("ben-key".into());
    assert!(vault
        .set_property_value(&plain, "account", forged, true)
        .is_err());
    assert!(vault.toggle_property_visibility(&ben, "account").is_err());

    vault.leave_space_member(&member.member_id).unwrap();
    assert_eq!(vault.profile_standing(&space, &ben).unwrap(), None);
    // Coming back reuses the same Profile.
    vault
        .invite_space_member(&space, "Ben", "ben-key", UcanMemberCapability::Read)
        .unwrap();
    assert_eq!(profiles(&vault, &space), ["Ada", "Ben"]);
}

#[test]
fn merge_keeps_the_profile_with_an_account() {
    let dir = tempfile::tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let space = vault.create_space("Field", true).unwrap().space_id;
    let plain = add(&vault, &space, "Benjamin (contact)");
    vault
        .set_property_value(
            &plain,
            "email",
            PropertyValue::Email("old@x.test".into()),
            true,
        )
        .unwrap();
    vault
        .set_property_value(&plain, "phone", PropertyValue::Phone("555".into()), false)
        .unwrap();
    let task = vault
        .create_object(&space, ObjectType::Task, "Call", None)
        .unwrap()
        .id;
    vault
        .set_property_value(
            &task,
            "assignee",
            PropertyValue::Objects(vec![plain.clone()]),
            true,
        )
        .unwrap();
    vault
        .invite_space_member(&space, "Ben", "ben-key", UcanMemberCapability::Write)
        .unwrap();
    let ben = format!("{space}-profile-ben-key");
    vault
        .set_property_value(
            &ben,
            "email",
            PropertyValue::Email("ben@x.test".into()),
            true,
        )
        .unwrap();

    let merged = vault.merge_profiles(&plain, &ben).unwrap();
    assert_eq!(merged.id, ben);
    assert_eq!(merged.title(), "Ben");
    assert_eq!(
        merged
            .public_properties
            .get("email")
            .and_then(|v| v.as_text()),
        Some("ben@x.test")
    );
    assert_eq!(
        merged
            .private_properties
            .get("phone")
            .and_then(|v| v.as_text()),
        Some("555")
    );
    assert_eq!(profiles(&vault, &space), ["Ben"]);
    let task = vault.get_object(&task).unwrap().unwrap();
    assert_eq!(
        task.public_properties.get("assignee"),
        Some(&PropertyValue::Objects(vec![ben.clone()]))
    );

    vault
        .invite_space_member(&space, "Cy", "cy-key", UcanMemberCapability::Write)
        .unwrap();
    assert!(vault
        .merge_profiles(&ben, &format!("{space}-profile-cy-key"))
        .is_err());
}

#[test]
fn contacts_view_lists_humans_with_email_or_phone() {
    let dir = tempfile::tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let mail = add(&vault, PERSONAL, "Mail");
    let call = add(&vault, PERSONAL, "Call");
    add(&vault, PERSONAL, "Neither");
    let bot = add(&vault, PERSONAL, "Robot");
    let email = PropertyValue::Email("a@x.test".into());
    vault
        .set_property_value(&mail, "email", email.clone(), true)
        .unwrap();
    vault
        .set_property_value(&call, "phone", PropertyValue::Phone("555".into()), false)
        .unwrap();
    vault
        .set_property_value(&bot, "email", email, true)
        .unwrap();
    vault
        .set_property_value(&bot, "kind", PropertyValue::Select("Bot".into()), true)
        .unwrap();

    let contacts = vault.ensure_contacts_view(PERSONAL).unwrap();
    let mut names: Vec<String> = vault
        .query_view(
            &contacts.id,
            "view-grid",
            &ViewContext::now(0),
            0,
            50,
            Some(&QueryCapability::owner()),
        )
        .unwrap()
        .rows
        .into_iter()
        .map(|doc| doc.title().to_string())
        .collect();
    names.sort();
    assert_eq!(names, ["Call", "Mail"]);
}
