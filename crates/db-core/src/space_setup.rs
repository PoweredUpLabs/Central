//! Setup answers a Space remembers (CNTRL-F-271).
//!
//! Each Space with answers has one object in the account space, so the answers
//! sync to the owner's devices. It is separate from the space record, because
//! every device makes its own space record for the Personal Vault and a merge
//! keeps only one of them.

use crate::store::account::ACCOUNT_SPACE_ID;
use crate::types::{ObjectType, PropertyValue};
use crate::vault::{VaultError, VaultManager};

const CHANNEL_TYPE_KEY: &str = "channel_type";

/// Who a Space is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChannelType {
    JustMe,
    Team,
    FriendsAndFamily,
    Community,
}

impl ChannelType {
    pub const ALL: [Self; 4] = [
        Self::JustMe,
        Self::Team,
        Self::FriendsAndFamily,
        Self::Community,
    ];

    /// Stored value. Never change these strings.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::JustMe => "just_me",
            Self::Team => "team",
            Self::FriendsAndFamily => "friends_and_family",
            Self::Community => "community",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|t| t.as_str() == value)
    }
}

impl VaultManager {
    pub fn set_space_channel_type(
        &self,
        space_id: &str,
        channel_type: ChannelType,
    ) -> Result<(), VaultError> {
        self.set_space_answer(space_id, CHANNEL_TYPE_KEY, channel_type.as_str())
    }

    /// `None` when the Space has no type, as in Spaces made before CNTRL-F-271.
    pub fn space_channel_type(&self, space_id: &str) -> Result<Option<ChannelType>, VaultError> {
        let answer = self.space_answer(space_id, CHANNEL_TYPE_KEY)?;
        Ok(answer.as_deref().and_then(ChannelType::parse))
    }

    fn set_space_answer(&self, space_id: &str, key: &str, value: &str) -> Result<(), VaultError> {
        if !self.list_spaces()?.iter().any(|s| s.space_id == space_id) {
            return Err(VaultError::SpaceNotFound(space_id.to_string()));
        }
        let id = setup_object_id(space_id);
        if self.get_object(&id)?.is_none() {
            self.create_object_with_id(
                &id,
                ACCOUNT_SPACE_ID,
                ObjectType::Custom("system/space-setup".into()),
                "Space setup",
                None,
            )?;
        }
        self.set_property_value(&id, key, PropertyValue::Text(value.into()), true)?;
        Ok(())
    }

    fn space_answer(&self, space_id: &str, key: &str) -> Result<Option<String>, VaultError> {
        let doc = self.get_object(&setup_object_id(space_id))?;
        Ok(doc.and_then(|d| Some(d.public_properties.get(key)?.as_text()?.to_string())))
    }
}

fn setup_object_id(space_id: &str) -> String {
    format!("space-setup-{space_id}")
}
