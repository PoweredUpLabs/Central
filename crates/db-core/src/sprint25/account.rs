//! Recovery phrase, vault accounts, member cards, and owner devices.

use std::fs;

use ed25519_dalek::SigningKey;
use rand::rngs::OsRng;

use super::words::word_count;
use super::{
    flag, pbool, ptext, text, ty, Sprint25Session, APP_VERSION, DEVICE_PHONE, DEVICE_SELF, PERSONAL,
};
use crate::types::{ObjectDoc, ObjectType};
use crate::vault::{VaultError, VaultManager};

const HELP_SHORTCUTS: &str = "Ctrl+K Search,Ctrl+N New object,Ctrl+/ Help";
const HELP_COMMANDS: &str = "search,new-object,jump-unread";

struct DeviceRow {
    id: String,
    name: String,
    system: String,
    version: String,
    scheduled: bool,
    removed: bool,
}

impl Sprint25Session {
    pub(crate) fn seed_account(&mut self) -> Result<(), VaultError> {
        let phone_key = fresh_key();
        self.phone_key = phone_key.clone();
        self.put(
            DEVICE_SELF,
            PERSONAL,
            ty("owner_device"),
            "Desk",
            &[
                ("device_key", text(&fresh_key())),
                ("system", text(std::env::consts::OS)),
                ("app_version", text(APP_VERSION)),
                ("runs_scheduled", flag(true)),
                ("removed", flag(false)),
                ("advertise", flag(true)),
                ("self_remove", text("")),
                ("readd", text("")),
            ],
        )?;
        self.put(
            DEVICE_PHONE,
            PERSONAL,
            ty("owner_device"),
            "Phone",
            &[
                ("device_key", text(&phone_key)),
                ("system", text("android")),
                ("app_version", text(APP_VERSION)),
                ("runs_scheduled", flag(false)),
                ("removed", flag(false)),
                ("advertise", flag(true)),
            ],
        )?;
        self.put(
            "person-ada-maps",
            PERSONAL,
            ObjectType::Person,
            "Ada",
            &[
                ("short_id", text("ada.7f3a91c2")),
                ("description", text("Keeps the maps")),
                ("avatar", text("orb-1")),
            ],
        )?;
        self.put(
            "person-ada-notes",
            PERSONAL,
            ObjectType::Person,
            "Ada",
            &[
                ("short_id", text("ada.19c4e0b8")),
                ("description", text("Writes the notes")),
                ("avatar", text("orb-2")),
            ],
        )?;
        Ok(())
    }

    pub(crate) fn recovery_label(&self) -> Result<String, VaultError> {
        let phrase = self.vault.recovery_phrase_words().unwrap_or_default();
        let words = if self.phrase_shown {
            word_count(&phrase)
        } else {
            0
        };
        let shown_phrase = if self.phrase_shown && !phrase.is_empty() {
            format!("|phrase:{phrase}")
        } else {
            String::new()
        };
        Ok(format!(
            "shown:{}|confirmed:{}|restored:{}|same-key:{}|words:{words}{shown_phrase}",
            bit(self.phrase_shown),
            bit(self.phrase_confirmed),
            bit(self.restored_same_key || self.restored_dir_matches()?),
            bit(self.restored_same_key),
        ))
    }

    pub(crate) fn act_recovery(&mut self) -> Result<(), VaultError> {
        if !self.phrase_shown {
            self.phrase_shown = true;
            return Ok(());
        }
        let phrase = self.vault.recovery_phrase_words()?;
        let parsed = vault_keys::Phrase::parse(&phrase)
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        if parsed.words() != phrase {
            return Err(VaultError::InvalidInput(
                "recovery phrase does not round-trip".into(),
            ));
        }
        if !self.phrase_confirmed {
            let path = self.confirm_path();
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(&path, "confirmed\n")?;
            self.phrase_confirmed = true;
            return Ok(());
        }
        if self.restored_same_key {
            return Ok(());
        }
        let restored_dir = self.root.join("restored");
        let restored = restore_vault_from_phrase(&restored_dir, &phrase)?;
        self.restored_same_key = restored.public_key_hex() == self.primary_pubkey;
        if !self.restored_same_key {
            return Err(VaultError::InvalidInput(
                "restored vault key does not match the phrase".into(),
            ));
        }
        Ok(())
    }

    fn restored_dir_matches(&self) -> Result<bool, VaultError> {
        let restored_dir = self.root.join("restored");
        if !restored_dir.join("vault.sqlite").exists() {
            return Ok(false);
        }
        let store = vault_keys::MemoryStore::new();
        // Compare account public keys via opening with the same phrase.
        let phrase = self.vault.recovery_phrase_words()?;
        let parsed = vault_keys::Phrase::parse(&phrase)
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        // Use the existing restored vault's sibling secrets if present.
        let secrets = crate::store::account::default_secrets_path(&restored_dir);
        if secrets.exists() {
            let sealed = vault_keys::SealedFileStore::open(
                &secrets,
                crate::store::account::LOCAL_SECRETS_PASSPHRASE,
            )
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
            let opened = VaultManager::init_with_phrase(&restored_dir, &parsed, &sealed)?;
            return Ok(opened.public_key_hex() == self.primary_pubkey);
        }
        let _ = store;
        Ok(false)
    }

    pub(crate) fn account_label(&self) -> String {
        let open = short_key(self.vault.public_key_hex());
        format!(
            "account:{}|primary:{}|secondary:{}|open:{open}",
            self.active_account,
            short_key(&self.primary_pubkey),
            short_key(&self.secondary_pubkey),
        )
    }

    pub(crate) fn act_account(&mut self) -> Result<(), VaultError> {
        let next = if self.active_account == "primary" {
            "secondary"
        } else {
            "primary"
        };
        let dir = if next == "primary" {
            self.primary_dir.clone()
        } else {
            self.secondary_dir.clone()
        };
        self.vault = VaultManager::init_or_load(&dir)?;
        self.active_account = next.to_string();
        Ok(())
    }

    pub(crate) fn member_label(&self) -> Result<String, VaultError> {
        let mut people = self.docs_typed(PERSONAL, &ObjectType::Person)?;
        people.retain(|doc| doc.title() == "Ada");
        people.sort_by(|left, right| ptext(left, "short_id").cmp(&ptext(right, "short_id")));
        let mut parts = vec![format!("count:{}", people.len())];
        for person in people {
            parts.push(format!(
                "name:{}|id:{}|desc:{}|avatar:{}",
                person.title(),
                ptext(&person, "short_id"),
                ptext(&person, "description"),
                ptext(&person, "avatar"),
            ));
        }
        Ok(parts.join("|"))
    }

    pub(crate) fn device_list_label(&self) -> Result<String, VaultError> {
        let rows = self.device_rows()?;
        let mut parts = Vec::new();
        for row in rows.into_iter().filter(|row| !row.removed) {
            let presence = if self.live.contains(&row.id) {
                "live"
            } else {
                "offline"
            };
            parts.push(format!(
                "name:{}|system:{}|version:{}|scheduled:{}|presence:{presence}",
                row.name,
                row.system,
                row.version,
                bit(row.scheduled),
            ));
        }
        Ok(parts.join("|"))
    }

    pub(crate) fn act_device_list(&mut self) -> Result<(), VaultError> {
        if self.live.contains(DEVICE_PHONE) {
            self.live.remove(DEVICE_PHONE);
        } else {
            self.live.insert(DEVICE_PHONE.to_string());
        }
        Ok(())
    }

    pub(crate) fn device_key_label(&self) -> Result<String, VaultError> {
        let self_device = self.must(DEVICE_SELF)?;
        let removed = self.removed_keys()?.len();
        Ok(format!(
            "self:{}|self-remove:{}|removed:{removed}|readd:{}|key:{}",
            self_device.title(),
            ptext(&self_device, "self_remove"),
            ptext(&self_device, "readd"),
            short_key(&self.phone_key),
        ))
    }

    pub(crate) fn act_device_key(&mut self) -> Result<(), VaultError> {
        let device = self.must(DEVICE_SELF)?;
        let removed = self.removed_keys()?.len();
        if device.title() == "Desk" {
            self.vault.update_object_title(DEVICE_SELF, "Studio")?;
            return Ok(());
        }
        if ptext(&device, "self_remove").is_empty() {
            return self.refuse_self_remove();
        }
        if removed == 0 {
            return self.remove_other_device(DEVICE_PHONE);
        }
        if ptext(&device, "readd").is_empty() {
            return self.refuse_readd(&self.phone_key.clone());
        }
        Ok(())
    }

    fn refuse_self_remove(&self) -> Result<(), VaultError> {
        let device = self.must(DEVICE_SELF)?;
        if device.id != DEVICE_SELF {
            return Err(VaultError::InvalidInput(
                "the device in use is missing".into(),
            ));
        }
        self.vault
            .set_property_value(DEVICE_SELF, "self_remove", text("refused"), true)?;
        let still = self.must(DEVICE_SELF)?;
        if pbool(&still, "removed") {
            return Err(VaultError::InvalidInput(
                "the device in use was removed".into(),
            ));
        }
        Ok(())
    }

    fn remove_other_device(&self, id: &str) -> Result<(), VaultError> {
        if id == DEVICE_SELF {
            return self.refuse_self_remove();
        }
        let device = self.must(id)?;
        let key = ptext(&device, "device_key");
        if key.is_empty() {
            return Err(VaultError::InvalidInput("device has no key".into()));
        }
        self.vault
            .set_property_value(id, "removed", flag(true), true)?;
        let tombstone = format!("removed-{key}");
        if self.vault.get_object(&tombstone)?.is_none() {
            self.put(
                &tombstone,
                PERSONAL,
                ty("removed_device_key"),
                "Removed device key",
                &[("device_key", text(&key))],
            )?;
        }
        Ok(())
    }

    fn refuse_readd(&self, key: &str) -> Result<(), VaultError> {
        if !self.key_is_removed(key)? {
            return Err(VaultError::InvalidInput(
                "expected the device key to stay removed".into(),
            ));
        }
        self.vault
            .set_property_value(DEVICE_SELF, "readd", text("refused"), true)?;
        Ok(())
    }

    fn key_is_removed(&self, key: &str) -> Result<bool, VaultError> {
        Ok(self
            .removed_keys()?
            .iter()
            .any(|doc| ptext(doc, "device_key") == key))
    }

    fn removed_keys(&self) -> Result<Vec<ObjectDoc>, VaultError> {
        self.docs(PERSONAL, "removed_device_key")
    }

    pub(crate) fn advertise_label(&self) -> Result<String, VaultError> {
        let device = self.must(DEVICE_SELF)?;
        let advertise = pbool(&device, "advertise");
        let others = self
            .device_rows()?
            .into_iter()
            .filter(|row| row.id != DEVICE_SELF && !row.removed)
            .count();
        Ok(format!(
            "advertise:{}|quiet:{}|owner-sync:{}",
            bit(advertise),
            bit(!advertise),
            bit(others > 0),
        ))
    }

    pub(crate) fn act_advertise(&self) -> Result<(), VaultError> {
        let device = self.must(DEVICE_SELF)?;
        let next = !pbool(&device, "advertise");
        self.vault
            .set_property_value(DEVICE_SELF, "advertise", flag(next), true)?;
        Ok(())
    }

    pub(crate) fn help_label(&self) -> String {
        format!(
            "open:{}|shortcuts:{HELP_SHORTCUTS}|commands:{HELP_COMMANDS}",
            bit(self.help_open)
        )
    }

    pub(crate) fn runner_label(&self) -> Result<String, VaultError> {
        let rows = self.device_rows()?;
        let runner = rows
            .iter()
            .find(|row| row.scheduled && !row.removed)
            .map(|row| row.name.as_str())
            .unwrap_or("");
        let choices = rows
            .iter()
            .filter(|row| !row.removed)
            .map(|row| row.name.as_str())
            .collect::<Vec<_>>()
            .join(",");
        Ok(format!("runner:{runner}|choices:{choices}"))
    }

    pub(crate) fn act_runner(&self) -> Result<(), VaultError> {
        let rows = self.device_rows()?;
        let Some(next) = rows.iter().find(|row| !row.scheduled && !row.removed) else {
            return Ok(());
        };
        for row in &rows {
            self.vault.set_property_value(
                &row.id,
                "runs_scheduled",
                flag(row.id == next.id),
                true,
            )?;
        }
        Ok(())
    }

    fn device_rows(&self) -> Result<Vec<DeviceRow>, VaultError> {
        let mut docs = self.docs(PERSONAL, "owner_device")?;
        docs.sort_by(|left, right| {
            (left.id != DEVICE_SELF)
                .cmp(&(right.id != DEVICE_SELF))
                .then_with(|| left.id.cmp(&right.id))
        });
        Ok(docs
            .into_iter()
            .map(|doc| DeviceRow {
                id: doc.id.clone(),
                name: doc.title().to_string(),
                system: ptext(&doc, "system"),
                version: ptext(&doc, "app_version"),
                scheduled: pbool(&doc, "runs_scheduled"),
                removed: pbool(&doc, "removed"),
            })
            .collect())
    }
}

fn fresh_key() -> String {
    let key = SigningKey::generate(&mut OsRng);
    hex::encode(key.verifying_key().to_bytes())
}

fn short_key(key: &str) -> String {
    key.chars().take(8).collect()
}

fn bit(value: bool) -> u8 {
    if value {
        1
    } else {
        0
    }
}

pub(crate) fn restore_vault_from_phrase(
    dir: &std::path::Path,
    phrase: &str,
) -> Result<VaultManager, VaultError> {
    if dir.join("vault.sqlite").exists() {
        return Err(VaultError::InvalidInput(
            "restore target already has a vault".into(),
        ));
    }
    let parsed =
        vault_keys::Phrase::parse(phrase).map_err(|e| VaultError::InvalidInput(e.to_string()))?;
    let secrets = crate::store::account::default_secrets_path(dir);
    let store = vault_keys::SealedFileStore::open(
        &secrets,
        crate::store::account::LOCAL_SECRETS_PASSPHRASE,
    )
    .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
    VaultManager::init_with_phrase(dir, &parsed, &store)
}
