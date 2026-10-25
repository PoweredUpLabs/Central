//! Sprint 30 — settings and search.
//!
//! Extends the existing settings stack and top-bar search. Sprint 2 keeps
//! appearance, rail collapse, identity display, and vault wipe. Object lists
//! go through [`VaultManager::query_objects`]. Local keys authorize the same
//! object, view, chat, and widget actions the shell can, only in granted spaces.
//! The app PIN lives in the OS key store facade. System shortcuts stay fixed.

mod keystore;
mod search;
mod settings;

pub use keystore::{OsKeyStore, PIN_SERVICE};
pub use search::{
    fuller_search, perform_shell_action, FullerSearchHit, FullerSearchQuery, ShellActionKind,
};
pub use settings::{
    AccessibilityPrefs, CustomShortcut, DatePrefs, EditorPrefs, InterfaceLanguage, Justify,
    LOCAL_ONLY_EXPLAIN, SYSTEM_SHORTCUTS,
};

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::types::{LocalApiKey, LocalApiKeyAccess, ObjectType, PropertyValue, QueryCapability};
use crate::vault::{VaultError, VaultManager};

use search::{fuller_search as run_fuller_search, seed_search_corpus};

const PERSONAL: &str = "space-personal-vault";
const PROFILE_ID: &str = "profile-self";
const APP_VERSION_CURRENT: &str = "0.1.0";
const APP_VERSION_AVAILABLE: &str = "0.2.0";

/// One settings-and-search session backed by a vault plus host-local prefs.
pub struct Sprint30Session {
    root: PathBuf,
    vault: VaultManager,
    key_store: OsKeyStore,
    alpha_id: String,
    alpha_name: String,
    beta_id: String,
    beta_name: String,
    editor: EditorPrefs,
    typed_as_typed: bool,
    sidebar_auto_hide: bool,
    pointer_inside_sidebar: bool,
    date: DatePrefs,
    display_name: String,
    display_picture: String,
    storage_used: BTreeMap<String, u64>,
    storage_budget: u64,
    vault_folder: PathBuf,
    relocated: bool,
    local_only: bool,
    local_only_confirm_pending: bool,
    pin: String,
    pin_unlocked: bool,
    rebooted: bool,
    update_notice: bool,
    update_downloaded: bool,
    custom_shortcuts: Vec<CustomShortcut>,
    shortcut_conflict: bool,
    accessibility: AccessibilityPrefs,
    language: InterfaceLanguage,
    search: FullerSearchQuery,
    search_hits: Vec<FullerSearchHit>,
    settings_opened_from_search: bool,
    api_key: Option<LocalApiKey>,
    last_key_actions: String,
    step: BTreeMap<String, u8>,
}

impl Sprint30Session {
    /// Opens a vault under `root` and seeds Sprint 30 fixtures.
    pub fn open(root: impl AsRef<Path>) -> Result<Self, VaultError> {
        let root = root.as_ref().to_path_buf();
        fs::create_dir_all(&root)?;
        let vault_dir = root.join("vault");
        let vault = VaultManager::init_or_load(&vault_dir)?;
        let key_store = OsKeyStore::open(root.join("os-key-store"))?;
        let mut session = Self {
            root,
            vault,
            key_store,
            alpha_id: String::new(),
            alpha_name: "Alpha".to_string(),
            beta_id: String::new(),
            beta_name: "Beta".to_string(),
            editor: EditorPrefs::default(),
            typed_as_typed: false,
            sidebar_auto_hide: false,
            pointer_inside_sidebar: true,
            date: DatePrefs::default(),
            display_name: "Central Owner".to_string(),
            display_picture: "avatar-default.png".to_string(),
            storage_used: BTreeMap::new(),
            storage_budget: 100,
            vault_folder: vault_dir,
            relocated: false,
            local_only: false,
            local_only_confirm_pending: false,
            pin: String::new(),
            pin_unlocked: true,
            rebooted: false,
            update_notice: true,
            update_downloaded: false,
            custom_shortcuts: Vec::new(),
            shortcut_conflict: false,
            accessibility: AccessibilityPrefs::default(),
            language: InterfaceLanguage::English,
            search: FullerSearchQuery::default(),
            search_hits: Vec::new(),
            settings_opened_from_search: false,
            api_key: None,
            last_key_actions: String::new(),
            step: BTreeMap::new(),
        };
        session.seed()?;
        Ok(session)
    }

    /// Accessible value for a Dewey id.
    pub fn label(&self, dewey: &str) -> Result<String, VaultError> {
        match dewey {
            "SHL.SET.210.203.DSK" => Ok(self.editor.label()),
            "SHL.SET.210.204.DSK" => Ok(format!(
                "typed-as-typed:{}|substitution:{}",
                u8::from(self.typed_as_typed),
                u8::from(!self.typed_as_typed)
            )),
            "SHL.SET.210.205.DSK" => Ok(format!(
                "auto-hide:{}|pointer:{}|hidden:{}",
                u8::from(self.sidebar_auto_hide),
                if self.pointer_inside_sidebar {
                    "inside"
                } else {
                    "outside"
                },
                u8::from(self.sidebar_hidden())
            )),
            "SHL.SET.210.206.DSK" => Ok(self.date.label()),
            "SHL.SET.220.204.DSK" => Ok(format!(
                "name:{}|picture:{}|profile:{}",
                self.display_name, self.display_picture, PROFILE_ID
            )),
            "SHL.SET.240.102.DSK" => Ok(self.storage_label()),
            "SHL.SET.240.202.DSK" => Ok(format!(
                "folder:{}|relocated:{}|objects:{}",
                self.vault_folder.display(),
                u8::from(self.relocated),
                self.count_objects()?
            )),
            "SHL.SET.240.203.DSK" => Ok(format!(
                "local-only:{}|confirm:{}|explain:{}",
                u8::from(self.local_only),
                u8::from(self.local_only_confirm_pending || self.local_only),
                if self.local_only || self.local_only_confirm_pending {
                    LOCAL_ONLY_EXPLAIN
                } else {
                    ""
                }
            )),
            "SHL.SET.250.202.DSK" => Ok(format!(
                "pin-set:{}|store:{}|required-after-reboot:{}|unlocked:{}|digits:{}",
                u8::from(!self.pin.is_empty()),
                self.key_store.backend_name(),
                u8::from(self.rebooted && !self.pin.is_empty() && !self.pin_unlocked),
                u8::from(self.pin_unlocked),
                self.pin.len()
            )),
            "SHL.SET.270.201.DSK" => Ok(format!(
                "notice:{}|current:{}|available:{}|download-before-unlock:{}|downloaded:{}",
                u8::from(self.update_notice),
                APP_VERSION_CURRENT,
                APP_VERSION_AVAILABLE,
                u8::from(self.update_notice && !self.pin_unlocked),
                u8::from(self.update_downloaded)
            )),
            "SHL.SET.800.301.DSK" => Ok(self.shortcuts_label()),
            "SHL.SET.500.801.DSK" => Ok(self.accessibility.label()),
            "SHL.SET.800.801.DSK" => Ok(self.language.label()),
            "SHL.TOP.120.105.DSK" => Ok(self.search_label()),
            "SHL.SET.230.202.DSK" => Ok(if self.last_key_actions.is_empty() {
                "object:|view:|chat:|widget:|other:|spaces:".into()
            } else {
                self.last_key_actions.clone()
            }),
            other => Err(VaultError::InvalidInput(format!(
                "unknown sprint 30 id {other}"
            ))),
        }
    }

    /// Advances the control for `dewey` by one step.
    pub fn act(&mut self, dewey: &str) -> Result<(), VaultError> {
        let n = {
            let step = self.step.entry(dewey.to_string()).or_insert(0);
            *step = step.wrapping_add(1);
            *step
        };
        match dewey {
            "SHL.SET.210.203.DSK" => {
                self.editor.cycle(n);
                Ok(())
            }
            "SHL.SET.210.204.DSK" => {
                self.typed_as_typed = !self.typed_as_typed;
                Ok(())
            }
            "SHL.SET.210.205.DSK" => self.act_sidebar(n),
            "SHL.SET.210.206.DSK" => {
                self.date.cycle(n);
                Ok(())
            }
            "SHL.SET.220.204.DSK" => self.act_profile(n),
            "SHL.SET.240.102.DSK" => self.act_storage(n),
            "SHL.SET.240.202.DSK" => self.act_vault_folder(),
            "SHL.SET.240.203.DSK" => self.act_local_only(n),
            "SHL.SET.250.202.DSK" => self.act_pin(n),
            "SHL.SET.270.201.DSK" => self.act_update(n),
            "SHL.SET.800.301.DSK" => self.act_shortcuts(n),
            "SHL.SET.500.801.DSK" => {
                self.accessibility.cycle(n);
                Ok(())
            }
            "SHL.SET.800.801.DSK" => {
                self.language.cycle(n);
                Ok(())
            }
            "SHL.TOP.120.105.DSK" => self.act_search(n),
            "SHL.SET.230.202.DSK" => self.act_local_key(n),
            other => Err(VaultError::InvalidInput(format!(
                "unknown sprint 30 id {other}"
            ))),
        }
    }

    fn seed(&mut self) -> Result<(), VaultError> {
        let alpha = self.named_space("Alpha")?;
        let beta = self.named_space("Beta")?;
        self.alpha_id = alpha.space_id;
        self.alpha_name = alpha.name;
        self.beta_id = beta.space_id;
        self.beta_name = beta.name;
        self.storage_used
            .insert(self.alpha_id.clone(), 42);
        self.storage_used.insert(self.beta_id.clone(), 18);
        self.vault.create_object_with_id(
            PROFILE_ID,
            PERSONAL,
            ObjectType::Custom("profile".into()),
            &self.display_name,
            None,
        )?;
        self.vault.set_property_value(
            PROFILE_ID,
            "picture",
            PropertyValue::Text(self.display_picture.clone()),
            true,
        )?;
        seed_search_corpus(&self.vault, PERSONAL)?;
        Ok(())
    }

    fn named_space(
        &self,
        name: &str,
    ) -> Result<crate::types::SpaceConfig, VaultError> {
        if let Some(existing) = self
            .vault
            .list_spaces()?
            .into_iter()
            .find(|space| space.name == name)
        {
            return Ok(existing);
        }
        self.vault.create_space(name, true)
    }

    fn sidebar_hidden(&self) -> bool {
        self.sidebar_auto_hide && !self.pointer_inside_sidebar
    }

    fn act_sidebar(&mut self, n: u8) -> Result<(), VaultError> {
        match n % 3 {
            1 => {
                self.sidebar_auto_hide = true;
                self.pointer_inside_sidebar = true;
            }
            2 => {
                self.pointer_inside_sidebar = false;
            }
            _ => {
                self.sidebar_auto_hide = false;
                self.pointer_inside_sidebar = true;
            }
        }
        Ok(())
    }

    fn act_profile(&mut self, n: u8) -> Result<(), VaultError> {
        match n % 2 {
            1 => {
                self.display_name = "Ada Lovelace".to_string();
                self.display_picture = "ada.png".to_string();
            }
            _ => {
                self.display_name = "Central Owner".to_string();
                self.display_picture = "avatar-default.png".to_string();
            }
        }
        self.vault.set_property_value(
            PROFILE_ID,
            "title",
            PropertyValue::Text(self.display_name.clone()),
            true,
        )?;
        self.vault.set_property_value(
            PROFILE_ID,
            "picture",
            PropertyValue::Text(self.display_picture.clone()),
            true,
        )?;
        let doc = self
            .vault
            .get_object(PROFILE_ID)?
            .ok_or_else(|| VaultError::ObjectNotFound(PROFILE_ID.into()))?;
        if doc.title() != self.display_name {
            return Err(VaultError::InvalidInput(
                "profile object title did not update".into(),
            ));
        }
        Ok(())
    }

    fn act_storage(&mut self, n: u8) -> Result<(), VaultError> {
        let used = self.storage_used.entry(self.alpha_id.clone()).or_insert(0);
        *used = match n % 3 {
            1 => 80,
            2 => 95,
            _ => 42,
        };
        Ok(())
    }

    fn storage_label(&self) -> String {
        let used = self.storage_used.get(&self.alpha_id).copied().unwrap_or(0);
        let warn = u8::from(used * 100 / self.storage_budget >= 75);
        format!(
            "space:{}|used:{used}|budget:{}|warn:{warn}|beta:{}",
            self.alpha_name,
            self.storage_budget,
            self.storage_used.get(&self.beta_id).copied().unwrap_or(0)
        )
    }

    fn act_vault_folder(&mut self) -> Result<(), VaultError> {
        let next = self.root.join("vault-relocated");
        if next.exists() {
            fs::remove_dir_all(&next)?;
        }
        copy_dir_recursive(&self.vault_folder, &next)?;
        // Drop the old handle by reopening at the new path.
        self.vault = VaultManager::init_or_load(&next)?;
        self.vault_folder = next;
        self.relocated = true;
        Ok(())
    }

    fn count_objects(&self) -> Result<usize, VaultError> {
        let mut total = 0;
        for space in self.vault.list_spaces()? {
            total += self
                .vault
                .query_objects(
                    &space.space_id,
                    None,
                    &[],
                    Some(&QueryCapability::owner()),
                )?
                .len();
        }
        Ok(total)
    }

    fn act_local_only(&mut self, n: u8) -> Result<(), VaultError> {
        match n % 3 {
            1 => {
                self.local_only_confirm_pending = true;
                self.local_only = false;
            }
            2 => {
                if self.local_only_confirm_pending {
                    self.local_only = true;
                    self.local_only_confirm_pending = false;
                }
            }
            _ => {
                self.local_only = false;
                self.local_only_confirm_pending = false;
            }
        }
        Ok(())
    }

    fn act_pin(&mut self, n: u8) -> Result<(), VaultError> {
        match n % 4 {
            1 => {
                self.pin = "2468".to_string();
                self.key_store.set_pin(&self.pin)?;
                self.pin_unlocked = true;
                self.rebooted = false;
            }
            2 => {
                // Simulate reboot: PIN remains in OS key store, vault locked.
                self.rebooted = true;
                self.pin_unlocked = false;
                let stored = self.key_store.get_pin()?.unwrap_or_default();
                if stored != self.pin {
                    return Err(VaultError::InvalidInput(
                        "PIN missing from OS key store after reboot".into(),
                    ));
                }
            }
            3 => {
                let stored = self.key_store.get_pin()?.unwrap_or_default();
                if stored == self.pin && stored.chars().all(|c| c.is_ascii_digit()) {
                    self.pin_unlocked = true;
                }
            }
            _ => {
                self.pin.clear();
                self.key_store.clear_pin()?;
                self.pin_unlocked = true;
                self.rebooted = false;
            }
        }
        Ok(())
    }

    fn act_update(&mut self, n: u8) -> Result<(), VaultError> {
        match n % 3 {
            1 => {
                // Download while vault is locked (before unlock).
                self.pin_unlocked = false;
                self.update_downloaded = true;
            }
            2 => {
                self.pin_unlocked = true;
                self.update_notice = false;
            }
            _ => {
                self.update_notice = true;
                self.update_downloaded = false;
                self.pin_unlocked = true;
            }
        }
        Ok(())
    }

    fn act_shortcuts(&mut self, n: u8) -> Result<(), VaultError> {
        match n % 3 {
            1 => {
                self.custom_shortcuts = vec![CustomShortcut {
                    action: "open-settings".into(),
                    keys: "Ctrl+,".into(),
                }];
                self.shortcut_conflict = false;
            }
            2 => {
                // Claim the same keys as a system shortcut → conflict prompt.
                self.custom_shortcuts = vec![CustomShortcut {
                    action: "focus-editor".into(),
                    keys: "Ctrl+K".into(),
                }];
                self.shortcut_conflict = SYSTEM_SHORTCUTS
                    .iter()
                    .any(|(_, keys)| *keys == "Ctrl+K");
            }
            _ => {
                self.custom_shortcuts.clear();
                self.shortcut_conflict = false;
            }
        }
        Ok(())
    }

    fn shortcuts_label(&self) -> String {
        let custom = self
            .custom_shortcuts
            .iter()
            .map(|row| format!("{}={}", row.action, row.keys))
            .collect::<Vec<_>>()
            .join(",");
        let system_fixed = SYSTEM_SHORTCUTS
            .iter()
            .all(|(action, keys)| {
                !self
                    .custom_shortcuts
                    .iter()
                    .any(|row| row.action == *action && row.keys != *keys)
            });
        format!(
            "custom:{custom}|conflict:{}|system-fixed:{}",
            u8::from(self.shortcut_conflict),
            u8::from(system_fixed)
        )
    }

    fn act_search(&mut self, n: u8) -> Result<(), VaultError> {
        self.settings_opened_from_search = false;
        match n % 5 {
            1 => {
                // Partial word in body.
                self.search = FullerSearchQuery {
                    text: "zeph".into(),
                    type_filter: None,
                    property_key: None,
                    property_value: None,
                    open_settings: false,
                };
            }
            2 => {
                // Non-Latin text + collapsed toggle body.
                self.search = FullerSearchQuery {
                    text: "مرحبا".into(),
                    type_filter: None,
                    property_key: None,
                    property_value: None,
                    open_settings: false,
                };
            }
            3 => {
                // Type + property filters.
                self.search = FullerSearchQuery {
                    text: "garden".into(),
                    type_filter: Some("note".into()),
                    property_key: Some("tags".into()),
                    property_value: Some("flora".into()),
                    open_settings: false,
                };
            }
            4 => {
                self.search = FullerSearchQuery {
                    text: "settings".into(),
                    type_filter: None,
                    property_key: None,
                    property_value: None,
                    open_settings: true,
                };
                self.settings_opened_from_search = true;
            }
            _ => {
                self.search = FullerSearchQuery::default();
                self.search_hits.clear();
                return Ok(());
            }
        }
        self.search_hits = run_fuller_search(
            &self.vault,
            PERSONAL,
            &self.search,
            &QueryCapability::owner(),
        )?;
        Ok(())
    }

    fn search_label(&self) -> String {
        if self.search.text.is_empty() && !self.settings_opened_from_search {
            return "query:|hits:0|partial:0|non-latin:0|collapsed:0|type:|property:|settings:0"
                .into();
        }
        let partial = u8::from(self.search.text.chars().count() < 5 && !self.search.text.is_empty());
        let non_latin = u8::from(self.search.text.chars().any(|c| !c.is_ascii()));
        let collapsed = u8::from(
            self.search_hits
                .iter()
                .any(|hit| hit.source == "collapsed-toggle"),
        );
        let type_f = self.search.type_filter.clone().unwrap_or_default();
        let prop = match (
            &self.search.property_key,
            &self.search.property_value,
        ) {
            (Some(k), Some(v)) => format!("{k}={v}"),
            _ => String::new(),
        };
        let titles = self
            .search_hits
            .iter()
            .map(|hit| hit.title.as_str())
            .collect::<Vec<_>>()
            .join(",");
        format!(
            "query:{}|hits:{}|partial:{partial}|non-latin:{non_latin}|collapsed:{collapsed}|type:{type_f}|property:{prop}|settings:{}|titles:{titles}",
            self.search.text,
            self.search_hits.len(),
            u8::from(self.settings_opened_from_search),
        )
    }

    fn act_local_key(&mut self, n: u8) -> Result<(), VaultError> {
        match n % 3 {
            1 => {
                let key = self.vault.create_local_api_key(
                    &[self.alpha_id.clone()],
                    LocalApiKeyAccess::ReadWrite,
                )?;
                self.last_key_actions = self.probe_key_actions(&key)?;
                self.api_key = Some(key);
            }
            2 => {
                let Some(key) = self.api_key.clone() else {
                    return Ok(());
                };
                // Re-probe after granting only Alpha — Beta must stay denied.
                self.last_key_actions = self.probe_key_actions(&key)?;
            }
            _ => {
                self.api_key = None;
                self.last_key_actions.clear();
            }
        }
        Ok(())
    }

    fn probe_key_actions(&self, key: &LocalApiKey) -> Result<String, VaultError> {
        let object = perform_shell_action(
            &self.vault,
            key,
            &self.alpha_id,
            ShellActionKind::Object,
        )?;
        let view = perform_shell_action(
            &self.vault,
            key,
            &self.alpha_id,
            ShellActionKind::View,
        )?;
        let chat = perform_shell_action(
            &self.vault,
            key,
            &self.alpha_id,
            ShellActionKind::Chat,
        )?;
        let widget = perform_shell_action(
            &self.vault,
            key,
            &self.alpha_id,
            ShellActionKind::Widget,
        )?;
        let other = perform_shell_action(
            &self.vault,
            key,
            &self.beta_id,
            ShellActionKind::Object,
        )?;
        Ok(format!(
            "object:{object}|view:{view}|chat:{chat}|widget:{widget}|other:{other}|spaces:{}",
            self.alpha_name
        ))
    }
}

fn copy_dir_recursive(from: &Path, to: &Path) -> Result<(), VaultError> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir_recursive(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn shl_set_250_202_pin_lives_in_os_key_store() {
        let dir = tempdir().unwrap();
        let mut session = Sprint30Session::open(dir.path()).unwrap();
        session.act("SHL.SET.250.202.DSK").unwrap();
        let label = session.label("SHL.SET.250.202.DSK").unwrap();
        assert!(label.contains("pin-set:1"), "{label}");
        assert!(label.contains("store:os-key"), "{label}");
        session.act("SHL.SET.250.202.DSK").unwrap();
        let locked = session.label("SHL.SET.250.202.DSK").unwrap();
        assert!(locked.contains("required-after-reboot:1"), "{locked}");
        assert!(locked.contains("unlocked:0"), "{locked}");
    }
}
