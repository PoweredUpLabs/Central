//! CNTRL-F-273: the daily notes setting.

use db_core::{ObjectType, QueryCapability, VaultManager};

const SPACE: &str = "space-personal-vault";

fn page_count(vault: &VaultManager) -> usize {
    vault
        .query_objects(
            SPACE,
            Some(&ObjectType::Page),
            &[],
            Some(&QueryCapability::owner()),
        )
        .unwrap()
        .len()
}

#[test]
fn cntrl_f_273_setting_survives_restart() {
    let dir = tempfile::tempdir().unwrap();
    for enabled in [true, false] {
        let vault = VaultManager::init_or_load(dir.path()).unwrap();
        vault.set_daily_notes_enabled(enabled).unwrap();
        drop(vault);
        let vault = VaultManager::init_or_load(dir.path()).unwrap();
        assert_eq!(vault.daily_notes_enabled().unwrap(), enabled);
    }
}

#[test]
fn cntrl_f_273_never_saved_makes_no_note() {
    let dir = tempfile::tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let before = page_count(&vault);
    assert!(!vault.daily_notes_enabled().unwrap());
    assert!(vault.open_daily_note_if_enabled(SPACE).unwrap().is_none());
    assert_eq!(page_count(&vault), before);
}

#[test]
fn cntrl_f_273_off_makes_no_note_but_user_can_open_today() {
    let dir = tempfile::tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let before = page_count(&vault);
    vault.set_daily_notes_enabled(false).unwrap();
    assert!(vault.open_daily_note_if_enabled(SPACE).unwrap().is_none());
    assert_eq!(page_count(&vault), before);
    assert!(vault.open_today_journal(SPACE).unwrap().created);
    assert_eq!(page_count(&vault), before + 1);
}

#[test]
fn cntrl_f_273_on_makes_one_note_a_day() {
    let dir = tempfile::tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    vault.set_daily_notes_enabled(true).unwrap();
    let open = || vault.open_daily_note_if_enabled(SPACE).unwrap().unwrap();
    let first = open();
    let second = open();
    assert!(first.created);
    assert!(!second.created);
    assert_eq!(first.object_id, second.object_id);
}

#[test]
fn cntrl_f_273_same_day_restart_finds_the_same_note() {
    let dir = tempfile::tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    vault.set_daily_notes_enabled(true).unwrap();
    let first = vault.open_daily_note_if_enabled(SPACE).unwrap().unwrap();
    drop(vault);
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let again = vault.open_daily_note_if_enabled(SPACE).unwrap().unwrap();
    assert!(!again.created);
    assert_eq!(again.object_id, first.object_id);
}
