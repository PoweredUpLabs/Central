//! Roles, team permissions, invites and community settings (CNTRL-F-276, CNTRL-F-277, CNTRL-F-278).

use db_core::{
    check_invite_emails, AccessDecision, ChannelType, CommunitySettings, CommunityType,
    JoinOutcome, ObjectType, PropertyValue, SpaceRole, TeamPermission, TeamPermissions,
    UcanMemberCapability, VaultError, VaultManager,
};
use tempfile::{tempdir, TempDir};
use vault_keys::{MemoryStore, Phrase};

const OPEN_DOOR: CommunitySettings = CommunitySettings {
    community_type: CommunityType::Public,
    invite_link: true,
    approve_new_members: false,
    members_can_invite: true,
};

struct Fixture {
    dir: TempDir,
    phrase: Phrase,
    vault: VaultManager,
    space: String,
}

impl Fixture {
    fn new(kind: ChannelType) -> Self {
        let dir = tempdir().unwrap();
        let phrase = Phrase::generate();
        let vault = open(&dir, &phrase);
        let space = vault.create_space("Crew", false).unwrap().space_id;
        vault.set_space_channel_type(&space, kind).unwrap();
        Self {
            dir,
            phrase,
            vault,
            space,
        }
    }

    fn restart(self) -> Self {
        let Self {
            dir,
            phrase,
            vault,
            space,
        } = self;
        drop(vault);
        let vault = open(&dir, &phrase);
        Self {
            dir,
            phrase,
            vault,
            space,
        }
    }

    fn owner(&self) -> String {
        self.vault.public_key_hex().to_string()
    }

    /// Adds someone whose public key is the role's name.
    fn add(&self, role: SpaceRole) -> &'static str {
        self.vault
            .invite_space_member_as(&self.owner(), &self.space, "Sam", role.as_str(), role)
            .unwrap();
        role.as_str()
    }

    fn switches(&self, invite_members: bool, create_channels: bool, share_outside: bool) {
        let permissions = TeamPermissions {
            invite_members,
            create_channels,
            share_outside,
        };
        self.vault
            .set_space_team_permissions(&self.space, permissions)
            .unwrap();
    }

    fn community(&self, settings: CommunitySettings) {
        self.vault
            .set_space_community_settings(&self.space, settings)
            .unwrap();
    }

    fn role(&self, person: &str) -> Option<SpaceRole> {
        self.vault.space_role(&self.space, person).unwrap()
    }

    fn join(&self, person: &str, code: Option<&str>) -> Result<JoinOutcome, VaultError> {
        self.vault.join_space(&self.space, "Newcomer", person, code)
    }
}

fn open(dir: &TempDir, phrase: &Phrase) -> VaultManager {
    VaultManager::init_with_phrase(dir.path(), phrase, &MemoryStore::new()).unwrap()
}

fn refused<T: std::fmt::Debug>(result: Result<T, VaultError>) {
    assert!(
        matches!(result, Err(VaultError::AccessDenied(_))),
        "{result:?}"
    );
}

fn joined(result: Result<JoinOutcome, VaultError>) {
    assert!(matches!(result, Ok(JoinOutcome::Joined(_))), "{result:?}");
}

fn waits(result: Result<JoinOutcome, VaultError>) {
    assert_eq!(result.unwrap(), JoinOutcome::WaitingForApproval);
}

#[test]
fn cntrl_f_276_each_permission_on_and_off_for_each_role() {
    let f = Fixture::new(ChannelType::Team);
    for role in SpaceRole::ALL {
        f.add(role);
    }
    let note = f
        .vault
        .create_object(&f.space, ObjectType::Note, "Plan", None)
        .unwrap();

    for on in 0..3 {
        for switch in [false, true] {
            // Only one switch differs, so a mixed-up switch shows.
            let set = |n: usize| (n == on) == switch;
            f.switches(set(0), set(1), set(2));
            for actor in [
                "admin", "editor", "member", "viewer", "guest", "stranger", "",
            ] {
                let allowed =
                    |n: usize| actor == "admin" || (set(n) && matches!(actor, "editor" | "member"));
                let person = format!("new-{on}-{switch}-{actor}");
                let results = [
                    f.vault
                        .invite_space_member_as(actor, &f.space, "New", &person, SpaceRole::Viewer)
                        .map(drop),
                    f.vault
                        .create_channel_as(actor, &f.space, "Side", true)
                        .map(drop),
                    f.vault
                        .create_share_grant_as(actor, &note.id, "space-personal-vault")
                        .map(drop),
                ];
                for (n, result) in results.into_iter().enumerate() {
                    if allowed(n) {
                        result.unwrap();
                    } else {
                        refused(result);
                    }
                }
                assert_eq!(f.role(&person).is_some(), allowed(0));
            }
        }
    }

    // The owner needs no switch, and a refusal changes nothing.
    f.switches(false, false, false);
    let spaces = f.vault.list_spaces().unwrap().len();
    let shares = f.vault.list_share_grants(&f.space).unwrap().len();
    refused(f.vault.create_channel_as("member", &f.space, "No", true));
    refused(
        f.vault
            .create_share_grant_as("member", &note.id, "space-personal-vault"),
    );
    assert_eq!(f.vault.list_spaces().unwrap().len(), spaces);
    assert_eq!(f.vault.list_share_grants(&f.space).unwrap().len(), shares);
    for permission in [
        TeamPermission::InviteMembers,
        TeamPermission::CreateChannels,
        TeamPermission::ShareOutside,
    ] {
        f.vault
            .check_team_permission(&f.space, &f.owner(), permission)
            .unwrap();
    }
}

#[test]
fn cntrl_f_276_viewer_and_guest_cannot_write_and_only_guest_comments() {
    let f = Fixture::new(ChannelType::Team);
    let note = f
        .vault
        .create_object(&f.space, ObjectType::Note, "Plan", None)
        .unwrap();
    for role in SpaceRole::ALL {
        let grantee = format!("member:{}", f.add(role));
        let check = |write| f.vault.check_access(&grantee, &note.id, write).unwrap();
        assert_ne!(check(false), AccessDecision::Deny, "{role:?} reads");
        let writes = !matches!(role, SpaceRole::Viewer | SpaceRole::Guest);
        assert_eq!(check(true) != AccessDecision::Deny, writes, "{role:?}");
        assert_eq!(role.can_comment(), role != SpaceRole::Viewer);
    }
}

#[test]
fn cntrl_f_276_roles_and_switches_survive_a_restart() {
    let mut f = Fixture::new(ChannelType::Team);
    assert_eq!(f.vault.space_default_role(&f.space).unwrap(), None);
    f.switches(true, false, true);
    for role in SpaceRole::ALL {
        f.add(role);
        f.vault.set_space_default_role(&f.space, role).unwrap();
        f = f.restart();
        assert_eq!(f.vault.space_default_role(&f.space).unwrap(), Some(role));
        assert_eq!(f.role(role.as_str()), Some(role));
        assert_eq!(SpaceRole::parse(role.as_str()), Some(role));
    }
    let saved = f.vault.space_team_permissions(&f.space).unwrap();
    assert_eq!(
        (
            saved.invite_members,
            saved.create_channels,
            saved.share_outside
        ),
        (true, false, true)
    );
}

#[test]
fn cntrl_f_276_changing_a_role_replaces_the_old_grant() {
    let f = Fixture::new(ChannelType::Team);
    let person = f.add(SpaceRole::Editor);
    let write = |f: &Fixture| {
        f.vault
            .check_space_access("member:editor", &f.space, true)
            .unwrap()
    };
    assert!(write(&f));
    f.vault
        .set_space_member_role(&f.space, person, SpaceRole::Viewer)
        .unwrap();
    assert_eq!(f.role(person), Some(SpaceRole::Viewer));
    assert!(!write(&f));
    let missing = f
        .vault
        .set_space_member_role(&f.space, "nobody", SpaceRole::Admin);
    assert!(matches!(missing, Err(VaultError::MemberNotFound(_))));
}

#[test]
fn cntrl_f_276_nobody_can_raise_a_role() {
    let f = Fixture::new(ChannelType::Team);
    f.switches(true, true, true);
    let member = f.add(SpaceRole::Member);
    let invite = |role| {
        f.vault
            .invite_space_member_as(member, &f.space, "Friend", "friend", role)
    };
    refused(invite(SpaceRole::Admin));
    refused(invite(SpaceRole::Editor));
    invite(SpaceRole::Member).unwrap();

    let record = f.vault.list_space_members(&f.space).unwrap().remove(0);
    let object = f.vault.member_objects(&f.space).unwrap().remove(0);
    for key in ["team_role", "role", "left_at", "ucan_token_json"] {
        let value = PropertyValue::Text("admin".into());
        let (vault, id) = (&f.vault, object.id.as_str());
        refused(vault.set_property_value(id, key, value.clone(), true));
        refused(vault.set_typed_property(id, key, value, true));
        refused(vault.set_object_property(id, key, "text", "admin", true));
        refused(vault.set_object_property(id, key, "objects", "admin", true));
        refused(vault.apply_object_property_edit(id, key, "admin", true));
        refused(vault.add_property_to_object(id, key, "text", "admin", true, false));
        refused(vault.toggle_property_visibility(id, key));
    }
    f.vault.leave_space_member(&record.member_id).unwrap();
    assert_eq!(f.vault.list_space_members(&f.space).unwrap().len(), 2);
}

#[test]
fn cntrl_f_276_old_members_keep_working_and_gain_nothing() {
    let f = Fixture::new(ChannelType::Team);
    for (capability, role) in [
        (UcanMemberCapability::Read, SpaceRole::Viewer),
        (UcanMemberCapability::Write, SpaceRole::Editor),
        (UcanMemberCapability::Share, SpaceRole::Editor),
        (UcanMemberCapability::Root, SpaceRole::Admin),
    ] {
        let person = capability.as_str();
        f.vault
            .invite_space_member(&f.space, "Old", person, capability)
            .unwrap();
        assert_eq!(f.role(person), Some(role));
    }
    // Never answered: every switch is off.
    for person in ["read", "write", "share"] {
        refused(
            f.vault
                .check_team_permission(&f.space, person, TeamPermission::ShareOutside),
        );
    }
    // Role names Central never defined.
    for name in ["writer", "member", "editor", "moderator"] {
        f.vault
            .create_member_object(&f.space, &format!("old-{name}"), "Old", name)
            .unwrap();
        assert_eq!(f.role(&format!("old-{name}")), Some(SpaceRole::Viewer));
    }
    // A role from a newer Central, on someone who can write.
    let newer = f
        .vault
        .invite_space_member(&f.space, "New", "newer", UcanMemberCapability::Write)
        .unwrap();
    let id = format!("{}-member-{}", f.space, newer.member_id);
    f.vault
        .apply_local(&id, |doc| {
            doc.set_property(false, "team_role", PropertyValue::Text("owner".into()))?;
            Ok(())
        })
        .unwrap();
    assert_eq!(f.role("newer"), Some(SpaceRole::Viewer));

    // Handing over the root still works on a member with a role.
    f.add(SpaceRole::Guest);
    let guest = f
        .vault
        .list_space_members(&f.space)
        .unwrap()
        .into_iter()
        .find(|m| m.audience_pubkey == "guest")
        .unwrap();
    f.vault
        .hand_space_root_to_member(&f.space, &f.owner(), &guest.member_id)
        .unwrap();
    assert_eq!(f.role("guest"), Some(SpaceRole::Admin));
}

#[test]
fn cntrl_f_276_an_invite_changes_nobody_already_known() {
    let f = Fixture::new(ChannelType::Team);
    f.switches(true, true, true);
    let editor = f.add(SpaceRole::Editor);
    let viewer = f.add(SpaceRole::Viewer);
    let invite = |actor: &str| {
        f.vault
            .invite_space_member_as(actor, &f.space, "Vee", viewer, SpaceRole::Editor)
    };
    refused(invite(editor));
    assert_eq!(f.role(viewer), Some(SpaceRole::Viewer));

    // Someone who was removed comes back only through the owner or an Admin.
    let members = f.vault.list_space_members(&f.space).unwrap();
    let record = members.iter().find(|m| m.audience_pubkey == viewer);
    f.vault
        .leave_space_member(&record.unwrap().member_id)
        .unwrap();
    refused(invite(editor));
    assert_eq!(f.role(viewer), None);
    invite(&f.owner()).unwrap();
    assert_eq!(f.role(viewer), Some(SpaceRole::Editor));
}

#[test]
fn cntrl_f_276_someone_who_left_has_no_role() {
    let f = Fixture::new(ChannelType::Team);
    let admin = f.add(SpaceRole::Admin);
    let record = f.vault.list_space_members(&f.space).unwrap().remove(0);
    f.vault.leave_space_member(&record.member_id).unwrap();
    assert_eq!(f.role(admin), None);
    refused(f.vault.create_channel_as(admin, &f.space, "Side", true));
    let unknown = f.vault.space_role("space-missing", admin);
    assert!(matches!(unknown, Err(VaultError::SpaceNotFound(_))));
}

#[test]
fn cntrl_f_277_addresses_are_checked_and_kept_once() {
    let typed = [
        " Ann@Example.com ",
        "",
        "ann@example.com",
        "bo+x@mail.co.uk",
    ];
    assert_eq!(
        check_invite_emails(&typed).unwrap(),
        ["Ann@Example.com", "bo+x@mail.co.uk"]
    );
    for bad in [
        "ann",
        "ann@",
        "@example.com",
        "ann@example",
        "ann@@example.com",
        "ann@example..com",
        "ann@-example.com",
        "an n@example.com",
        "ann@example.com, bo@example.com",
        ".ann@example.com",
    ] {
        let error = check_invite_emails(&["ok@example.com", bad]).unwrap_err();
        assert_eq!(
            error.to_string(),
            format!("Not a valid email address: {bad}")
        );
    }
}

#[test]
fn cntrl_f_277_invites_stay_pending_until_used() {
    let f = Fixture::new(ChannelType::FriendsAndFamily);
    f.vault
        .set_space_default_role(&f.space, SpaceRole::Member)
        .unwrap();
    f.vault
        .save_pending_invites(&f.space, &["ann@example.com", "bo@example.com"])
        .unwrap();
    // A bad address saves nothing, and a known one is not added again.
    let bad = f
        .vault
        .save_pending_invites(&f.space, &["cy@example.com", "nope"]);
    assert!(matches!(bad, Err(VaultError::InvalidInput(_))));
    f.vault
        .save_pending_invites(&f.space, &[" ANN@example.com"])
        .unwrap();

    let f = f.restart();
    let invites = f.vault.pending_invites(&f.space).unwrap();
    let emails: Vec<_> = invites.iter().map(|i| i.email.as_str()).collect();
    assert_eq!(emails, ["ann@example.com", "bo@example.com"]);
    assert_ne!(invites[0].code, invites[1].code);
    assert!(f.vault.list_space_members(&f.space).unwrap().is_empty());

    refused(f.join("ann", None));
    refused(f.join("ann", Some("wrong")));
    joined(f.join("ann", Some(&invites[0].code)));
    assert_eq!(f.role("ann"), Some(SpaceRole::Member));
    refused(f.join("eve", Some(&invites[0].code)));
    assert_eq!(f.vault.pending_invites(&f.space).unwrap(), invites[1..]);
}

#[test]
fn cntrl_f_277_inviting_by_email_needs_the_permission() {
    let f = Fixture::new(ChannelType::Team);
    f.vault
        .set_space_default_role(&f.space, SpaceRole::Admin)
        .unwrap();
    let member = f.add(SpaceRole::Member);
    let save = |email: &str| f.vault.save_pending_invites_as(member, &f.space, &[email]);
    refused(save("ann@example.com"));
    f.switches(true, false, false);
    let invites = save("ann@example.com").unwrap();
    assert_eq!(invites[0].role, SpaceRole::Member, "not above the inviter");
    // Switched off again: the member's open invite stops working.
    f.switches(false, false, false);
    refused(f.join("ann", Some(&invites[0].code)));
    f.switches(true, false, false);
    joined(f.join("ann", Some(&invites[0].code)));
}

#[test]
fn cntrl_f_278_private_when_nothing_was_chosen() {
    let f = Fixture::new(ChannelType::Community);
    let settings = f.vault.space_community_settings(&f.space).unwrap();
    assert_eq!(settings, CommunitySettings::default());
    assert_eq!(settings.community_type, CommunityType::Private);
    assert_eq!(f.vault.space_invite_link_code(&f.space).unwrap(), None);
    refused(f.join("ann", None));
    refused(f.join("ann", Some("")));
}

#[test]
fn cntrl_f_278_each_type_with_the_link_on_and_off() {
    let f = Fixture::new(ChannelType::Community);
    for community_type in CommunityType::ALL {
        for invite_link in [true, false] {
            f.community(CommunitySettings {
                community_type,
                invite_link,
                ..OPEN_DOOR
            });
            let person = |how| format!("{}-{invite_link}-{how}", community_type.as_str());
            let public = community_type == CommunityType::Public;
            let code = f.vault.space_invite_link_code(&f.space).unwrap();
            let link_works = invite_link && community_type != CommunityType::InviteOnly;
            assert_eq!(code.is_some(), link_works);

            let open = f.join(&person("open"), None);
            if public {
                joined(open);
            } else {
                refused(open);
            }
            if let Some(code) = code {
                joined(f.join(&person("link"), Some(&code)));
            }
            let email = format!("{}@example.com", person("invite"));
            let invites = f.vault.save_pending_invites(&f.space, &[email]).unwrap();
            joined(f.join(&person("invite"), Some(&invites[0].code)));
        }
    }
}

#[test]
fn cntrl_f_278_an_old_link_stays_dead() {
    let f = Fixture::new(ChannelType::Community);
    let private = CommunitySettings {
        community_type: CommunityType::Private,
        ..OPEN_DOOR
    };
    let link = |f: &Fixture| f.vault.space_invite_link_code(&f.space).unwrap();
    f.community(private);
    let old = link(&f).unwrap();
    f.community(private);
    assert_eq!(link(&f).as_ref(), Some(&old), "saving again keeps the link");
    f.community(CommunitySettings {
        invite_link: false,
        ..private
    });
    refused(f.join("ann", Some(&old)));
    f.community(private);
    assert_ne!(link(&f).unwrap(), old);
    refused(f.join("ann", Some(&old)));
}

#[test]
fn cntrl_f_278_new_members_wait_when_approval_is_on() {
    let f = Fixture::new(ChannelType::Community);
    let admin = f.add(SpaceRole::Admin);
    let member = f.add(SpaceRole::Member);
    f.community(CommunitySettings {
        approve_new_members: true,
        ..OPEN_DOOR
    });
    waits(f.join("ann", None));
    waits(f.join("bo", None));
    waits(f.join("bo", None));
    assert_eq!(f.role("ann"), None);

    let f = f.restart();
    assert_eq!(f.vault.waiting_members(&f.space).unwrap().len(), 2);
    for nobody in [member, "ann", "stranger"] {
        refused(f.vault.approve_member_as(nobody, &f.space, "ann"));
        refused(f.vault.decline_member_as(nobody, &f.space, "ann"));
    }
    f.vault.approve_member_as(admin, &f.space, "ann").unwrap();
    assert_eq!(f.role("ann"), Some(SpaceRole::Viewer));
    f.vault
        .decline_member_as(&f.owner(), &f.space, "bo")
        .unwrap();
    assert_eq!(f.role("bo"), None);
    assert!(f.vault.waiting_members(&f.space).unwrap().is_empty());

    // A member's invite waits too; one from the owner or an Admin is the approval.
    refused(
        f.vault
            .invite_space_member_as(member, &f.space, "Cy", "cy", SpaceRole::Viewer),
    );
    for (inviter, waiting) in [(member, true), (admin, false)] {
        let email = format!("{inviter}@example.com");
        let invites = f
            .vault
            .save_pending_invites_as(inviter, &f.space, &[email])
            .unwrap();
        let person = format!("by-{inviter}");
        let result = f.join(&person, Some(&invites[0].code));
        if waiting {
            waits(result);
        } else {
            joined(result);
        }
    }
}

#[test]
fn cntrl_f_278_members_can_invite_on_and_off() {
    let f = Fixture::new(ChannelType::Community);
    let member = f.add(SpaceRole::Member);
    let viewer = f.add(SpaceRole::Viewer);
    let invite = |by: &str, email: &str| f.vault.save_pending_invites_as(by, &f.space, &[email]);
    f.community(CommunitySettings {
        members_can_invite: false,
        ..OPEN_DOOR
    });
    refused(invite(member, "ann@example.com"));
    invite(&f.owner(), "bo@example.com").unwrap();
    f.community(OPEN_DOOR);
    invite(member, "ann@example.com").unwrap();
    refused(invite(viewer, "cy@example.com"));
}

#[test]
fn cntrl_f_278_a_removed_person_waits_even_when_the_door_is_open() {
    let f = Fixture::new(ChannelType::Community);
    f.community(OPEN_DOOR);
    joined(f.join("ann", None));
    let record = f.vault.list_space_members(&f.space).unwrap().remove(0);
    joined(f.join("ann", None));
    assert_eq!(f.vault.list_space_members(&f.space).unwrap().len(), 1);
    f.vault.leave_space_member(&record.member_id).unwrap();
    waits(f.join("ann", None));
    assert_eq!(f.role("ann"), None);
}

#[test]
fn cntrl_f_278_settings_survive_a_restart_and_only_apply_to_a_community() {
    let mut f = Fixture::new(ChannelType::Community);
    for community_type in CommunityType::ALL {
        let settings = CommunitySettings {
            community_type,
            ..OPEN_DOOR
        };
        f.community(settings);
        f = f.restart();
        assert_eq!(
            f.vault.space_community_settings(&f.space).unwrap(),
            settings
        );
    }
    f.community(OPEN_DOOR);
    f.vault
        .set_space_channel_type(&f.space, ChannelType::Team)
        .unwrap();
    refused(f.join("ann", None));
    assert_eq!(f.vault.space_invite_link_code(&f.space).unwrap(), None);
}
