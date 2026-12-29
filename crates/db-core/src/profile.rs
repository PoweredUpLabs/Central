//! Profiles (`ENG.VLT.310.109.COR`): the owner's own card (display name and
//! picture, `SHL.SET.220.204.DSK`), Accounts, merging duplicates and Contacts.
//!
//! The owner's card is one Profile object in the Personal Space, made on the first
//! save. The picture's bytes are sealed in the vault's file store like any other file.
//!
//! **Account** (`ENG.VLT.320.133.COR`) is the signed-in identity behind a Profile.
//! Central sets it and nobody can edit it. It grants nothing by itself: who is
//! in a Space still comes from the member list.

use crate::model::file_object::{get_cas_bytes_open, put_cas_bytes_sealed};
use crate::model::view::{Condition, FilterTree, FilterValue};
use crate::query_collection::QuerySource;
use crate::types::{Blake3Hash, ObjectDoc, ObjectType, PropertyValue, QueryCapability};
use crate::vault::{VaultError, VaultManager};

pub const PROFILE_OBJECT_ID: &str = "profile-self";
pub const PROFILE_PICTURE_KEY: &str = "picture";
/// The read-only Account property on a Profile.
pub const ACCOUNT_KEY: &str = "account";
/// Longest display name or vault name.
pub const MAX_NAME_CHARS: usize = 100;
pub const MAX_PROFILE_PICTURE_BYTES: usize = 5 * 1024 * 1024;

const PROFILE_SPACE_ID: &str = "space-personal-vault";

/// What the owner saved. Empty or `None` means not set.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OwnerProfile {
    pub display_name: String,
    pub picture: Option<Blake3Hash>,
}

/// What a Profile with an Account is in a Space. The finer role (Admin, Editor,
/// Viewer, Guest) stays on the member record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpaceStanding {
    Owner,
    Member,
}

/// The Account on a Profile, if one is linked.
pub fn profile_account(doc: &ObjectDoc) -> Option<&str> {
    if doc.object_type != ObjectType::Profile {
        return None;
    }
    let value = doc.public_properties.get(ACCOUNT_KEY)?.as_text()?;
    (!value.is_empty()).then_some(value)
}

/// A display name or vault name as it will be saved, or why it can't be.
pub fn check_name(name: &str) -> Result<&str, VaultError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(VaultError::InvalidInput("Enter a name.".into()));
    }
    if name.chars().count() > MAX_NAME_CHARS || name.chars().any(char::is_control) {
        return Err(VaultError::InvalidInput(format!(
            "Use a name of up to {MAX_NAME_CHARS} characters on one line."
        )));
    }
    Ok(name)
}

/// Accepts PNG, JPEG and WebP by content, not by file name.
pub fn check_profile_picture(bytes: &[u8]) -> Result<(), VaultError> {
    if bytes.len() > MAX_PROFILE_PICTURE_BYTES {
        return Err(VaultError::InvalidInput(
            "Choose a picture of 5 MB or less.".into(),
        ));
    }
    let known = bytes.starts_with(b"\x89PNG\r\n\x1a\n")
        || bytes.starts_with(b"\xff\xd8\xff")
        || (bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP"));
    if known {
        Ok(())
    } else {
        Err(VaultError::InvalidInput(
            "Choose a PNG, JPEG or WebP picture.".into(),
        ))
    }
}

impl VaultManager {
    pub fn owner_profile(&self) -> Result<OwnerProfile, VaultError> {
        Ok(self
            .get_object(PROFILE_OBJECT_ID)?
            .map(|doc| OwnerProfile {
                display_name: saved_name(&doc),
                picture: saved_picture(&doc),
            })
            .unwrap_or_default())
    }

    pub fn set_owner_display_name(&self, name: &str) -> Result<(), VaultError> {
        let name = check_name(name)?;
        self.ensure_profile_object()?;
        self.write_profile_name(name)
    }

    pub fn set_owner_picture(&self, bytes: &[u8]) -> Result<Blake3Hash, VaultError> {
        check_profile_picture(bytes)?;
        let keys = self
            .space_keys_for(PROFILE_SPACE_ID)
            .ok_or_else(|| VaultError::InvalidInput("no keys for the Personal Space".into()))?;
        let cid = put_cas_bytes_sealed(self.data_dir(), PROFILE_SPACE_ID, &keys, bytes)
            .map_err(crate::store::crash::map_io)?;
        self.ensure_profile_object()?;
        self.set_property_value(
            PROFILE_OBJECT_ID,
            PROFILE_PICTURE_KEY,
            PropertyValue::CidAttachment(cid.clone()),
            true,
        )?;
        Ok(cid)
    }

    pub fn clear_owner_picture(&self) -> Result<(), VaultError> {
        if self.get_object(PROFILE_OBJECT_ID)?.is_some() {
            self.set_property_value(
                PROFILE_OBJECT_ID,
                PROFILE_PICTURE_KEY,
                PropertyValue::Text(String::new()),
                true,
            )?;
        }
        Ok(())
    }

    /// The picture's bytes, or `None` when none is set or it hasn't reached this device.
    pub fn owner_picture_bytes(&self) -> Result<Option<Vec<u8>>, VaultError> {
        let (Some(cid), Some(keys)) = (
            self.owner_profile()?.picture,
            self.space_keys_for(PROFILE_SPACE_ID),
        ) else {
            return Ok(None);
        };
        Ok(get_cas_bytes_open(
            self.data_dir(),
            PROFILE_SPACE_ID,
            &keys,
            &cid,
        )?)
    }

    fn ensure_profile_object(&self) -> Result<(), VaultError> {
        if self.get_object(PROFILE_OBJECT_ID)?.is_none() {
            self.create_object_with_id(
                PROFILE_OBJECT_ID,
                PROFILE_SPACE_ID,
                ObjectType::Profile,
                "",
                None,
            )?;
            // New objects get an "Untitled …" title, which isn't a name the owner chose.
            self.write_profile_name("")?;
        }
        self.link_owner_account()
    }

    /// Puts this vault's identity on the owner's card, if the card exists.
    pub(crate) fn link_owner_account(&self) -> Result<(), VaultError> {
        match self.get_object(PROFILE_OBJECT_ID)? {
            Some(doc) if profile_account(&doc) != Some(self.public_key_hex()) => {
                self.write_account(PROFILE_OBJECT_ID, self.public_key_hex())
            }
            _ => Ok(()),
        }
    }

    /// The one writer of Account: generic property writes refuse the key.
    fn write_account(&self, profile_id: &str, account: &str) -> Result<(), VaultError> {
        let value = PropertyValue::Text(account.to_string());
        self.apply_local(profile_id, |managed| {
            managed.set_property(false, ACCOUNT_KEY, value)?;
            Ok(())
        })?;
        Ok(())
    }

    fn profiles(&self, space_id: &str) -> Result<Vec<ObjectDoc>, VaultError> {
        self.query_objects(
            space_id,
            Some(&ObjectType::Profile),
            &[],
            Some(&QueryCapability::owner()),
        )
    }

    /// Makes sure a member has a Profile with their Account in the Space. The
    /// owner is left to their own card.
    pub(crate) fn ensure_member_profile(
        &self,
        space_id: &str,
        display_name: &str,
        account: &str,
    ) -> Result<(), VaultError> {
        if account == self.public_key_hex() {
            return Ok(());
        }
        // A stable id, so two devices adding the same member converge on one object.
        let id = format!("{space_id}-profile-{account}");
        if self.get_object(&id)?.is_some()
            || self
                .profiles(space_id)?
                .iter()
                .any(|doc| profile_account(doc) == Some(account))
        {
            return Ok(());
        }
        self.create_object_with_id(&id, space_id, ObjectType::Profile, display_name, None)?;
        self.write_account(&id, account)
    }

    /// Owner, Member, or `None` for a plain Profile and for someone who has left.
    pub fn profile_standing(
        &self,
        space_id: &str,
        profile_id: &str,
    ) -> Result<Option<SpaceStanding>, VaultError> {
        let Some(doc) = self.get_object(profile_id)? else {
            return Err(VaultError::ObjectNotFound(profile_id.to_string()));
        };
        // The owner's card lives in the Personal Space but stands for them everywhere.
        if doc.space_id != space_id && profile_id != PROFILE_OBJECT_ID {
            return Ok(None);
        }
        let Some(account) = profile_account(&doc) else {
            return Ok(None);
        };
        if account == self.public_key_hex() {
            return Ok(Some(SpaceStanding::Owner));
        }
        Ok(self
            .space_role(space_id, account)?
            .map(|_| SpaceStanding::Member))
    }

    /// Merges two Profiles of one Space. The one with an Account wins: its values
    /// stay and the other only fills what it left empty. With no Account on
    /// either, `first_id` wins. The other goes to the Bin, and properties that
    /// pointed at it point at the winner. Returns the winner.
    pub fn merge_profiles(&self, first_id: &str, second_id: &str) -> Result<ObjectDoc, VaultError> {
        let load = |id: &str| -> Result<ObjectDoc, VaultError> {
            self.get_object(id)?
                .ok_or_else(|| VaultError::ObjectNotFound(id.to_string()))
        };
        let (first, second) = (load(first_id)?, load(second_id)?);
        if first.id == second.id
            || first.space_id != second.space_id
            || first.object_type != ObjectType::Profile
            || second.object_type != ObjectType::Profile
        {
            return Err(VaultError::InvalidInput(
                "Choose two different Profiles in the same Space.".into(),
            ));
        }
        let second_wins = match (profile_account(&first), profile_account(&second)) {
            (Some(a), Some(b)) if a != b => {
                return Err(VaultError::InvalidInput(
                    "These Profiles belong to two different accounts.".into(),
                ));
            }
            (None, Some(_)) => true,
            // The owner's card is never the one that goes.
            _ => second.id == PROFILE_OBJECT_ID,
        };
        let (winner, loser) = if second_wins {
            (second, first)
        } else {
            (first, second)
        };

        let taken = |key: &str| {
            winner
                .public_properties
                .get(key)
                .or_else(|| winner.private_properties.get(key))
                .is_some_and(|value| !is_blank(value))
        };
        let fill = loser
            .public_properties
            .iter()
            .map(|entry| (entry, true))
            .chain(loser.private_properties.iter().map(|entry| (entry, false)))
            .filter(|((key, value), _)| !is_blank(value) && !is_own(key) && !taken(key));
        for ((key, value), is_public) in fill {
            self.set_property_value(&winner.id, key, value.clone(), is_public)?;
        }

        for source_id in self.backlinks_of(&loser.id)? {
            let Some(source) = self.get_object(&source_id)? else {
                continue;
            };
            let entries = source
                .public_properties
                .iter()
                .map(|entry| (entry, true))
                .chain(source.private_properties.iter().map(|entry| (entry, false)));
            for ((key, value), is_public) in entries {
                if let Some(next) = repointed(value, &loser.id, &winner.id) {
                    self.set_property_value(&source.id, key, next, is_public)?;
                }
            }
        }
        self.move_object_to_bin(&loser.id)?;
        load(&winner.id)
    }

    /// Contacts is a view, not a type: the saved query of Human Profiles that
    /// have an email or a phone number. Made on first use; returns the Query.
    pub fn ensure_contacts_view(&self, space_id: &str) -> Result<ObjectDoc, VaultError> {
        let id = format!("{space_id}-query-contacts");
        if let Some(existing) = self.get_object(&id)? {
            return Ok(existing);
        }
        self.create_object_with_id(&id, space_id, ObjectType::Query, "Contacts", None)?;
        self.set_query_source(
            &id,
            &QuerySource {
                types: vec![ObjectType::Profile],
                properties: Vec::new(),
            },
        )?;
        let has = |key: &str| FilterTree::Rule {
            property_key: key.to_string(),
            condition: Condition::NotEmpty,
            value: FilterValue::None,
        };
        // "Not Bot" so Profiles saved before `kind` existed still count as Human.
        let filter = FilterTree::all(vec![
            FilterTree::Rule {
                property_key: "kind".to_string(),
                condition: Condition::NotEqual,
                value: FilterValue::Select("Bot".to_string()),
            },
            FilterTree::any(vec![has("email"), has("phone")]),
        ]);
        for mut view in self.views_of(&id)? {
            view.filter = filter.clone();
            self.save_view(&id, &view)?;
        }
        self.get_object(&id)?
            .ok_or_else(|| VaultError::ObjectNotFound(id.clone()))
    }

    fn write_profile_name(&self, name: &str) -> Result<(), VaultError> {
        for key in ["title", "name"] {
            self.set_property_value(
                PROFILE_OBJECT_ID,
                key,
                PropertyValue::Text(name.to_string()),
                true,
            )?;
        }
        Ok(())
    }
}

/// Properties that describe one object and never move in a merge.
fn is_own(key: &str) -> bool {
    matches!(
        key,
        ACCOUNT_KEY
            | "title"
            | "name"
            | "type"
            | "created_date"
            | "created_by"
            | "last_modified_date"
            | "last_modified_by"
            | "last_opened_date"
    ) || key.starts_with("__view__")
}

fn is_blank(value: &PropertyValue) -> bool {
    match value {
        PropertyValue::MultiSelect(items)
        | PropertyValue::Objects(items)
        | PropertyValue::Files(items) => items.is_empty(),
        other => other.as_text().is_some_and(|text| text.trim().is_empty()),
    }
}

/// `value` with links to `from` moved to `to`, or `None` when it has none.
fn repointed(value: &PropertyValue, from: &str, to: &str) -> Option<PropertyValue> {
    match value {
        PropertyValue::Object(id) if id == from => Some(PropertyValue::Object(to.to_string())),
        PropertyValue::Objects(ids) if ids.iter().any(|id| id == from) => {
            let mut next: Vec<String> = Vec::new();
            for id in ids {
                let id = if id == from { to } else { id };
                if !next.iter().any(|seen| seen == id) {
                    next.push(id.to_string());
                }
            }
            Some(PropertyValue::Objects(next))
        }
        _ => None,
    }
}

fn saved_name(doc: &ObjectDoc) -> String {
    doc.public_properties
        .get("title")
        .and_then(PropertyValue::as_text)
        .unwrap_or("")
        .to_string()
}

fn saved_picture(doc: &ObjectDoc) -> Option<Blake3Hash> {
    match doc.public_properties.get(PROFILE_PICTURE_KEY)? {
        PropertyValue::CidAttachment(cid) if !cid.as_str().is_empty() => Some(cid.clone()),
        _ => None,
    }
}
