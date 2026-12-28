//! Makes the vault from the finished vault entry answers (CNTRL-F-270).

use db_core::profile::check_name;
use db_core::vault_creation::CreateStep;
use db_core::{
    ChannelType, CommunitySettings, CommunityType as SpaceCommunityType, SpaceRole,
    StarterTemplate, TeamPermissions, TeamSize as SpaceTeamSize, VaultManager,
};

use crate::settings::{
    apply_settings_intent, ensure_account_settings, make_vault, SettingsError, SettingsIntent,
    SettingsState,
};
use crate::vault_entry::{
    Answers, ChannelKind, CommunityType, Step, TeamSize, Template, VaultEntry,
};

const PERSONAL_SPACE_ID: &str = "space-personal-vault";

/// Points where tests can make creation fail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    Vault(CreateStep),
    Names,
    DailyNotes,
    Channel,
    ChannelType,
    TeamSize,
    Template,
    People,
}

/// Continue on "Save your key": makes the vault once and moves `entry` to "Vault is ready".
///
/// The key must have been shown first with `CreateVault { phrase_ack: false }`. On an error
/// nothing is left of the vault, `entry` stays put, and the same call tries again with the
/// same key. `Ok(None)` means this entry already made its vault: a second press.
pub fn create_vault_from_answers(
    state: &mut SettingsState,
    entry: &mut VaultEntry,
) -> Result<Option<VaultManager>, SettingsError> {
    create_with(state, entry, &|_| Ok(()))
}

fn create_with(
    state: &mut SettingsState,
    entry: &mut VaultEntry,
    at: &dyn Fn(Stage) -> Result<(), SettingsError>,
) -> Result<Option<VaultManager>, SettingsError> {
    match entry.step() {
        Step::SaveKey => {}
        Step::VaultReady | Step::LoginSecurity | Step::Finished if state.vault_ready => {
            return Ok(None)
        }
        _ => return Err(message("Finish the setup steps first.")),
    }
    if state.pending_phrase.is_none() {
        return Err(message("Show the vault key first."));
    }
    let answers = &entry.answers;
    let kind = answers
        .channel
        .ok_or_else(|| message("Choose who the channel is for."))?;
    let vault_name = check_name(&answers.vault_name)?;
    // Only "Friends and family" asks for a name.
    let channel_name = match kind {
        ChannelKind::JustMe => None,
        ChannelKind::Team => Some("Team"),
        ChannelKind::Community => Some("Community"),
        ChannelKind::FriendsAndFamily => Some(check_name(&answers.group_name)?),
    };
    let your_name = match answers.your_name.trim() {
        "" => None,
        name => Some(check_name(name)?),
    };
    let path = answers
        .location
        .clone()
        .ok_or_else(|| message("Choose where to keep the vault."))?;
    apply_settings_intent(None, state, &SettingsIntent::ChooseVaultFolder { path })?;
    state.save_key = answers.save_key;

    let fill = |vault: &VaultManager| {
        ensure_account_settings(vault)?;
        vault.set_vault_name(vault_name)?;
        // "Just me" lives in the vault's own private Space, so it starts with the vault's
        // name. Renaming either one later leaves the other alone (CNTRL-F-167).
        if kind == ChannelKind::JustMe {
            vault.update_space_profile(PERSONAL_SPACE_ID, vault_name, "", "")?;
        }
        if let Some(name) = your_name {
            vault.set_owner_display_name(name)?;
        }
        at(Stage::Names)?;
        // Only "Just me" shows this switch; the others keep daily notes off.
        if kind == ChannelKind::JustMe {
            vault.set_daily_notes_enabled(answers.daily_notes)?;
        }
        at(Stage::DailyNotes)?;
        let space_id = match channel_name {
            // The vault's own private Space is the first channel.
            None => PERSONAL_SPACE_ID.to_string(),
            Some(name) => vault.create_space(name, false)?.space_id,
        };
        at(Stage::Channel)?;
        vault.set_space_channel_type(&space_id, channel_type(kind))?;
        at(Stage::ChannelType)?;
        if kind == ChannelKind::Team {
            vault.set_space_team_size(&space_id, answers.team_size.map(team_size))?;
        }
        at(Stage::TeamSize)?;
        if let Some(template) = answers.template {
            vault.apply_starter_template(&space_id, starter_template(template))?;
        }
        at(Stage::Template)?;
        apply_people_and_sharing(vault, &space_id, kind, answers)?;
        at(Stage::People)
    };
    let vault = make_vault(state, fill, &|step| at(Stage::Vault(step)))?;
    entry.vault_made();
    Ok(Some(vault))
}

/// Saves who may do what, only from the steps of the chosen setup: answers given before
/// going back and choosing another one are dropped.
///
/// An error here undoes the whole vault, so nothing may leave the device from here.
fn apply_people_and_sharing(
    vault: &VaultManager,
    space_id: &str,
    kind: ChannelKind,
    answers: &Answers,
) -> Result<(), SettingsError> {
    match kind {
        ChannelKind::JustMe => {}
        ChannelKind::Team => {
            if let Some(row) = answers.team_role {
                vault.set_space_default_role(space_id, team_role(row)?)?;
            }
            let permissions = TeamPermissions {
                invite_members: answers.members_can_invite_to_team,
                create_channels: answers.members_can_create_channels,
                share_outside: answers.members_can_share_outside,
            };
            vault.set_space_team_permissions(space_id, permissions)?;
        }
        ChannelKind::FriendsAndFamily => {
            // Saved only: Central can't send mail.
            vault.save_pending_invites(space_id, &answers.invites)?;
        }
        ChannelKind::Community => {
            let settings = CommunitySettings {
                community_type: answers
                    .community_type
                    .map(community_type)
                    .unwrap_or_default(),
                invite_link: answers.invite_link,
                approve_new_members: answers.approve_new_members,
                members_can_invite: answers.members_can_invite,
            };
            vault.set_space_community_settings(space_id, settings)?;
        }
    }
    Ok(())
}

/// Role of a row on "Team roles". Spelled out, so a new order in `db-core` can't give
/// people other rights than the row they were shown.
fn team_role(row: usize) -> Result<SpaceRole, SettingsError> {
    Ok(match row {
        0 => SpaceRole::Admin,
        1 => SpaceRole::Editor,
        2 => SpaceRole::Member,
        3 => SpaceRole::Viewer,
        4 => SpaceRole::Guest,
        _ => return Err(message("Choose a team role.")),
    })
}

fn community_type(kind: CommunityType) -> SpaceCommunityType {
    match kind {
        CommunityType::Public => SpaceCommunityType::Public,
        CommunityType::Private => SpaceCommunityType::Private,
        CommunityType::InviteOnly => SpaceCommunityType::InviteOnly,
    }
}

fn message(text: &str) -> SettingsError {
    SettingsError::Message(text.into())
}

fn channel_type(kind: ChannelKind) -> ChannelType {
    match kind {
        ChannelKind::Team => ChannelType::Team,
        ChannelKind::FriendsAndFamily => ChannelType::FriendsAndFamily,
        ChannelKind::Community => ChannelType::Community,
        ChannelKind::JustMe => ChannelType::JustMe,
    }
}

fn team_size(size: TeamSize) -> SpaceTeamSize {
    match size {
        TeamSize::UpTo5 => SpaceTeamSize::UpTo5,
        TeamSize::UpTo20 => SpaceTeamSize::UpTo20,
        TeamSize::UpTo100 => SpaceTeamSize::UpTo100,
        TeamSize::Over100 => SpaceTeamSize::Over100,
    }
}

fn starter_template(template: Template) -> StarterTemplate {
    match template {
        Template::Blank => StarterTemplate::Blank,
        Template::Projects => StarterTemplate::Projects,
        Template::Wiki => StarterTemplate::Wiki,
        Template::Journal => StarterTemplate::Journal,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::fs;
    use std::path::{Path, PathBuf};

    use db_core::key_choice::open_secret_store;
    use db_core::vault_creation::{is_unfinished_vault, UNFINISHED_VAULT_FILE};
    use vault_keys::{
        default_host_state_dir, derive_account, vault_key_entry_name, Phrase, SealedFileStore,
        SecretStore, ACCOUNT_PHRASE_SECRET_NAME,
    };

    use super::*;
    use crate::settings::vault_exists;

    /// Tests keep the vault key in a file: `vault-keys` uses the real store only after
    /// `use_real_profile`, which only the app calls.
    fn home() -> (tempfile::TempDir, PathBuf) {
        assert!(!vault_keys::real_profile_in_use());
        let root = tempfile::tempdir().unwrap();
        let default_dir = root.path().join("home").join("vault");
        (root, default_dir)
    }

    /// Answers every step and stops on "Save your key", with the key shown on its own step.
    fn at_save_key(
        kind: ChannelKind,
        default_dir: &Path,
        location: &Path,
    ) -> (SettingsState, VaultEntry) {
        let mut state = SettingsState::at_saved_location(default_dir).unwrap();
        let mut entry = VaultEntry::new();
        entry.start_new();
        entry.answers = Answers {
            channel: Some(kind),
            team_size: Some(TeamSize::UpTo20),
            team_role: Some(0),
            group_name: "Cousins".into(),
            community_type: Some(CommunityType::Private),
            template: Some(Template::Wiki),
            your_name: "Ada".into(),
            vault_name: "Field notes".into(),
            location: Some(location.to_path_buf()),
            ..Answers::default()
        };
        while entry.step() != Step::SaveKey {
            if entry.step() == Step::ChooseLocation {
                let path = location.to_path_buf();
                let choose = SettingsIntent::ChooseVaultFolder { path };
                apply_settings_intent(None, &mut state, &choose).unwrap();
            }
            if entry.step() == Step::VaultKey {
                show_key(&mut state);
            }
            assert!(entry.advance());
        }
        (state, entry)
    }

    fn show_key(state: &mut SettingsState) {
        let show = SettingsIntent::CreateVault { phrase_ack: false };
        assert!(apply_settings_intent(None, state, &show).unwrap().is_none());
        assert!(state.pending_phrase.is_some());
    }

    /// Every file and folder under `root`, with file contents.
    fn tree(root: &Path) -> BTreeMap<PathBuf, Option<Vec<u8>>> {
        let mut out = BTreeMap::new();
        for entry in fs::read_dir(root).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                out.extend(tree(&path));
                out.insert(path, None);
            } else {
                out.insert(path.clone(), Some(fs::read(&path).unwrap()));
            }
        }
        out
    }

    /// Names only: contents can hold secrets.
    #[track_caller]
    fn assert_unchanged(root: &Path, before: &BTreeMap<PathBuf, Option<Vec<u8>>>, when: &str) {
        let now = tree(root);
        let mut names: Vec<_> = now.keys().chain(before.keys()).collect();
        names.retain(|name| now.get(*name) != before.get(*name));
        assert!(names.is_empty(), "{when}: {names:?}");
    }

    fn all_stages() -> Vec<Stage> {
        let mut stages: Vec<Stage> = CreateStep::ALL.into_iter().map(Stage::Vault).collect();
        stages.extend([
            Stage::Names,
            Stage::DailyNotes,
            Stage::Channel,
            Stage::ChannelType,
            Stage::TeamSize,
            Stage::Template,
            Stage::People,
        ]);
        stages
    }

    fn fail_at(stage: Stage) -> impl Fn(Stage) -> Result<(), SettingsError> {
        move |now| match now == stage {
            true => Err(message("stopped by the test")),
            false => Ok(()),
        }
    }

    /// The key file itself, with every vault's entry.
    fn key_file(vault_dir: &Path) -> SealedFileStore {
        let path = default_host_state_dir(vault_dir).join("vault-key.secrets");
        SealedFileStore::open(path, "central-vault-key-file-v1").unwrap()
    }

    fn own_entry(phrase: &Phrase) -> String {
        let account = derive_account(phrase).signing.verifying_key().to_bytes();
        let hex: String = account.iter().map(|byte| format!("{byte:02x}")).collect();
        vault_key_entry_name(Some(&hex))
    }

    fn holds(store: &SealedFileStore, entry: &str, phrase: &Phrase) -> bool {
        store.get(entry).unwrap().as_deref() == Some(phrase.words().as_bytes())
    }

    fn made(kind: ChannelKind, change: impl Fn(&mut Answers)) -> (tempfile::TempDir, VaultManager) {
        let (root, default_dir) = home();
        let (mut state, mut entry) = at_save_key(kind, &default_dir, &default_dir);
        change(&mut entry.answers);
        let vault = create_vault_from_answers(&mut state, &mut entry).unwrap();
        (root, vault.expect("vault"))
    }

    fn channel_id(vault: &VaultManager) -> String {
        let mut spaces = vault.list_spaces().unwrap();
        spaces.retain(|s| s.space_id != PERSONAL_SPACE_ID);
        spaces
            .pop()
            .map_or(PERSONAL_SPACE_ID.into(), |s| s.space_id)
    }

    #[test]
    fn cntrl_f_270_team_role_and_permissions_are_saved() {
        let rows = [
            (Some(0), Some(SpaceRole::Admin)),
            (Some(1), Some(SpaceRole::Editor)),
            (Some(2), Some(SpaceRole::Member)),
            (Some(3), Some(SpaceRole::Viewer)),
            (Some(4), Some(SpaceRole::Guest)),
            (None, None),
        ];
        for (row, role) in rows {
            let (_root, vault) = made(ChannelKind::Team, |answers| {
                answers.team_role = row;
                answers.members_can_invite_to_team = false;
                answers.members_can_share_outside = true;
                // From another setup, so not used.
                answers.invites = vec!["bo@example.com".into()];
            });
            let id = channel_id(&vault);
            assert_eq!(vault.space_default_role(&id).unwrap(), role);
            let permissions = TeamPermissions {
                invite_members: false,
                create_channels: true,
                share_outside: true,
            };
            assert_eq!(vault.space_team_permissions(&id).unwrap(), permissions);
            assert!(vault.pending_invites(&id).unwrap().is_empty());
        }
        assert!(team_role(5).is_err());
    }

    #[test]
    fn cntrl_f_270_invites_and_community_settings_are_saved() {
        let (_root, vault) = made(ChannelKind::FriendsAndFamily, |answers| {
            answers.invites = vec![" bo@example.com ".into(), "".into()];
        });
        let id = channel_id(&vault);
        let invites = vault.pending_invites(&id).unwrap();
        assert_eq!(invites.len(), 1);
        assert_eq!(invites[0].email, "bo@example.com");
        assert_eq!(vault.space_default_role(&id).unwrap(), None);

        for (kind, saved) in [
            (CommunityType::Public, SpaceCommunityType::Public),
            (CommunityType::Private, SpaceCommunityType::Private),
            (CommunityType::InviteOnly, SpaceCommunityType::InviteOnly),
        ] {
            let (_root, vault) = made(ChannelKind::Community, |answers| {
                answers.community_type = Some(kind);
                answers.approve_new_members = false;
                answers.members_can_invite = true;
            });
            let settings = CommunitySettings {
                community_type: saved,
                invite_link: true,
                approve_new_members: false,
                members_can_invite: true,
            };
            let id = channel_id(&vault);
            assert_eq!(vault.space_community_settings(&id).unwrap(), settings);
            assert_eq!(vault.space_default_role(&id).unwrap(), None);
        }
    }

    #[test]
    fn cntrl_f_270_just_me_saves_no_sharing_answers() {
        let (_root, vault) = made(ChannelKind::JustMe, |answers| {
            answers.invites = vec!["bo@example.com".into()];
        });
        let id = channel_id(&vault);
        assert_eq!(id, PERSONAL_SPACE_ID);
        assert_eq!(vault.space_default_role(&id).unwrap(), None);
        assert_eq!(
            vault.space_team_permissions(&id).unwrap(),
            TeamPermissions::default()
        );
        assert!(vault.pending_invites(&id).unwrap().is_empty());
        let settings = vault.space_community_settings(&id).unwrap();
        assert_eq!(settings, CommunitySettings::default());
    }

    #[test]
    fn cntrl_f_270_a_bad_invite_address_makes_no_vault() {
        let (root, default_dir) = home();
        let kind = ChannelKind::FriendsAndFamily;
        let (mut state, mut entry) = at_save_key(kind, &default_dir, &default_dir);
        entry.answers.invites = vec!["not an address".into()];
        let failed = create_vault_from_answers(&mut state, &mut entry);
        let err = failed.err().expect("refused").to_string();
        assert!(err.contains("not an address"), "{err}");
        assert!(tree(root.path()).is_empty());
    }

    #[test]
    fn cntrl_f_270_all_four_setups_make_the_vault_from_the_answers() {
        for (kind, channel, name) in [
            (ChannelKind::JustMe, ChannelType::JustMe, "Field notes"),
            (ChannelKind::Team, ChannelType::Team, "Team"),
            (
                ChannelKind::FriendsAndFamily,
                ChannelType::FriendsAndFamily,
                "Cousins",
            ),
            (ChannelKind::Community, ChannelType::Community, "Community"),
        ] {
            let (root, default_dir) = home();
            let folder = root.path().join("chosen");
            let (mut state, mut entry) = at_save_key(kind, &default_dir, &folder);
            let words = state.pending_phrase.clone().unwrap();
            let vault = create_vault_from_answers(&mut state, &mut entry)
                .unwrap()
                .expect("vault");
            assert_eq!(entry.step(), Step::VaultReady);
            assert!(!entry.back(), "the vault is made");
            assert_eq!(state.pending_phrase, None);
            assert_eq!(state.last_error, "");
            drop(vault);

            // After a restart, at the saved place and with the saved key.
            let state = SettingsState::at_saved_location(&default_dir).unwrap();
            assert_eq!(state.data_dir, folder);
            let vault = VaultManager::init_or_load(&folder).unwrap();
            assert_eq!(vault.recovery_phrase_words().unwrap(), words);
            assert_eq!(vault.vault_name().unwrap().unwrap(), "Field notes");
            assert_eq!(vault.owner_profile().unwrap().display_name, "Ada");
            let just_me = kind == ChannelKind::JustMe;
            assert_eq!(vault.daily_notes_enabled().unwrap(), just_me);
            let spaces = vault.list_spaces().unwrap();
            assert_eq!(spaces.len(), if just_me { 1 } else { 2 });
            let space = spaces.iter().find(|s| s.name == name).unwrap();
            let id = &space.space_id;
            assert_eq!(vault.space_channel_type(id).unwrap(), Some(channel));
            let size = (kind == ChannelKind::Team).then_some(SpaceTeamSize::UpTo20);
            assert_eq!(vault.space_team_size(id).unwrap(), size);
            let home = vault.get_object(&format!("starter-{id}-wiki-home"));
            assert_eq!(home.unwrap().unwrap().title(), "Wiki home");
        }
    }

    #[test]
    fn cntrl_f_270_skipped_and_switched_off_answers() {
        let (_root, default_dir) = home();
        let (mut state, mut entry) = at_save_key(ChannelKind::JustMe, &default_dir, &default_dir);
        entry.answers.daily_notes = false;
        entry.answers.save_key = false;
        entry.answers.your_name = " ".into();
        let made = create_vault_from_answers(&mut state, &mut entry).unwrap();
        let vault = made.expect("vault");
        assert!(!vault.daily_notes_enabled().unwrap());
        assert_eq!(vault.owner_profile().unwrap().display_name, "");
        assert!(!vault.vault_key_saved());
        drop(vault);
        assert!(matches!(
            VaultManager::init_or_load(&default_dir),
            Err(db_core::VaultError::MissingVaultKey)
        ));

        let (_root, default_dir) = home();
        let (mut state, mut entry) = at_save_key(ChannelKind::Team, &default_dir, &default_dir);
        entry.answers.team_size = None;
        entry.answers.template = None;
        let made = create_vault_from_answers(&mut state, &mut entry).unwrap();
        let vault = made.expect("vault");
        let spaces = vault.list_spaces().unwrap();
        let team = spaces.iter().find(|s| s.name == "Team").unwrap();
        assert_eq!(vault.space_team_size(&team.space_id).unwrap(), None);
    }

    #[test]
    fn cntrl_f_270_a_failure_at_any_stage_leaves_nothing_and_can_be_retried() {
        for (index, stage) in all_stages().into_iter().enumerate() {
            let (root, default_dir) = home();
            let folder = root.path().join("chosen");
            // Every other time the person made the folder, so it has to stay.
            if index % 2 == 0 {
                fs::create_dir(&folder).unwrap();
            }
            let before = tree(root.path());
            let (mut state, mut entry) = at_save_key(ChannelKind::Team, &default_dir, &folder);
            let words = state.pending_phrase.clone();
            let failed = create_with(&mut state, &mut entry, &fail_at(stage));
            let err = failed.err().expect("stopped").to_string();
            assert_eq!(err, "stopped by the test", "{stage:?}");
            assert_unchanged(root.path(), &before, &format!("{stage:?}"));
            assert!(!state.vault_ready);
            assert_eq!(entry.step(), Step::SaveKey);
            assert!(
                state.pending_phrase == words,
                "the key that was shown stays"
            );

            let made = create_vault_from_answers(&mut state, &mut entry).unwrap();
            let vault = made.expect("vault");
            assert!(Some(vault.recovery_phrase_words().unwrap()) == words);
            assert_eq!(vault.list_spaces().unwrap().len(), 2);
        }
    }

    /// Another vault's key (#624), and one an older version saved under the shared name.
    #[test]
    fn cntrl_f_270_other_vaults_keys_are_left_alone() {
        let (root, default_dir) = home();
        let folder = root.path().join("chosen");
        let store = open_secret_store(&folder, None).unwrap();
        store.put("central.app.pin.salt", b"pin").unwrap();
        drop(store);
        let (other, old) = (Phrase::generate(), Phrase::generate());
        let others_are_there = || {
            let keys = key_file(&folder);
            holds(&keys, &own_entry(&other), &other)
                && holds(&keys, ACCOUNT_PHRASE_SECRET_NAME, &old)
        };
        let keys = key_file(&folder);
        keys.put(&own_entry(&other), other.words().as_bytes())
            .unwrap();
        keys.put(ACCOUNT_PHRASE_SECRET_NAME, old.words().as_bytes())
            .unwrap();
        drop(keys);
        let before = tree(root.path());
        for step in CreateStep::ALL {
            let (mut state, _) = at_save_key(ChannelKind::JustMe, &default_dir, &default_dir);
            // The folder check would refuse these leftover keys, so go below it.
            state.data_dir = folder.clone();
            let stop = fail_at(Stage::Vault(step));
            let failed = make_vault(&mut state, |_| Ok(()), &|now| stop(Stage::Vault(now)));
            assert!(failed.is_err());
            assert_unchanged(root.path(), &before, &format!("{step:?}"));
            assert!(others_are_there(), "{step:?}");
        }

        let (mut state, _) = at_save_key(ChannelKind::JustMe, &default_dir, &default_dir);
        state.data_dir = folder.clone();
        let new = Phrase::parse(state.pending_phrase.as_ref().unwrap()).unwrap();
        drop(make_vault(&mut state, |_| Ok(()), &|_| Ok(())).unwrap());
        assert!(others_are_there());
        assert!(holds(&key_file(&folder), &own_entry(&new), &new));
        VaultManager::init_or_load(&folder).unwrap();
    }

    #[test]
    fn cntrl_f_270_pressing_twice_makes_one_vault() {
        let (root, default_dir) = home();
        let folder = root.path().join("chosen");
        let (mut state, mut entry) = at_save_key(ChannelKind::Team, &default_dir, &folder);
        let first = create_vault_from_answers(&mut state, &mut entry).unwrap();
        assert!(first.is_some());
        let second = create_vault_from_answers(&mut state, &mut entry).unwrap();
        assert!(second.is_none());
        assert_eq!(first.unwrap().list_spaces().unwrap().len(), 2);
        assert!(!default_dir.exists());
    }

    /// Two windows, each with its own key, pressing at the same moment.
    #[test]
    fn cntrl_f_270_two_at_once_make_one_vault() {
        let (root, default_dir) = home();
        let folder = root.path().join("chosen");
        let runs: Vec<_> = (0..2)
            .map(|_| at_save_key(ChannelKind::Team, &default_dir, &folder))
            .collect();
        let keys: Vec<_> = runs.iter().map(|(s, _)| s.pending_phrase.clone()).collect();
        let start = std::sync::Barrier::new(2);
        let made: Vec<bool> = std::thread::scope(|scope| {
            let threads: Vec<_> = runs
                .into_iter()
                .map(|(mut state, mut entry)| {
                    let start = &start;
                    scope.spawn(move || {
                        start.wait();
                        matches!(
                            create_vault_from_answers(&mut state, &mut entry),
                            Ok(Some(_))
                        )
                    })
                })
                .collect();
            threads.into_iter().map(|t| t.join().unwrap()).collect()
        });
        assert_eq!(made.iter().filter(|made| **made).count(), 1);
        let vault = VaultManager::init_or_load(&folder).unwrap();
        let winner = made.iter().position(|made| *made).unwrap();
        assert!(Some(vault.recovery_phrase_words().unwrap()) == keys[winner]);
    }

    #[test]
    fn cntrl_f_270_an_existing_vault_is_never_overwritten() {
        let (root, default_dir) = home();
        let folder = root.path().join("chosen");
        let (mut state, mut entry) = at_save_key(ChannelKind::Team, &default_dir, &folder);
        // Someone else's vault lands in the folder after it was chosen.
        drop(VaultManager::init_or_load(&folder).unwrap());
        let before = tree(root.path());
        assert!(create_vault_from_answers(&mut state, &mut entry).is_err());
        assert_unchanged(root.path(), &before, "refused");
        assert_eq!(entry.step(), Step::SaveKey);

        // The default folder skips the folder check, so creation itself must refuse. An old
        // vault may have no database yet.
        for old in ["vault.sqlite", "master_identity.json"] {
            let (root, default_dir) = home();
            let (mut state, mut entry) =
                at_save_key(ChannelKind::JustMe, &default_dir, &default_dir);
            fs::create_dir_all(&default_dir).unwrap();
            fs::write(default_dir.join(old), b"old").unwrap();
            let before = tree(root.path());
            let refused = create_vault_from_answers(&mut state, &mut entry);
            let err = refused.err().expect("refused").to_string();
            assert!(err.contains("already a vault"), "{err}");
            assert_unchanged(root.path(), &before, "refused");
        }
    }

    #[test]
    fn cntrl_f_270_other_files_in_the_folder_are_kept() {
        let (_root, default_dir) = home();
        fs::create_dir_all(&default_dir).unwrap();
        fs::write(default_dir.join("mine.txt"), b"mine").unwrap();
        let (mut state, mut entry) = at_save_key(ChannelKind::Team, &default_dir, &default_dir);
        let at = |stage| {
            if stage == Stage::Template {
                fs::write(default_dir.join("later.txt"), b"later").unwrap();
                return Err(message("stopped by the test"));
            }
            Ok(())
        };
        assert!(create_with(&mut state, &mut entry, &at).is_err());
        let left: Vec<_> = tree(&default_dir).into_keys().collect();
        let names = ["later.txt", "mine.txt"].map(|name| default_dir.join(name));
        assert_eq!(left, names);
        let made = create_vault_from_answers(&mut state, &mut entry).unwrap();
        assert!(made.is_some());
    }

    /// What a power cut leaves: the marker is still there.
    #[test]
    fn cntrl_f_270_an_interrupted_vault_never_opens() {
        let (root, default_dir) = home();
        drop(VaultManager::init_or_load(&default_dir).unwrap());
        fs::write(default_dir.join(UNFINISHED_VAULT_FILE), b"").unwrap();
        assert!(is_unfinished_vault(&default_dir));
        assert!(!vault_exists(&default_dir));
        assert!(VaultManager::init_or_load(&default_dir).is_err());

        let before = tree(root.path());
        let mut state = SettingsState::at_saved_location(&default_dir).unwrap();
        let path = default_dir.clone();
        let choose = SettingsIntent::ChooseVaultFolder { path };
        let refused = apply_settings_intent(None, &mut state, &choose);
        let err = refused.err().expect("refused").to_string();
        assert!(err.contains("Choose a different folder"), "{err}");
        assert_unchanged(root.path(), &before, "refused");

        // A different folder works.
        let folder = root.path().join("chosen");
        let (mut state, mut entry) = at_save_key(ChannelKind::JustMe, &default_dir, &folder);
        let made = create_vault_from_answers(&mut state, &mut entry).unwrap();
        assert!(made.is_some());
    }

    #[test]
    fn cntrl_f_270_the_key_must_be_shown_first() {
        let (root, default_dir) = home();
        let (mut state, mut entry) = at_save_key(ChannelKind::JustMe, &default_dir, &default_dir);
        state.pending_phrase = None;
        assert!(create_vault_from_answers(&mut state, &mut entry).is_err());
        show_key(&mut state);
        entry.back();
        assert_eq!(entry.step(), Step::VaultKey);
        assert!(create_vault_from_answers(&mut state, &mut entry).is_err());
        assert!(tree(root.path()).is_empty());
    }
}
