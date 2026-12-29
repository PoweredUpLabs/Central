//! Setup answers saved on a Space (CNTRL-F-271, CNTRL-F-275).

use db_core::{ChannelType, TeamSize, VaultError, VaultManager, ACCOUNT_SPACE_ID};
use tempfile::tempdir;
use vault_keys::{MemoryStore, Phrase};

const PERSONAL: &str = "space-personal-vault";

fn open(dir: &tempfile::TempDir, phrase: &Phrase) -> VaultManager {
    VaultManager::init_with_phrase(dir.path(), phrase, &MemoryStore::new()).unwrap()
}

/// Sends everything in the account space, as a sync between two devices does.
fn sync_account(from: &VaultManager, to: &VaultManager) {
    for (id, _) in from.space_digest(ACCOUNT_SPACE_ID, 0, 1000).unwrap() {
        let have = to.object_heads(&id).unwrap();
        let envelopes = from.export_envelopes(ACCOUNT_SPACE_ID, &id, &have).unwrap();
        let report = to.import_envelopes(&envelopes).unwrap();
        assert!(report.rejected.is_empty(), "{:?}", report.rejected);
    }
    to.refresh_space_keys_from_account().unwrap();
}

#[test]
fn cntrl_f_271_every_channel_type_saves_and_survives_a_restart() {
    let dir = tempdir().unwrap();
    let phrase = Phrase::generate();
    let vault = open(&dir, &phrase);
    for channel_type in ChannelType::ALL {
        vault
            .set_space_channel_type(PERSONAL, channel_type)
            .unwrap();
        assert_eq!(
            vault.space_channel_type(PERSONAL).unwrap(),
            Some(channel_type)
        );
    }
    drop(vault);

    let vault = open(&dir, &phrase);
    assert_eq!(
        vault.space_channel_type(PERSONAL).unwrap(),
        Some(ChannelType::Community)
    );
}

#[test]
fn cntrl_f_271_channel_type_syncs_both_ways() {
    let (dir_a, dir_b) = (tempdir().unwrap(), tempdir().unwrap());
    let phrase = Phrase::generate();
    let (a, b) = (open(&dir_a, &phrase), open(&dir_b, &phrase));
    let team = a.create_space("Work", false).unwrap().space_id;
    a.set_space_channel_type(PERSONAL, ChannelType::JustMe)
        .unwrap();
    a.set_space_channel_type(&team, ChannelType::Team).unwrap();

    sync_account(&a, &b);
    sync_account(&b, &a);
    for vault in [&a, &b] {
        assert_eq!(
            vault.space_channel_type(PERSONAL).unwrap(),
            Some(ChannelType::JustMe)
        );
        assert_eq!(
            vault.space_channel_type(&team).unwrap(),
            Some(ChannelType::Team)
        );
    }

    b.set_space_channel_type(&team, ChannelType::Community)
        .unwrap();
    sync_account(&b, &a);
    assert_eq!(
        a.space_channel_type(&team).unwrap(),
        Some(ChannelType::Community)
    );
}

#[test]
fn cntrl_f_271_space_without_a_type_still_works() {
    let dir = tempdir().unwrap();
    let vault = open(&dir, &Phrase::generate());
    let space = vault.create_space("Old", true).unwrap().space_id;
    assert_eq!(vault.space_channel_type(&space).unwrap(), None);
    assert!(vault
        .list_spaces()
        .unwrap()
        .iter()
        .any(|s| s.space_id == space));
}

#[test]
fn cntrl_f_271_unknown_space_is_refused() {
    let dir = tempdir().unwrap();
    let vault = open(&dir, &Phrase::generate());
    let result = vault.set_space_channel_type("space-missing", ChannelType::Team);
    assert!(matches!(result, Err(VaultError::SpaceNotFound(_))));
}

#[test]
fn cntrl_f_271_stored_strings_are_stable() {
    let stored = ChannelType::ALL.map(ChannelType::as_str);
    assert_eq!(
        stored,
        ["just_me", "team", "friends_and_family", "community"]
    );
    assert_eq!(
        ChannelType::ALL.map(|t| ChannelType::parse(t.as_str())),
        ChannelType::ALL.map(Some)
    );
    assert_eq!(ChannelType::parse("something-newer"), None);
}

#[test]
fn cntrl_f_275_every_team_size_saves_and_survives_a_restart() {
    let dir = tempdir().unwrap();
    let phrase = Phrase::generate();
    let vault = open(&dir, &phrase);
    vault
        .set_space_channel_type(PERSONAL, ChannelType::Team)
        .unwrap();
    for size in TeamSize::ALL {
        vault.set_space_team_size(PERSONAL, Some(size)).unwrap();
        assert_eq!(vault.space_team_size(PERSONAL).unwrap(), Some(size));
    }
    drop(vault);

    let vault = open(&dir, &phrase);
    assert_eq!(
        vault.space_team_size(PERSONAL).unwrap(),
        Some(TeamSize::Over100)
    );
    assert_eq!(
        vault.space_channel_type(PERSONAL).unwrap(),
        Some(ChannelType::Team)
    );
}

#[test]
fn cntrl_f_275_team_size_can_be_skipped() {
    let dir = tempdir().unwrap();
    let vault = open(&dir, &Phrase::generate());
    assert_eq!(vault.space_team_size(PERSONAL).unwrap(), None);

    vault
        .set_space_team_size(PERSONAL, Some(TeamSize::UpTo5))
        .unwrap();
    vault.set_space_team_size(PERSONAL, None).unwrap();
    assert_eq!(vault.space_team_size(PERSONAL).unwrap(), None);
}

#[test]
fn cntrl_f_275_stored_strings_are_stable() {
    assert_eq!(
        TeamSize::ALL.map(TeamSize::as_str),
        ["2-5", "6-20", "21-100", "100+"]
    );
}
