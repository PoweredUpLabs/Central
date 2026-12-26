//! The owner's profile object: display name and picture (`SHL.SET.220.204.DSK`).
//!
//! One Profile object in the Personal Space, made on the first
//! save. The picture's bytes are sealed in the vault's file store like any other file.

use crate::model::file_object::{get_cas_bytes_open, put_cas_bytes_sealed};
use crate::types::{Blake3Hash, ObjectDoc, ObjectType, PropertyValue};
use crate::vault::{VaultError, VaultManager};

pub const PROFILE_OBJECT_ID: &str = "profile-self";
pub const PROFILE_PICTURE_KEY: &str = "picture";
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
                ObjectType::Custom("profile".into()),
                "",
                None,
            )?;
            // New objects get an "Untitled …" title, which isn't a name the owner chose.
            self.write_profile_name("")?;
        }
        Ok(())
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
