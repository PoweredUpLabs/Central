//! Vault entry: the order of the steps and the answers given so far (CNTRL-F-267).
//!
//! No UI and no I/O. Everything lives in memory until the caller creates or
//! opens the vault. The vault key, PIN and password are never held here.
//!
//! Step order follows Figma "Central — Screens & Workflows", page
//! "1 ∙ Vault Entry" (2.4.0, 26.12.25b16). Dialogs and error states (key not
//! recognized, lost key, key saving off) stay on the step that opens them.

use std::path::PathBuf;

/// The kind of channel picked on "Create a first channel".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChannelKind {
    Team,
    FriendsAndFamily,
    Community,
    JustMe,
}

/// Choices on "Team size".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TeamSize {
    UpTo5,
    UpTo20,
    UpTo100,
    Over100,
}

/// Choices on "Community type".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommunityType {
    Public,
    Private,
    InviteOnly,
}

/// Choices on "Choose a template".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Template {
    Blank,
    Projects,
    Wiki,
    Journal,
}

/// What was chosen on "Add login security". The secret itself is not stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoginSecurity {
    Pin,
    Password,
    Declined,
}

/// One screen of the flow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Welcome,
    CreateChannel,
    TeamSize,
    TeamRoles,
    TeamPermissions,
    GroupName,
    MemberInvites,
    CommunityType,
    InviteSettings,
    Template,
    BasicSetup,
    SetupDone,
    NameVault,
    ChooseLocation,
    VaultKey,
    SaveKey,
    VaultReady,
    EnterKey,
    VerifyKey,
    OpenVault,
    LoginSecurity,
    Finished,
}

/// Answers given so far. Each switch starts as its Figma frame shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answers {
    pub channel: Option<ChannelKind>,
    pub team_size: Option<TeamSize>,
    /// Row picked on "Team roles": 0 Admin, 1 Editor, 2 Member, 3 Viewer, 4 Guest.
    pub team_role: Option<usize>,
    pub members_can_invite_to_team: bool,
    pub members_can_create_channels: bool,
    pub members_can_share_outside: bool,
    pub group_name: String,
    pub invites: Vec<String>,
    pub community_type: Option<CommunityType>,
    pub invite_link: bool,
    pub approve_new_members: bool,
    pub members_can_invite: bool,
    pub template: Option<Template>,
    pub your_name: String,
    pub daily_notes: bool,
    pub vault_name: String,
    pub location: Option<PathBuf>,
    pub save_key: bool,
    pub login_security: Option<LoginSecurity>,
}

impl Default for Answers {
    fn default() -> Self {
        Self {
            channel: None,
            team_size: None,
            team_role: None,
            members_can_invite_to_team: true,
            members_can_create_channels: true,
            members_can_share_outside: false,
            group_name: String::new(),
            invites: Vec::new(),
            community_type: None,
            invite_link: true,
            approve_new_members: true,
            members_can_invite: false,
            template: None,
            your_name: String::new(),
            daily_notes: true,
            vault_name: String::new(),
            location: None,
            save_key: true,
            login_security: None,
        }
    }
}

/// The vault entry state machine.
#[derive(Debug, Clone)]
pub struct VaultEntry {
    step: Step,
    history: Vec<Step>,
    /// Set when "I already have a key" was opened after a forgotten PIN or password.
    reset_login: bool,
    pub answers: Answers,
}

impl Default for VaultEntry {
    fn default() -> Self {
        Self {
            step: Step::Welcome,
            history: Vec::new(),
            reset_login: false,
            answers: Answers::default(),
        }
    }
}

impl VaultEntry {
    /// First run: starts on Welcome.
    pub fn new() -> Self {
        Self::default()
    }

    /// "Add vault" from inside the app: starts on "Create a first channel".
    pub fn add_vault() -> Self {
        Self {
            step: Step::CreateChannel,
            ..Self::default()
        }
    }

    /// A locked vault asks for its own key.
    pub fn locked_vault() -> Self {
        Self {
            step: Step::EnterKey,
            ..Self::default()
        }
    }

    /// Forgotten PIN or password: enter the key, then set a new one.
    pub fn forgot_login() -> Self {
        Self {
            reset_login: true,
            ..Self::locked_vault()
        }
    }

    pub fn step(&self) -> Step {
        self.step
    }

    /// Welcome, "I am new here".
    pub fn start_new(&mut self) -> bool {
        self.leave_welcome(Step::CreateChannel)
    }

    /// Welcome, "I already have a key".
    pub fn have_key(&mut self) -> bool {
        self.leave_welcome(Step::EnterKey)
    }

    fn leave_welcome(&mut self, to: Step) -> bool {
        let on_welcome = self.step == Step::Welcome;
        if on_welcome {
            self.go(to);
        }
        on_welcome
    }

    /// Whether Continue is enabled on this step.
    /// "Team size" can be skipped, and so can "Choose a template" for a team or
    /// "Just me", which show "Not now". The role is the one team answer required.
    pub fn can_continue(&self) -> bool {
        let a = &self.answers;
        match self.step {
            // Welcome has its own two buttons.
            Step::Welcome | Step::Finished => false,
            Step::CreateChannel => a.channel.is_some(),
            Step::TeamRoles => a.team_role.is_some(),
            Step::GroupName => !a.group_name.trim().is_empty(),
            Step::CommunityType => a.community_type.is_some(),
            Step::Template => {
                a.template.is_some()
                    || matches!(a.channel, Some(ChannelKind::Team | ChannelKind::JustMe))
            }
            Step::NameVault => !a.vault_name.trim().is_empty(),
            Step::ChooseLocation => a.location.is_some(),
            Step::LoginSecurity => a.login_security.is_some(),
            _ => true,
        }
    }

    /// Continue. Returns false, and stays put, if the step is not answered.
    ///
    /// On `VerifyKey` the caller calls this once the key checked out, and
    /// [`Self::back`] if it did not.
    pub fn advance(&mut self) -> bool {
        if !self.can_continue() {
            return false;
        }
        let Some(next) = self.next() else {
            return false;
        };
        self.go(next);
        true
    }

    /// Back. Answers are kept. Returns false on the first step.
    pub fn back(&mut self) -> bool {
        if self.step == Step::Finished {
            return false;
        }
        match self.history.pop() {
            Some(previous) => {
                self.step = previous;
                true
            }
            None => false,
        }
    }

    /// The vault was made on "Save your key". There is no way back to the setup steps.
    pub(crate) fn vault_made(&mut self) {
        self.step = Step::VaultReady;
        self.history.clear();
    }

    fn go(&mut self, to: Step) {
        // The progress screen is never a place to go back to.
        if self.step != Step::VerifyKey {
            self.history.push(self.step);
        }
        self.step = to;
    }

    fn next(&self) -> Option<Step> {
        use ChannelKind as Kind;
        use Step as S;
        Some(match self.step {
            S::Welcome | S::Finished => return None,
            S::CreateChannel => match self.answers.channel? {
                Kind::Team => S::TeamSize,
                Kind::FriendsAndFamily => S::GroupName,
                Kind::Community => S::CommunityType,
                Kind::JustMe => S::Template,
            },
            S::TeamSize => S::TeamRoles,
            S::TeamRoles => S::TeamPermissions,
            S::TeamPermissions => S::Template,
            S::GroupName => S::MemberInvites,
            S::MemberInvites => S::Template,
            S::CommunityType => S::InviteSettings,
            S::InviteSettings => S::Template,
            S::Template if self.answers.channel == Some(Kind::JustMe) => S::BasicSetup,
            S::Template | S::BasicSetup => S::SetupDone,
            S::SetupDone => S::NameVault,
            S::NameVault => S::ChooseLocation,
            S::ChooseLocation => S::VaultKey,
            S::VaultKey => S::SaveKey,
            S::SaveKey => S::VaultReady,
            S::VaultReady => S::LoginSecurity,
            S::EnterKey => S::VerifyKey,
            S::VerifyKey => S::OpenVault,
            S::OpenVault if self.reset_login => S::LoginSecurity,
            S::OpenVault | S::LoginSecurity => S::Finished,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Step as S;

    fn answered(kind: ChannelKind) -> Answers {
        Answers {
            channel: Some(kind),
            team_size: Some(TeamSize::UpTo5),
            team_role: Some(0),
            group_name: "Group".into(),
            community_type: Some(CommunityType::Private),
            template: Some(Template::Blank),
            vault_name: "Vault".into(),
            location: Some(PathBuf::from("somewhere")),
            login_security: Some(LoginSecurity::Declined),
            ..Answers::default()
        }
    }

    fn walk(entry: &mut VaultEntry) -> Vec<Step> {
        let mut seen = vec![entry.step()];
        while entry.advance() {
            seen.push(entry.step());
        }
        seen
    }

    fn new_channel(kind: ChannelKind, own: &[Step]) {
        let mut entry = VaultEntry::new();
        assert!(entry.start_new());
        entry.answers = answered(kind);
        let mut expected = vec![S::CreateChannel];
        expected.extend_from_slice(own);
        expected.extend([
            S::SetupDone,
            S::NameVault,
            S::ChooseLocation,
            S::VaultKey,
            S::SaveKey,
            S::VaultReady,
            S::LoginSecurity,
            S::Finished,
        ]);
        assert_eq!(walk(&mut entry), expected);
    }

    /// CNTRL-B-010
    #[test]
    fn switches_start_as_the_frames_show() {
        let answers = VaultEntry::new().answers;
        assert!(answers.members_can_invite_to_team);
        assert!(answers.members_can_create_channels);
        assert!(!answers.members_can_share_outside);
        assert!(answers.invite_link);
        assert!(answers.approve_new_members);
        assert!(!answers.members_can_invite);
        assert!(answers.daily_notes);
        assert!(answers.save_key);
    }

    #[test]
    fn team_path() {
        new_channel(
            ChannelKind::Team,
            &[S::TeamSize, S::TeamRoles, S::TeamPermissions, S::Template],
        );
    }

    #[test]
    fn team_skips_size_and_template_but_not_the_role() {
        let mut entry = VaultEntry::add_vault();
        entry.answers.channel = Some(ChannelKind::Team);
        assert!(entry.advance());
        assert!(entry.advance(), "no team size picked");
        assert_eq!(entry.step(), S::TeamRoles);
        assert_eq!(entry.answers.team_size, None);
        assert!(!entry.advance(), "no role picked");
        entry.answers.team_role = Some(0);
        assert!(entry.advance());
        assert_eq!(entry.step(), S::TeamPermissions);
        assert!(entry.advance());
        assert!(entry.advance(), "no template picked");
        assert_eq!(entry.step(), S::SetupDone);
        assert_eq!(entry.answers.template, None);

        entry = VaultEntry::add_vault();
        entry.answers.channel = Some(ChannelKind::JustMe);
        assert!(entry.advance());
        assert!(entry.advance(), "Just me has \"Not now\" too");
        assert_eq!(entry.step(), S::BasicSetup);

        entry = VaultEntry::add_vault();
        entry.answers.channel = Some(ChannelKind::Community);
        for _ in 0..3 {
            entry.answers.community_type = Some(CommunityType::Public);
            assert!(entry.advance());
        }
        assert_eq!(entry.step(), S::Template);
        assert!(!entry.advance(), "other kinds still pick a template");
    }

    #[test]
    fn friends_and_family_path() {
        new_channel(
            ChannelKind::FriendsAndFamily,
            &[S::GroupName, S::MemberInvites, S::Template],
        );
    }

    #[test]
    fn community_path() {
        new_channel(
            ChannelKind::Community,
            &[S::CommunityType, S::InviteSettings, S::Template],
        );
    }

    #[test]
    fn just_me_path() {
        new_channel(ChannelKind::JustMe, &[S::Template, S::BasicSetup]);
    }

    #[test]
    fn existing_key_path() {
        let mut entry = VaultEntry::new();
        assert!(entry.have_key());
        assert_eq!(
            walk(&mut entry),
            [S::EnterKey, S::VerifyKey, S::OpenVault, S::Finished]
        );
    }

    #[test]
    fn forgotten_login_sets_a_new_one() {
        let mut entry = VaultEntry::forgot_login();
        assert_eq!(
            walk(&mut entry),
            [S::EnterKey, S::VerifyKey, S::OpenVault, S::LoginSecurity]
        );
        entry.answers.login_security = Some(LoginSecurity::Pin);
        assert!(entry.advance());
        assert_eq!(entry.step(), S::Finished);
    }

    #[test]
    fn back_keeps_answers_and_follows_a_changed_kind() {
        let mut entry = VaultEntry::add_vault();
        assert!(!entry.advance(), "no kind picked yet");
        entry.answers = answered(ChannelKind::Team);
        assert!(entry.advance());
        assert!(entry.advance());
        assert!(entry.back());
        assert!(entry.back());
        assert_eq!(entry.answers, answered(ChannelKind::Team));
        assert!(!entry.back(), "first step");

        entry.answers.channel = Some(ChannelKind::JustMe);
        assert!(entry.advance());
        assert_eq!(entry.step(), S::Template);
    }

    #[test]
    fn back_skips_the_progress_screen() {
        let mut entry = VaultEntry::locked_vault();
        assert!(entry.advance());
        assert!(entry.back(), "key not recognized");
        assert_eq!(entry.step(), S::EnterKey);
        assert!(entry.advance());
        assert!(entry.advance());
        assert!(entry.back());
        assert_eq!(entry.step(), S::EnterKey);
    }
}
