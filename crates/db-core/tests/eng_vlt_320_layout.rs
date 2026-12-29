//! Type layout properties set by the Layout widget (#204): header alignment,
//! full width and properties view are stored on the type object and survive
//! reopening the vault. The Description switch has its own test (#198,
//! `eng_vlt_320_note_header.rs`).

use db_core::model::type_key_of;
use db_core::schema_tier::TypeLayoutSettings;
use db_core::{HeaderPosition, ObjectLayout, PropertiesViewMode, VaultManager};
use tempfile::{tempdir, TempDir};

const SPACE: &str = "space-personal-vault";

/// A fresh vault with one User type, "Recipe".
fn vault_with_recipe() -> (TempDir, String) {
    let dir = tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let recipe = vault
        .create_type_object(
            SPACE,
            "cookbook",
            "Cookbook",
            "Cookbooks",
            ObjectLayout::Basic,
        )
        .unwrap();
    assert_eq!(type_key_of(&recipe).as_deref(), Some("cookbook"));
    (dir, recipe.id)
}

/// Save `change` over the type's current settings, close the vault, open it again
/// and return what the type reads back.
fn save_and_reopen(
    dir: &TempDir,
    type_id: &str,
    change: impl FnOnce(&mut TypeLayoutSettings),
) -> TypeLayoutSettings {
    {
        let vault = VaultManager::init_or_load(dir.path()).unwrap();
        let mut next = vault.type_layout_settings(type_id).unwrap();
        change(&mut next);
        vault.set_type_layout_settings(type_id, &next).unwrap();
    }
    let reopened = VaultManager::init_or_load(dir.path()).unwrap();
    reopened.type_layout_settings(type_id).unwrap()
}

/// Dewey: `ENG.VLT.320.231.COR`
#[test]
fn eng_vlt_320_231_header_alignment_property() {
    let (dir, recipe) = vault_with_recipe();
    {
        let vault = VaultManager::init_or_load(dir.path()).unwrap();
        assert_eq!(
            vault.type_layout_settings(&recipe).unwrap().header_position,
            HeaderPosition::Left,
            "a new type opens with the header on the left"
        );
    }
    for position in [
        HeaderPosition::Right,
        HeaderPosition::Center,
        HeaderPosition::Left,
    ] {
        let read = save_and_reopen(&dir, &recipe, |s| s.header_position = position.clone());
        assert_eq!(read.header_position, position);
    }
}

/// Dewey: `ENG.VLT.320.287.COR`
#[test]
fn eng_vlt_320_287_full_width_property() {
    let (dir, recipe) = vault_with_recipe();
    let on = save_and_reopen(&dir, &recipe, |s| s.full_width = true);
    assert!(on.full_width);
    let off = save_and_reopen(&dir, &recipe, |s| s.full_width = false);
    assert!(!off.full_width);
}

/// Dewey: `ENG.VLT.320.288.COR`
#[test]
fn eng_vlt_320_288_properties_view_property() {
    let (dir, recipe) = vault_with_recipe();
    {
        let vault = VaultManager::init_or_load(dir.path()).unwrap();
        assert_eq!(
            vault.type_layout_settings(&recipe).unwrap().properties_view,
            PropertiesViewMode::Line
        );
    }
    let list = save_and_reopen(&dir, &recipe, |s| {
        s.properties_view = PropertiesViewMode::List
    });
    assert_eq!(list.properties_view, PropertiesViewMode::List);
    let line = save_and_reopen(&dir, &recipe, |s| {
        s.properties_view = PropertiesViewMode::Line
    });
    assert_eq!(line.properties_view, PropertiesViewMode::Line);
}
