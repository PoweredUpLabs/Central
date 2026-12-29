//! Who may do what in a Space: roles, team permissions, invites and community
//! settings (CNTRL-F-276, CNTRL-F-277, CNTRL-F-278).
//!
//! The settings are Space setup answers, so they live in the account space and
//! only the owner's devices hold them. Every `_as` function takes the public key
//! of the person asking and refuses what that person may not do. It trusts the
//! caller to have checked that the key really is theirs. The older functions
//! without a person ([`VaultManager::invite_space_member`],
//! [`VaultManager::create_share_grant`], [`VaultManager::create_space`]) are the
//! vault owner acting on their own vault.

use crate::schema_objects::member_object_id;
use crate::space_setup::ChannelType;
use crate::types::{
    ObjectType, PropertyValue, ShareGrant, SpaceConfig, SpaceMember, UcanMemberCapability,
};
use crate::vault::{VaultError, VaultManager};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::collections::HashSet;

/// Role on a member object. Separate from `role`, which holds the UCAN capability.
const TEAM_ROLE_KEY: &str = "team_role";

const DEFAULT_ROLE_KEY: &str = "default_role";
/// Shared by "Team permissions" and the community "Invite settings".
const MEMBERS_INVITE_KEY: &str = "members_can_invite";
const MEMBERS_CREATE_KEY: &str = "members_can_create_channels";
const MEMBERS_SHARE_KEY: &str = "members_can_share_outside";
const COMMUNITY_TYPE_KEY: &str = "community_type";
const APPROVE_KEY: &str = "approve_new_members";
const LINK_CODE_KEY: &str = "invite_link_code";
const INVITES_KEY: &str = "pending_invites";
const WAITING_KEY: &str = "waiting_members";

/// A person's role in a Space. Ordered from the fewest rights to the most.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpaceRole {
    /// Reads only.
    Viewer,
    /// Reads and comments.
    Guest,
    Member,
    Editor,
    Admin,
}

impl SpaceRole {
    /// In the order people see them.
    pub const ALL: [Self; 5] = [
        Self::Admin,
        Self::Editor,
        Self::Member,
        Self::Viewer,
        Self::Guest,
    ];

    /// Stored value. Never change these strings.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Admin => "admin",
            Self::Editor => "editor",
            Self::Member => "member",
            Self::Viewer => "viewer",
            Self::Guest => "guest",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|r| r.as_str() == value)
    }

    /// Everyone but a Viewer.
    pub fn can_comment(self) -> bool {
        self != Self::Viewer
    }

    // Decided by Powerline, 2026-12-26 (#588): the owner and Admins can always invite
    // members, create channels and share outside the team. The three switches decide it
    // for Editors and Members. Viewers and Guests never can.

    /// Owner and Admin always; Editor and Member when the switch is on; Viewer
    /// and Guest never.
    fn allows(self, switch_on: bool) -> bool {
        match self {
            Self::Admin => true,
            Self::Editor | Self::Member => switch_on,
            Self::Viewer | Self::Guest => false,
        }
    }

    /// The UCAN capability this role is issued. Never the Space root: only
    /// [`VaultManager::hand_space_root_to_member`] gives that.
    pub fn capability(self) -> UcanMemberCapability {
        match self {
            Self::Admin => UcanMemberCapability::Share,
            Self::Editor | Self::Member => UcanMemberCapability::Write,
            Self::Viewer | Self::Guest => UcanMemberCapability::Read,
        }
    }

    /// Role of someone invited before roles existed.
    fn from_capability(capability: UcanMemberCapability) -> Self {
        match capability {
            UcanMemberCapability::Root => Self::Admin,
            UcanMemberCapability::Share | UcanMemberCapability::Write => Self::Editor,
            UcanMemberCapability::Read => Self::Viewer,
        }
    }
}

/// The three things "Team permissions" switches on or off.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TeamPermission {
    InviteMembers,
    CreateChannels,
    ShareOutside,
}

impl TeamPermission {
    fn key(self) -> &'static str {
        match self {
            Self::InviteMembers => MEMBERS_INVITE_KEY,
            Self::CreateChannels => MEMBERS_CREATE_KEY,
            Self::ShareOutside => MEMBERS_SHARE_KEY,
        }
    }

    fn refusal(self) -> &'static str {
        match self {
            Self::InviteMembers => "you can't invite members to this Space",
            Self::CreateChannels => "you can't create channels in this Space",
            Self::ShareOutside => "you can't share outside this Space",
        }
    }
}

/// "Team permissions". All off in a Space where they were never answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TeamPermissions {
    pub invite_members: bool,
    pub create_channels: bool,
    pub share_outside: bool,
}

/// How people get into a community.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CommunityType {
    /// Anyone can join.
    Public,
    /// The invite link or a personal invite.
    #[default]
    Private,
    /// A personal invite only; the invite link does not work.
    InviteOnly,
}

impl CommunityType {
    pub const ALL: [Self; 3] = [Self::Public, Self::Private, Self::InviteOnly];

    /// Stored value. Never change these strings.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Public => "public",
            Self::Private => "private",
            Self::InviteOnly => "invite_only",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|t| t.as_str() == value)
    }
}

/// "Community type" and "Invite settings". The default is what applies when
/// nothing was chosen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommunitySettings {
    pub community_type: CommunityType,
    pub invite_link: bool,
    pub approve_new_members: bool,
    pub members_can_invite: bool,
}

impl Default for CommunitySettings {
    fn default() -> Self {
        Self {
            community_type: CommunityType::Private,
            invite_link: false,
            approve_new_members: true,
            members_can_invite: false,
        }
    }
}

/// An invite that is saved and not sent. Central can't send email yet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingInvite {
    pub email: String,
    pub role: SpaceRole,
    /// Secret that lets one person join. Only the invited person may see it.
    pub code: String,
    /// Public key of the person who invited them.
    pub invited_by: String,
}

/// Someone who asked to join and waits for the owner or an Admin.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WaitingMember {
    pub display_name: String,
    pub public_key: String,
    pub role: SpaceRole,
}

/// What happened when someone asked to join.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JoinOutcome {
    Joined(SpaceMember),
    WaitingForApproval,
}

/// Trims and checks the typed addresses. Blank rows are skipped, and the same
/// address (ignoring case) is kept once. One bad address refuses the whole list.
pub fn check_invite_emails<S: AsRef<str>>(entries: &[S]) -> Result<Vec<String>, VaultError> {
    let mut seen = HashSet::new();
    let (mut good, mut bad) = (Vec::new(), Vec::new());
    for email in entries.iter().map(|e| e.as_ref().trim()) {
        if email.is_empty() || !seen.insert(email.to_lowercase()) {
            continue;
        }
        if is_email(email) {
            good.push(email.to_string());
        } else {
            bad.push(email);
        }
    }
    if bad.is_empty() {
        return Ok(good);
    }
    Err(VaultError::InvalidInput(format!(
        "Not a valid email address: {}",
        bad.join(", ")
    )))
}

fn is_email(email: &str) -> bool {
    let Some((name, domain)) = email.split_once('@') else {
        return false;
    };
    let labels: Vec<&str> = domain.split('.').collect();
    email.len() <= 254
        && name.len() <= 64
        && name.split('.').all(|part| !part.is_empty())
        && !name
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || "\"(),:;<>[]\\".contains(c))
        && labels.len() >= 2
        && labels.iter().all(|label| {
            !label.is_empty()
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label.chars().all(|c| c.is_alphanumeric() || c == '-')
        })
}

fn denied(message: &str) -> VaultError {
    VaultError::AccessDenied(message.into())
}

fn on_off(on: bool) -> &'static str {
    if on {
        "on"
    } else {
        "off"
    }
}

fn new_code() -> String {
    uuid::Uuid::new_v4().simple().to_string()
}

// Roles and team permissions (CNTRL-F-276).
impl VaultManager {
    /// The role new people get.
    pub fn set_space_default_role(
        &self,
        space_id: &str,
        role: SpaceRole,
    ) -> Result<(), VaultError> {
        self.set_space_answer(space_id, DEFAULT_ROLE_KEY, role.as_str())
    }

    /// `None` when it was never chosen; new people are then Viewers.
    pub fn space_default_role(&self, space_id: &str) -> Result<Option<SpaceRole>, VaultError> {
        let answer = self.space_answer(space_id, DEFAULT_ROLE_KEY)?;
        Ok(answer.as_deref().and_then(SpaceRole::parse))
    }

    pub fn set_space_team_permissions(
        &self,
        space_id: &str,
        permissions: TeamPermissions,
    ) -> Result<(), VaultError> {
        for (key, on) in [
            (MEMBERS_INVITE_KEY, permissions.invite_members),
            (MEMBERS_CREATE_KEY, permissions.create_channels),
            (MEMBERS_SHARE_KEY, permissions.share_outside),
        ] {
            self.set_space_answer(space_id, key, on_off(on))?;
        }
        Ok(())
    }

    pub fn space_team_permissions(&self, space_id: &str) -> Result<TeamPermissions, VaultError> {
        Ok(TeamPermissions {
            invite_members: self.switch_is_on(space_id, MEMBERS_INVITE_KEY)?,
            create_channels: self.switch_is_on(space_id, MEMBERS_CREATE_KEY)?,
            share_outside: self.switch_is_on(space_id, MEMBERS_SHARE_KEY)?,
        })
    }

    fn switch_is_on(&self, space_id: &str, key: &str) -> Result<bool, VaultError> {
        Ok(self.space_answer(space_id, key)?.as_deref() == Some("on"))
    }

    /// The role of a person in a Space, or `None` if they are not in it. The
    /// vault's own account owns every Space in it and counts as Admin.
    pub fn space_role(
        &self,
        space_id: &str,
        person_pubkey: &str,
    ) -> Result<Option<SpaceRole>, VaultError> {
        let person = person_pubkey.trim();
        if !self.list_spaces()?.iter().any(|s| s.space_id == space_id) {
            return Err(VaultError::SpaceNotFound(space_id.to_string()));
        }
        if person == self.public_key_hex() {
            return Ok(Some(SpaceRole::Admin));
        }
        let mut role = None;
        for member in self.active_records(space_id, person)? {
            role = role.max(Some(self.member_team_role(&member)?));
        }
        Ok(role)
    }

    fn active_records(&self, space_id: &str, person: &str) -> Result<Vec<SpaceMember>, VaultError> {
        let mut members = self.list_space_members(space_id)?;
        members.retain(|m| m.is_active() && !person.is_empty() && m.audience_pubkey == person);
        Ok(members)
    }

    /// True for anyone who is or was in the Space.
    fn was_member(&self, space_id: &str, person: &str) -> Result<bool, VaultError> {
        let members = self.list_space_members(space_id)?;
        Ok(members.iter().any(|m| m.audience_pubkey == person))
    }

    /// The saved role, never above the capability the person holds.
    fn member_team_role(&self, member: &SpaceMember) -> Result<SpaceRole, VaultError> {
        let doc = self.get_object(&member_object_id(&member.space_id, &member.member_id))?;
        let saved = doc.and_then(|d| {
            let value = d.public_properties.get(TEAM_ROLE_KEY)?.as_text()?;
            // A role this version doesn't know gets the fewest rights.
            Some(SpaceRole::parse(value).unwrap_or(SpaceRole::Viewer))
        });
        let from_capability = SpaceRole::from_capability(member.capability);
        Ok(match saved {
            // The Space root was handed over after the role was saved.
            _ if member.capability.is_space_root() => from_capability,
            Some(role) if role.capability() == member.capability => role,
            Some(role) => role.min(from_capability),
            None => from_capability,
        })
    }

    /// Someone's rights are changed by the member functions, not by editing the
    /// member object like any other object.
    pub(crate) fn reject_member_access_write(
        &self,
        object_id: &str,
        key: &str,
    ) -> Result<(), VaultError> {
        const LOCKED: [&str; 7] = [
            TEAM_ROLE_KEY,
            "role",
            "public_key",
            "member_id",
            "left_at",
            "ucan_cid",
            "ucan_token_json",
        ];
        let locked = LOCKED.contains(&key)
            && self
                .get_object(object_id)?
                .is_some_and(|doc| doc.object_type == ObjectType::MemberObject);
        if locked {
            return Err(denied("a member's role and access can't be edited here"));
        }
        if key == crate::profile::ACCOUNT_KEY
            && self
                .get_object(object_id)?
                .is_some_and(|doc| doc.object_type == ObjectType::Profile)
        {
            return Err(denied("Account is set by Central and can't be edited"));
        }
        Ok(())
    }

    /// Changes someone's role. Their old grant is revoked and a new one issued,
    /// so they get a new member record.
    pub fn set_space_member_role(
        &self,
        space_id: &str,
        person_pubkey: &str,
        role: SpaceRole,
    ) -> Result<SpaceMember, VaultError> {
        let person = person_pubkey.trim();
        let records = self.active_records(space_id, person)?;
        let Some(name) = records.first().map(|m| m.display_name.clone()) else {
            return Err(VaultError::MemberNotFound(person.to_string()));
        };
        for record in records {
            self.leave_space_member(&record.member_id)?;
        }
        self.add_member_with_role(space_id, &name, person, role)
    }

    fn add_member_with_role(
        &self,
        space_id: &str,
        display_name: &str,
        person_pubkey: &str,
        role: SpaceRole,
    ) -> Result<SpaceMember, VaultError> {
        let member =
            self.invite_space_member(space_id, display_name, person_pubkey, role.capability())?;
        self.apply_local(&member_object_id(space_id, &member.member_id), |managed| {
            let value = PropertyValue::Text(role.as_str().into());
            managed.set_property(false, TEAM_ROLE_KEY, value)?;
            Ok(())
        })?;
        Ok(member)
    }

    /// Refuses a person who may not do this in the Space.
    pub fn check_team_permission(
        &self,
        space_id: &str,
        person_pubkey: &str,
        permission: TeamPermission,
    ) -> Result<(), VaultError> {
        let role = self.space_role(space_id, person_pubkey)?;
        let switch_on = self.switch_is_on(space_id, permission.key())?;
        if role.is_some_and(|role| role.allows(switch_on)) {
            Ok(())
        } else {
            Err(denied(permission.refusal()))
        }
    }

    /// Adds a member on behalf of `actor_pubkey`, who can't give more than their own role.
    pub fn invite_space_member_as(
        &self,
        actor_pubkey: &str,
        space_id: &str,
        display_name: &str,
        person_pubkey: &str,
        role: SpaceRole,
    ) -> Result<SpaceMember, VaultError> {
        self.check_team_permission(space_id, actor_pubkey, TeamPermission::InviteMembers)?;
        let actor_role = self.space_role(space_id, actor_pubkey)?;
        if Some(role) > actor_role {
            return Err(denied("you can't give a role above your own"));
        }
        let person = person_pubkey.trim();
        // Changing the role of someone already here is up to the owner.
        if self.space_role(space_id, person)?.is_some() {
            return Err(denied("this person is already in the Space"));
        }
        let approve = self
            .community(space_id)?
            .is_some_and(|c| c.approve_new_members)
            || self.was_member(space_id, person)?;
        if approve && actor_role != Some(SpaceRole::Admin) {
            return Err(denied("the owner or an Admin has to let this person in"));
        }
        self.add_member_with_role(space_id, display_name, person_pubkey, role)
    }

    /// Creates a channel on behalf of a person in the team Space `team_space_id`.
    pub fn create_channel_as(
        &self,
        actor_pubkey: &str,
        team_space_id: &str,
        name: &str,
        is_private: bool,
    ) -> Result<SpaceConfig, VaultError> {
        self.check_team_permission(team_space_id, actor_pubkey, TeamPermission::CreateChannels)?;
        self.create_space(name, is_private)
    }

    /// Shares an object with another Space on behalf of a person in its own Space.
    pub fn create_share_grant_as(
        &self,
        actor_pubkey: &str,
        object_id: &str,
        target_space: &str,
    ) -> Result<ShareGrant, VaultError> {
        let doc = self
            .get_object(object_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))?;
        self.check_team_permission(&doc.space_id, actor_pubkey, TeamPermission::ShareOutside)?;
        self.create_share_grant(object_id, target_space)
    }
}

// Invites by email (CNTRL-F-277).
impl VaultManager {
    /// Saves the addresses typed during setup as invites from the owner. Call it
    /// after setup is finished. Nothing is sent. Returns every pending invite.
    pub fn save_pending_invites<S: AsRef<str>>(
        &self,
        space_id: &str,
        emails: &[S],
    ) -> Result<Vec<PendingInvite>, VaultError> {
        self.save_pending_invites_as(self.public_key_hex(), space_id, emails)
    }

    /// The invites get the Space's default role, or the inviter's role if that is lower.
    pub fn save_pending_invites_as<S: AsRef<str>>(
        &self,
        actor_pubkey: &str,
        space_id: &str,
        emails: &[S],
    ) -> Result<Vec<PendingInvite>, VaultError> {
        self.check_team_permission(space_id, actor_pubkey, TeamPermission::InviteMembers)?;
        let emails = check_invite_emails(emails)?;
        let role = self.new_person_role(space_id)?;
        let role = self
            .space_role(space_id, actor_pubkey)?
            .map_or(SpaceRole::Viewer, |own| own.min(role));
        let mut invites = self.pending_invites(space_id)?;
        for email in emails {
            let known = |i: &PendingInvite| i.email.to_lowercase() == email.to_lowercase();
            if !invites.iter().any(known) {
                invites.push(PendingInvite {
                    email,
                    role,
                    code: new_code(),
                    invited_by: actor_pubkey.trim().to_string(),
                });
            }
        }
        self.set_list(space_id, INVITES_KEY, &invites)?;
        Ok(invites)
    }

    pub fn pending_invites(&self, space_id: &str) -> Result<Vec<PendingInvite>, VaultError> {
        self.list_answer(space_id, INVITES_KEY)
    }

    fn new_person_role(&self, space_id: &str) -> Result<SpaceRole, VaultError> {
        let role = self.space_default_role(space_id)?;
        Ok(role.unwrap_or(SpaceRole::Viewer))
    }

    fn list_answer<T: DeserializeOwned>(
        &self,
        space_id: &str,
        key: &str,
    ) -> Result<Vec<T>, VaultError> {
        match self.space_answer(space_id, key)? {
            Some(json) => Ok(serde_json::from_str(&json)?),
            None => Ok(Vec::new()),
        }
    }

    fn set_list<T: Serialize>(
        &self,
        space_id: &str,
        key: &str,
        items: &[T],
    ) -> Result<(), VaultError> {
        self.set_space_answer(space_id, key, &serde_json::to_string(items)?)
    }
}

// Community type and invite settings (CNTRL-F-278).
impl VaultManager {
    /// Turning the invite link off and on again makes a new link; the old one stays dead.
    pub fn set_space_community_settings(
        &self,
        space_id: &str,
        settings: CommunitySettings,
    ) -> Result<(), VaultError> {
        let code = if settings.invite_link {
            let current = self.space_answer(space_id, LINK_CODE_KEY)?;
            current.filter(|c| !c.is_empty()).unwrap_or_else(new_code)
        } else {
            String::new()
        };
        for (key, value) in [
            (COMMUNITY_TYPE_KEY, settings.community_type.as_str()),
            (LINK_CODE_KEY, &code),
            (APPROVE_KEY, on_off(settings.approve_new_members)),
            (MEMBERS_INVITE_KEY, on_off(settings.members_can_invite)),
        ] {
            self.set_space_answer(space_id, key, value)?;
        }
        Ok(())
    }

    /// Private, with no link and with approval, when nothing was chosen.
    pub fn space_community_settings(
        &self,
        space_id: &str,
    ) -> Result<CommunitySettings, VaultError> {
        let community_type = self.space_answer(space_id, COMMUNITY_TYPE_KEY)?;
        let link = self.space_answer(space_id, LINK_CODE_KEY)?;
        Ok(CommunitySettings {
            community_type: community_type
                .as_deref()
                .and_then(CommunityType::parse)
                .unwrap_or_default(),
            invite_link: link.is_some_and(|code| !code.is_empty()),
            approve_new_members: self.space_answer(space_id, APPROVE_KEY)?.as_deref()
                != Some("off"),
            members_can_invite: self.switch_is_on(space_id, MEMBERS_INVITE_KEY)?,
        })
    }

    /// The settings of a Space whose channel type is Community, else `None`.
    fn community(&self, space_id: &str) -> Result<Option<CommunitySettings>, VaultError> {
        if self.space_channel_type(space_id)? != Some(ChannelType::Community) {
            return Ok(None);
        }
        self.space_community_settings(space_id).map(Some)
    }

    /// The secret part of the invite link, or `None` when the link does not work.
    pub fn space_invite_link_code(&self, space_id: &str) -> Result<Option<String>, VaultError> {
        let works = self
            .community(space_id)?
            .is_some_and(|c| c.invite_link && c.community_type != CommunityType::InviteOnly);
        if !works {
            return Ok(None);
        }
        self.space_answer(space_id, LINK_CODE_KEY)
    }

    /// Someone asks to join. `code` is from the invite link or their own invite;
    /// only a Public community lets people in without one.
    pub fn join_space(
        &self,
        space_id: &str,
        display_name: &str,
        person_pubkey: &str,
        code: Option<&str>,
    ) -> Result<JoinOutcome, VaultError> {
        let (name, person) = (display_name.trim(), person_pubkey.trim());
        if name.is_empty() || person.is_empty() || person == self.public_key_hex() {
            return Err(VaultError::InvalidMember);
        }
        if let Some(member) = self.active_records(space_id, person)?.pop() {
            return Ok(JoinOutcome::Joined(member));
        }
        let code = code.map(str::trim).filter(|c| !c.is_empty());
        let community = self.community(space_id)?;
        let mut invites = self.pending_invites(space_id)?;
        let invite = invites
            .iter()
            .position(|i| Some(i.code.as_str()) == code)
            .map(|at| invites.remove(at));

        let (role, invited_by_admin) = if let Some(invite) = &invite {
            // The invite counts only while its sender may still invite.
            self.check_team_permission(
                space_id,
                &invite.invited_by,
                TeamPermission::InviteMembers,
            )?;
            let sender = self.space_role(space_id, &invite.invited_by)?;
            let role = sender.map_or(SpaceRole::Viewer, |sender| sender.min(invite.role));
            (role, sender == Some(SpaceRole::Admin))
        } else {
            let public = community.is_some_and(|c| c.community_type == CommunityType::Public);
            let by_link =
                code.is_some() && self.space_invite_link_code(space_id)?.as_deref() == code;
            if !public && !by_link {
                return Err(denied("you need an invite to join this Space"));
            }
            (self.new_person_role(space_id)?, false)
        };

        // Someone who left or was removed can't walk back in through an open door.
        let approve = community.is_some_and(|c| c.approve_new_members)
            || self.was_member(space_id, person)?;
        if invite.is_some() {
            // Used up first, so a crash can't leave it open for a second person.
            self.set_list(space_id, INVITES_KEY, &invites)?;
        }
        if approve && !invited_by_admin {
            let mut waiting = self.waiting_members(space_id)?;
            waiting.retain(|w| w.public_key != person);
            waiting.push(WaitingMember {
                display_name: name.to_string(),
                public_key: person.to_string(),
                role,
            });
            self.set_list(space_id, WAITING_KEY, &waiting)?;
            return Ok(JoinOutcome::WaitingForApproval);
        }
        let member = self.add_member_with_role(space_id, name, person, role)?;
        Ok(JoinOutcome::Joined(member))
    }

    pub fn waiting_members(&self, space_id: &str) -> Result<Vec<WaitingMember>, VaultError> {
        self.list_answer(space_id, WAITING_KEY)
    }

    /// Lets a waiting person in. Only the owner or an Admin can.
    pub fn approve_member_as(
        &self,
        actor_pubkey: &str,
        space_id: &str,
        person_pubkey: &str,
    ) -> Result<SpaceMember, VaultError> {
        let person = self.take_waiting(actor_pubkey, space_id, person_pubkey)?;
        self.add_member_with_role(
            space_id,
            &person.display_name,
            &person.public_key,
            person.role,
        )
    }

    /// Turns a waiting person away. Only the owner or an Admin can.
    pub fn decline_member_as(
        &self,
        actor_pubkey: &str,
        space_id: &str,
        person_pubkey: &str,
    ) -> Result<(), VaultError> {
        self.take_waiting(actor_pubkey, space_id, person_pubkey)?;
        Ok(())
    }

    fn take_waiting(
        &self,
        actor_pubkey: &str,
        space_id: &str,
        person_pubkey: &str,
    ) -> Result<WaitingMember, VaultError> {
        if self.space_role(space_id, actor_pubkey)? != Some(SpaceRole::Admin) {
            return Err(denied("only the owner or an Admin can approve members"));
        }
        let mut waiting = self.waiting_members(space_id)?;
        let at = waiting
            .iter()
            .position(|w| w.public_key == person_pubkey.trim())
            .ok_or_else(|| VaultError::MemberNotFound(person_pubkey.to_string()))?;
        let person = waiting.remove(at);
        self.set_list(space_id, WAITING_KEY, &waiting)?;
        Ok(person)
    }
}
