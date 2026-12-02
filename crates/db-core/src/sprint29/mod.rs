//! Sprint 29 — navigation, session, and chat.
//!
//! Device-local session, tabs, and recently-opened live under the host directory.
//! Space objects, pins, widgets, and chat go through [`VaultManager::query_objects`].
//! The sandbox space stays separate from spaces the user creates. Object discussion
//! stays apart from the Space conversation.

mod channels;
mod chat;
mod host;
mod space;

use std::fs;
use std::path::{Path, PathBuf};

use crate::types::{ObjectDoc, ObjectType, PropertyValue, QueryCapability};
use crate::vault::{VaultError, VaultManager};

pub(crate) const PERSONAL: &str = "space-personal-vault";
pub(crate) const MEMBER_SELF: &str = "Ada";
pub(crate) const MEMBER_OTHER: &str = "Ben";
pub(crate) const SANDBOX_MARKER: &str = "sandbox";

/// One device session for sprint 29 surfaces.
pub struct Sprint29Session {
    root: PathBuf,
    vault: VaultManager,
    pub(crate) work_space: String,
    pub(crate) sandbox_space: String,
    pub(crate) user_space: String,
    pub(crate) shell_web: bool,
    pub(crate) restore_home_last: bool,
    pub(crate) tablet: bool,
    pub(crate) landscape: bool,
    pub(crate) three_pane: bool,
    pub(crate) show_empty: bool,
    pub(crate) split_open: bool,
    pub(crate) split_left: String,
    pub(crate) split_right: String,
    pub(crate) active_object: String,
    pub(crate) scroll_y: i64,
    pub(crate) last_space: String,
    pub(crate) tabs: Vec<TabState>,
    pub(crate) pinned_spaces: Vec<String>,
    pub(crate) shortcut_slot: usize,
    pub(crate) background: bool,
    pub(crate) dock_badge: i64,
    pub(crate) member_favorites_step: usize,
    pub(crate) cleanup_step: usize,
    pub(crate) widget_step: usize,
    pub(crate) layout_step: usize,
    pub(crate) tree_icons_hidden: bool,
    pub(crate) recent_scope: RecentScope,
    pub(crate) chat_step: usize,
    pub(crate) discussion_step: usize,
    pub(crate) composer_code: bool,
    pub(crate) downloaded: Vec<String>,
    pub(crate) tabs_step: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct TabState {
    pub id: String,
    pub pinned: bool,
    pub order: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RecentScope {
    DeviceOpened,
    SpaceEdited,
    MemberEdited,
}

impl RecentScope {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::DeviceOpened => "device-opened",
            Self::SpaceEdited => "space-edited",
            Self::MemberEdited => "member-edited",
        }
    }

    pub(crate) fn next(self) -> Self {
        match self {
            Self::DeviceOpened => Self::SpaceEdited,
            Self::SpaceEdited => Self::MemberEdited,
            Self::MemberEdited => Self::DeviceOpened,
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub(crate) struct DeviceSessionFile {
    pub last_space: String,
    pub open_objects: Vec<String>,
    pub scroll_y: i64,
    pub home_opens_last: bool,
    pub tabs: Vec<TabState>,
    pub recently_opened: Vec<String>,
}

impl Sprint29Session {
    /// Opens a vault under `root` and seeds sprint 29 objects when needed.
    pub fn open(root: impl AsRef<Path>) -> Result<Self, VaultError> {
        let root = root.as_ref().to_path_buf();
        let vault = VaultManager::init_or_load(&root)?;
        let mut session = Self {
            root,
            vault,
            work_space: PERSONAL.to_string(),
            sandbox_space: String::new(),
            user_space: String::new(),
            shell_web: false,
            restore_home_last: true,
            tablet: false,
            landscape: false,
            three_pane: false,
            show_empty: false,
            split_open: false,
            split_left: String::new(),
            split_right: String::new(),
            active_object: String::new(),
            scroll_y: 0,
            last_space: PERSONAL.to_string(),
            tabs: Vec::new(),
            pinned_spaces: Vec::new(),
            shortcut_slot: 0,
            background: false,
            dock_badge: 0,
            member_favorites_step: 0,
            cleanup_step: 0,
            widget_step: 0,
            layout_step: 0,
            tree_icons_hidden: false,
            recent_scope: RecentScope::DeviceOpened,
            chat_step: 0,
            discussion_step: 0,
            composer_code: false,
            downloaded: Vec::new(),
            tabs_step: 0,
        };
        if session.vault.get_object("sprint29-index")?.is_some() {
            session.hydrate()?;
        } else {
            session.seed()?;
        }
        session.load_device_session()?;
        Ok(session)
    }

    /// Accessible value for a Dewey id.
    pub fn label(&self, dewey: &str) -> Result<String, VaultError> {
        match dewey {
            "SHL.HST.010.004.WEB" => self.browser_shell_label(),
            "SHL.HST.040.201.DSK" => self.session_restore_label(),
            "SHL.HST.040.202.DSK" => self.object_tabs_label(),
            "SHL.HST.040.203.DSK" => self.side_by_side_label(),
            "SHL.HST.060.001.MOB" => self.tablet_layout_label(),
            "SHL.CHN.210.202.DSK" => self.channel_pins_label(),
            "SHL.CHN.240.101.DSK" => self.notifications_label(),
            "SHL.CHN.250.101.DSK" => self.contact_book_label(),
            "SHL.CHN.410.203.DSK" => self.sandbox_label(),
            "SHL.SPC.220.203.DSK" => self.empty_sections_label(),
            "SHL.SPC.230.104.DSK" => self.member_favorites_label(),
            "SHL.SPC.240.205.DSK" => self.cleanup_label(),
            "SHL.SPC.250.204.DSK" => self.widget_from_object_label(),
            "SHL.SPC.250.205.DSK" => self.widget_layout_label(),
            "SHL.SPC.250.206.DSK" => self.tree_icons_label(),
            "SHL.SPC.260.101.DSK" => self.all_objects_label(),
            "SHL.SPC.260.202.DSK" => self.recently_label(),
            "SHL.SPC.270.101.DSK" => self.three_pane_label(),
            "CVS.BLK.260.207.DSK" => self.chat_actions_label(),
            "CVS.BLK.290.201.DSK" => self.object_discussion_label(),
            other => Err(VaultError::InvalidInput(format!(
                "unknown sprint 29 id {other}"
            ))),
        }
    }

    /// Advances the control for `dewey` by one step.
    pub fn act(&mut self, dewey: &str) -> Result<(), VaultError> {
        match dewey {
            "SHL.HST.010.004.WEB" => self.act_browser_shell(),
            "SHL.HST.040.201.DSK" => self.act_session_restore(),
            "SHL.HST.040.202.DSK" => self.act_object_tabs(),
            "SHL.HST.040.203.DSK" => self.act_side_by_side(),
            "SHL.HST.060.001.MOB" => self.act_tablet_layout(),
            "SHL.CHN.210.202.DSK" => self.act_channel_pins(),
            "SHL.CHN.240.101.DSK" => self.act_notifications(),
            "SHL.CHN.250.101.DSK" => Ok(()),
            "SHL.CHN.410.203.DSK" => self.act_sandbox(),
            "SHL.SPC.220.203.DSK" => self.act_empty_sections(),
            "SHL.SPC.230.104.DSK" => self.act_member_favorites(),
            "SHL.SPC.240.205.DSK" => self.act_cleanup(),
            "SHL.SPC.250.204.DSK" => self.act_widget_from_object(),
            "SHL.SPC.250.205.DSK" => self.act_widget_layout(),
            "SHL.SPC.250.206.DSK" => self.act_tree_icons(),
            "SHL.SPC.260.101.DSK" => Ok(()),
            "SHL.SPC.260.202.DSK" => self.act_recently(),
            "SHL.SPC.270.101.DSK" => self.act_three_pane(),
            "CVS.BLK.260.207.DSK" => self.act_chat_actions(),
            "CVS.BLK.290.201.DSK" => self.act_object_discussion(),
            other => Err(VaultError::InvalidInput(format!(
                "unknown sprint 29 id {other}"
            ))),
        }
    }

    fn seed(&mut self) -> Result<(), VaultError> {
        self.seed_host()?;
        self.seed_channels()?;
        self.seed_space()?;
        self.seed_chat()?;
        self.put(
            "sprint29-index",
            PERSONAL,
            ty("sprint29_index"),
            "Sprint 29",
            &[
                ("work", text(&self.work_space)),
                ("sandbox", text(&self.sandbox_space)),
                ("user", text(&self.user_space)),
            ],
        )?;
        self.persist_device_session()?;
        Ok(())
    }

    fn hydrate(&mut self) -> Result<(), VaultError> {
        let index = self.must("sprint29-index")?;
        self.work_space = ptext(&index, "work");
        self.sandbox_space = ptext(&index, "sandbox");
        self.user_space = ptext(&index, "user");
        if self.work_space.is_empty() {
            self.work_space = PERSONAL.to_string();
        }
        self.last_space = self.work_space.clone();
        self.active_object = "obj-alpha".to_string();
        self.split_left = "obj-alpha".to_string();
        self.split_right = "obj-beta".to_string();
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
        if self.vault.get_object(id)?.is_none() {
            self.vault
                .create_object_with_id(id, space, kind, title, None)?;
        } else {
            self.vault.update_object_title(id, title)?;
        }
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

    pub(crate) fn docs_any(&self, space: &str) -> Result<Vec<ObjectDoc>, VaultError> {
        self.vault
            .query_objects(space, None, &[], Some(&QueryCapability::owner()))
    }

    pub(crate) fn device_dir(&self) -> PathBuf {
        self.root.join("this-device")
    }

    pub(crate) fn session_path(&self) -> PathBuf {
        self.device_dir().join("session.json")
    }

    pub(crate) fn recently_opened_path(&self) -> PathBuf {
        self.device_dir().join("recently-opened.json")
    }

    pub(crate) fn persist_device_session(&self) -> Result<(), VaultError> {
        fs::create_dir_all(self.device_dir())?;
        let open_objects: Vec<String> = self.tabs.iter().map(|tab| tab.id.clone()).collect();
        let file = DeviceSessionFile {
            last_space: self.last_space.clone(),
            open_objects,
            scroll_y: self.scroll_y,
            home_opens_last: self.restore_home_last,
            tabs: self.tabs.clone(),
            recently_opened: self.load_recently_opened_raw(),
        };
        let raw = serde_json::to_string_pretty(&file)
            .map_err(|err| VaultError::InvalidInput(err.to_string()))?;
        fs::write(self.session_path(), raw)?;
        Ok(())
    }

    pub(crate) fn load_device_session(&mut self) -> Result<(), VaultError> {
        let path = self.session_path();
        if !path.exists() {
            return Ok(());
        }
        let raw = fs::read_to_string(&path)?;
        let file: DeviceSessionFile =
            serde_json::from_str(&raw).map_err(|err| VaultError::InvalidInput(err.to_string()))?;
        self.last_space = file.last_space;
        self.scroll_y = file.scroll_y;
        self.restore_home_last = file.home_opens_last;
        self.tabs = file.tabs;
        if self.tabs.is_empty() {
            self.tabs = file
                .open_objects
                .into_iter()
                .enumerate()
                .map(|(order, id)| TabState {
                    id,
                    pinned: false,
                    order: order as i64,
                })
                .collect();
        }
        if let Some(first) = self.tabs.first() {
            self.active_object = first.id.clone();
        }
        fs::write(
            self.recently_opened_path(),
            serde_json::to_string_pretty(&file.recently_opened)
                .map_err(|err| VaultError::InvalidInput(err.to_string()))?,
        )?;
        Ok(())
    }

    pub(crate) fn load_recently_opened_raw(&self) -> Vec<String> {
        let path = self.recently_opened_path();
        if !path.exists() {
            return Vec::new();
        }
        fs::read_to_string(&path)
            .ok()
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default()
    }

    pub(crate) fn push_recently_opened(&self, object_id: &str) -> Result<(), VaultError> {
        fs::create_dir_all(self.device_dir())?;
        let mut list = self.load_recently_opened_raw();
        list.retain(|id| id != object_id);
        list.insert(0, object_id.to_string());
        list.truncate(20);
        fs::write(
            self.recently_opened_path(),
            serde_json::to_string_pretty(&list)
                .map_err(|err| VaultError::InvalidInput(err.to_string()))?,
        )?;
        Ok(())
    }

    pub(crate) fn vault(&self) -> &VaultManager {
        &self.vault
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

pub(crate) fn ptext(doc: &ObjectDoc, key: &str) -> String {
    doc.public_properties
        .get(key)
        .and_then(PropertyValue::as_text)
        .unwrap_or("")
        .to_string()
}

pub(crate) fn pbool(doc: &ObjectDoc, key: &str) -> bool {
    doc.public_properties
        .get(key)
        .and_then(PropertyValue::as_bool)
        .unwrap_or(false)
}

pub(crate) fn join_ids(ids: &[String]) -> String {
    ids.join(",")
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) const ALL: &[&str] = &[
        "SHL.HST.010.004.WEB",
        "SHL.HST.040.201.DSK",
        "SHL.HST.040.202.DSK",
        "SHL.HST.040.203.DSK",
        "SHL.HST.060.001.MOB",
        "SHL.CHN.210.202.DSK",
        "SHL.CHN.240.101.DSK",
        "SHL.CHN.250.101.DSK",
        "SHL.CHN.410.203.DSK",
        "SHL.SPC.220.203.DSK",
        "SHL.SPC.230.104.DSK",
        "SHL.SPC.240.205.DSK",
        "SHL.SPC.250.204.DSK",
        "SHL.SPC.250.205.DSK",
        "SHL.SPC.250.206.DSK",
        "SHL.SPC.260.101.DSK",
        "SHL.SPC.260.202.DSK",
        "SHL.SPC.270.101.DSK",
        "CVS.BLK.260.207.DSK",
        "CVS.BLK.290.201.DSK",
    ];

    #[test]
    fn sprint29_session_labels_and_acts() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = Sprint29Session::open(dir.path()).expect("open");
        for id in ALL {
            let before = session
                .label(id)
                .unwrap_or_else(|err| panic!("{id}: {err}"));
            assert!(!before.starts_with("error:"), "{id} => {before}");
            session
                .act(id)
                .unwrap_or_else(|err| panic!("act {id}: {err}"));
            let after = session
                .label(id)
                .unwrap_or_else(|err| panic!("{id}: {err}"));
            assert!(!after.starts_with("error:"), "{id} after => {after}");
        }
    }
}
