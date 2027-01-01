//! Sprint 25 — account, devices, conversation, and agents.
//!
//! Object reads go through [`VaultManager::query_objects`]. Credentials and
//! watched words stay in the host directory, outside vault objects.

mod account;
mod agents;
mod conversation;
mod words;

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::types::{ObjectDoc, ObjectType, PropertyValue, QueryCapability};
use crate::vault::{StoredMasterIdentity, VaultError, VaultManager};

/// Host credential sentinel. It is stored on the device and must never appear
/// in a prompt, an effect trace, a vault object, or a UI value.
pub const SPRINT25_HOST_SECRET: &str = "S25_HOST_SECRET";
pub(crate) const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub(crate) const PERSONAL: &str = "space-personal-vault";
pub(crate) const DEVICE_SELF: &str = "device-self";
pub(crate) const DEVICE_PHONE: &str = "device-phone";

struct Spaces {
    chat: String,
    alpha: String,
    beta: String,
    pair: String,
    incoming: String,
}

impl Default for Spaces {
    fn default() -> Self {
        Self {
            chat: PERSONAL.to_string(),
            alpha: String::new(),
            beta: String::new(),
            pair: String::new(),
            incoming: String::new(),
        }
    }
}

/// Reads the accessible value of a control.
pub type ControlLabel = fn(&Sprint25Session) -> Result<String, VaultError>;
/// Advances a control by one step.
pub type ControlAct = fn(&mut Sprint25Session) -> Result<(), VaultError>;

/// A control contributed by an extension (a plugin), keyed by its Dewey id.
#[derive(Clone)]
pub struct SessionControl {
    pub id: String,
    pub label: ControlLabel,
    pub act: ControlAct,
}

/// One machine session: the open vault account, live device connections, and
/// host-local files that do not sync.
pub struct Sprint25Session {
    root: PathBuf,
    primary_dir: PathBuf,
    secondary_dir: PathBuf,
    active_account: String,
    vault: VaultManager,
    primary_pubkey: String,
    secondary_pubkey: String,
    phrase_shown: bool,
    phrase_confirmed: bool,
    restored_same_key: bool,
    live: BTreeSet<String>,
    help_open: bool,
    applied_program: String,
    app_open: bool,
    spaces: Spaces,
    phone_key: String,
    controls: Vec<SessionControl>,
}

impl Sprint25Session {
    /// Opens the primary and secondary vault accounts under `root`.
    pub fn open(root: impl AsRef<Path>) -> Result<Self, VaultError> {
        let root = root.as_ref().to_path_buf();
        let primary_dir = root.join("primary");
        let secondary_dir = root.join("secondary");
        let vault = VaultManager::init_or_load(&primary_dir)?;
        let secondary = VaultManager::init_or_load(&secondary_dir)?;
        let secondary_pubkey = secondary.public_key_hex().to_string();
        drop(secondary);
        let primary_pubkey = vault.public_key_hex().to_string();
        let mut live = BTreeSet::new();
        live.insert(DEVICE_SELF.to_string());
        let mut session = Self {
            root,
            primary_dir,
            secondary_dir,
            active_account: "primary".to_string(),
            vault,
            primary_pubkey,
            secondary_pubkey,
            phrase_shown: false,
            phrase_confirmed: false,
            restored_same_key: false,
            live,
            help_open: false,
            applied_program: String::new(),
            app_open: true,
            spaces: Spaces::default(),
            phone_key: String::new(),
            controls: Vec::new(),
        };
        session.phrase_confirmed = session.confirm_path().exists();
        if session.vault.get_object("sprint25-index")?.is_some() {
            session.hydrate()?;
        } else {
            session.seed()?;
        }
        Ok(session)
    }

    /// Accessible value for a Dewey id. Unknown ids return an error string
    /// from [`Self::act`], not from here.
    pub fn label(&self, dewey: &str) -> Result<String, VaultError> {
        match dewey {
            "SHL.SET.220.202.DSK" => self.recovery_label(),
            "SHL.SET.220.203.DSK" => Ok(self.account_label()),
            "ENG.MBR.220.101.COR" => self.member_label(),
            "SHL.SET.240.101.DSK" => self.device_list_label(),
            "SHL.SET.240.201.DSK" => self.device_key_label(),
            "SHL.SET.250.201.DSK" => self.advertise_label(),
            "SHL.SET.260.101.DSK" => Ok(self.help_label()),
            "CVS.BLK.260.101.DSK" => self.unread_label(),
            "CVS.BLK.260.202.DSK" => self.reaction_label(),
            "CVS.BLK.260.203.DSK" => self.message_label(),
            "CVS.BLK.260.204.DSK" => self.mention_label(),
            "CVS.BLK.260.205.DSK" => self.attachment_label(),
            "CVS.BLK.260.102.DSK" => self.search_label(),
            "CVS.BLK.260.206.DSK" => self.action_label(),
            "CVS.BLK.260.401.DSK" => self.notice_label(),
            "CVS.BLK.260.402.DSK" => self.note_label(),
            "CVS.BLK.260.403.DSK" => self.watch_label(),
            "CVS.BLK.270.101.DSK" => self.meeting_label(),
            "SHL.SHR.230.201.DSK" => self.incoming_label(),
            other => match self.controls.iter().find(|control| control.id == other) {
                Some(control) => (control.label)(self),
                None => Err(VaultError::InvalidInput(format!(
                    "unknown sprint 25 id {other}"
                ))),
            },
        }
    }

    /// Advances the control for `dewey` by one step.
    pub fn act(&mut self, dewey: &str) -> Result<(), VaultError> {
        match dewey {
            "SHL.SET.220.202.DSK" => self.act_recovery(),
            "SHL.SET.220.203.DSK" => self.act_account(),
            "ENG.MBR.220.101.COR" => Ok(()),
            "SHL.SET.240.101.DSK" => self.act_device_list(),
            "SHL.SET.240.201.DSK" => self.act_device_key(),
            "SHL.SET.250.201.DSK" => self.act_advertise(),
            "SHL.SET.260.101.DSK" => {
                self.help_open = !self.help_open;
                Ok(())
            }
            "CVS.BLK.260.101.DSK" => self.act_unread(),
            "CVS.BLK.260.202.DSK" => self.act_reaction(),
            "CVS.BLK.260.203.DSK" => self.act_message(),
            "CVS.BLK.260.204.DSK" => self.act_mention(),
            "CVS.BLK.260.205.DSK" => Ok(()),
            "CVS.BLK.260.102.DSK" => Ok(()),
            "CVS.BLK.260.206.DSK" => Ok(()),
            "CVS.BLK.260.401.DSK" => self.act_notice(),
            "CVS.BLK.260.402.DSK" => Ok(()),
            "CVS.BLK.260.403.DSK" => self.act_watch(),
            "CVS.BLK.270.101.DSK" => self.act_meeting(),
            "SHL.SHR.230.201.DSK" => self.act_incoming(),
            other => {
                let act = self
                    .controls
                    .iter()
                    .find(|control| control.id == other)
                    .map(|control| control.act);
                match act {
                    Some(act) => act(self),
                    None => Err(VaultError::InvalidInput(format!(
                        "unknown sprint 25 id {other}"
                    ))),
                }
            }
        }
    }

    /// Registers a control that an extension contributes. Core does not know
    /// the extension's ids: it only looks them up here after its own ids.
    /// A session with no registered controls still works; an unregistered id
    /// returns the "unknown sprint 25 id" error.
    pub fn register_control(&mut self, control: SessionControl) {
        self.controls.retain(|existing| existing.id != control.id);
        self.controls.push(control);
    }

    fn seed(&mut self) -> Result<(), VaultError> {
        self.seed_account()?;
        self.seed_conversation()?;
        self.seed_agents()?;
        self.put(
            "sprint25-index",
            PERSONAL,
            ty("sprint25_index"),
            "Sprint 25",
            &[
                ("chat", text(&self.spaces.chat)),
                ("alpha", text(&self.spaces.alpha)),
                ("beta", text(&self.spaces.beta)),
                ("pair", text(&self.spaces.pair)),
                ("incoming", text(&self.spaces.incoming)),
                ("phone_key", text(&self.phone_key)),
            ],
        )
    }

    fn hydrate(&mut self) -> Result<(), VaultError> {
        let index = self.must("sprint25-index")?;
        self.spaces.chat = ptext(&index, "chat");
        self.spaces.alpha = ptext(&index, "alpha");
        self.spaces.beta = ptext(&index, "beta");
        self.spaces.pair = ptext(&index, "pair");
        self.spaces.incoming = ptext(&index, "incoming");
        self.phone_key = ptext(&index, "phone_key");
        if let Some(program) = self.vault.get_object("program-clerk")? {
            self.applied_program = ptext(&program, "body");
        }
        Ok(())
    }

    pub(crate) fn put(
        &self,
        id: &str,
        space: &str,
        kind: ObjectType,
        title: &str,
        props: &[(&str, PropertyValue)],
    ) -> Result<(), VaultError> {
        self.vault
            .create_object_with_id(id, space, kind, title, None)?;
        for (key, value) in props {
            self.vault
                .set_property_value(id, key, value.clone(), true)?;
        }
        Ok(())
    }

    pub(crate) fn must(&self, id: &str) -> Result<ObjectDoc, VaultError> {
        self.vault
            .get_object(id)?
            .ok_or_else(|| VaultError::ObjectNotFound(id.to_string()))
    }

    pub(crate) fn docs(&self, space: &str, kind: &str) -> Result<Vec<ObjectDoc>, VaultError> {
        self.vault
            .query_objects(space, Some(&ty(kind)), &[], Some(&QueryCapability::owner()))
    }

    pub(crate) fn docs_typed(
        &self,
        space: &str,
        kind: &ObjectType,
    ) -> Result<Vec<ObjectDoc>, VaultError> {
        self.vault
            .query_objects(space, Some(kind), &[], Some(&QueryCapability::owner()))
    }

    fn confirm_path(&self) -> PathBuf {
        self.primary_dir.join("host").join("recovery.confirmed")
    }

    pub(crate) fn load_secret(dir: &Path) -> Result<[u8; 32], VaultError> {
        let raw = fs::read_to_string(dir.join("master_identity.json"))?;
        let stored: StoredMasterIdentity = serde_json::from_str(&raw)?;
        let bytes = hex::decode(&stored.secret_key_hex)?;
        let secret: [u8; 32] = bytes
            .try_into()
            .map_err(|_| VaultError::InvalidInput("vault secret must be 32 bytes".into()))?;
        Ok(secret)
    }

    pub(crate) fn device_dir(&self) -> PathBuf {
        self.root.join("this-device")
    }
}

pub(crate) fn ty(kind: &str) -> ObjectType {
    ObjectType::Custom(kind.to_string())
}

pub(crate) fn text(value: &str) -> PropertyValue {
    PropertyValue::Text(value.to_string())
}

pub(crate) fn number(value: i64) -> PropertyValue {
    PropertyValue::Number(value as f64)
}

pub(crate) fn flag(value: bool) -> PropertyValue {
    PropertyValue::Boolean(value)
}

pub(crate) fn stamp(value: i64) -> PropertyValue {
    PropertyValue::DateTime(value)
}

pub(crate) fn ptext(doc: &ObjectDoc, key: &str) -> String {
    doc.public_properties
        .get(key)
        .and_then(PropertyValue::as_text)
        .unwrap_or("")
        .to_string()
}

pub(crate) fn pnum(doc: &ObjectDoc, key: &str) -> i64 {
    doc.public_properties
        .get(key)
        .and_then(PropertyValue::as_number)
        .unwrap_or(0.0) as i64
}

pub(crate) fn pbool(doc: &ObjectDoc, key: &str) -> bool {
    doc.public_properties
        .get(key)
        .and_then(PropertyValue::as_bool)
        .unwrap_or(false)
}

pub(crate) fn ptime(doc: &ObjectDoc, key: &str) -> i64 {
    doc.public_properties
        .get(key)
        .and_then(PropertyValue::as_datetime)
        .unwrap_or(0)
}

pub(crate) fn scrub(input: &str) -> String {
    input.replace(SPRINT25_HOST_SECRET, "[credential]")
}
