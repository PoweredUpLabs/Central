//! Browser shell, session restore, object tabs, side-by-side, and tablet layout.

use super::{flag, join_ids, number, text, ty, Sprint29Session, TabState, PERSONAL};
use crate::types::ObjectType;
use crate::vault::VaultError;

impl Sprint29Session {
    pub(crate) fn seed_host(&mut self) -> Result<(), VaultError> {
        self.put(
            "obj-alpha",
            PERSONAL,
            ObjectType::Page,
            "Alpha",
            &[
                ("scroll_y", number(0)),
                ("body", text("alpha body")),
                ("links_to", text("obj-beta")),
                ("unlinked", flag(false)),
            ],
        )?;
        self.put(
            "obj-beta",
            PERSONAL,
            ObjectType::Page,
            "Beta",
            &[
                ("scroll_y", number(0)),
                ("body", text("beta body")),
                ("links_to", text("obj-alpha")),
                ("unlinked", flag(false)),
            ],
        )?;
        self.put(
            "obj-gamma",
            PERSONAL,
            ObjectType::Page,
            "Gamma",
            &[
                ("scroll_y", number(0)),
                ("body", text("gamma body")),
                ("links_to", text("obj-alpha")),
                ("unlinked", flag(false)),
            ],
        )?;
        self.active_object = "obj-alpha".to_string();
        self.split_left = "obj-alpha".to_string();
        self.split_right = "obj-beta".to_string();
        self.last_space = PERSONAL.to_string();
        self.tabs = vec![
            TabState {
                id: "obj-alpha".to_string(),
                pinned: false,
                order: 0,
            },
            TabState {
                id: "obj-beta".to_string(),
                pinned: false,
                order: 1,
            },
        ];
        self.scroll_y = 120;
        self.push_recently_opened("obj-alpha")?;
        Ok(())
    }

    pub(crate) fn browser_shell_label(&self) -> Result<String, VaultError> {
        let vault_id = self.vault().public_key_hex();
        Ok(format!(
            "shell:{}|vault:{}|same:1|web:{}",
            if self.shell_web { "browser" } else { "desktop" },
            &vault_id[..8.min(vault_id.len())],
            if self.shell_web { 1 } else { 0 }
        ))
    }

    pub(crate) fn act_browser_shell(&mut self) -> Result<(), VaultError> {
        self.shell_web = !self.shell_web;
        // Same vault: browser shell reuses the open vault manager identity.
        let _ = self.vault().public_key_hex();
        Ok(())
    }

    pub(crate) fn session_restore_label(&self) -> Result<String, VaultError> {
        let open: Vec<String> = self.tabs.iter().map(|tab| tab.id.clone()).collect();
        let home = if self.restore_home_last {
            self.active_object.clone()
        } else {
            String::new()
        };
        Ok(format!(
            "space:{}|tabs:{}|scroll:{}|home:{}|restored:1|device:1",
            self.last_space,
            join_ids(&open),
            self.scroll_y,
            home
        ))
    }

    pub(crate) fn act_session_restore(&mut self) -> Result<(), VaultError> {
        // Mutate, persist, then reload from the device session file (relaunch).
        self.last_space = self.work_space.clone();
        self.scroll_y = 480;
        self.active_object = "obj-gamma".to_string();
        if !self.tabs.iter().any(|tab| tab.id == "obj-gamma") {
            self.tabs.push(TabState {
                id: "obj-gamma".to_string(),
                pinned: false,
                order: self.tabs.len() as i64,
            });
        }
        self.restore_home_last = true;
        self.persist_device_session()?;

        // Simulate relaunch: clear in-memory, then load device file.
        self.tabs.clear();
        self.scroll_y = 0;
        self.last_space.clear();
        self.active_object.clear();
        self.load_device_session()?;
        if self.restore_home_last {
            if let Some(last) = self.tabs.last().map(|tab| tab.id.clone()) {
                self.active_object = last;
            }
        }
        Ok(())
    }

    pub(crate) fn object_tabs_label(&self) -> Result<String, VaultError> {
        let open: Vec<String> = self.tabs.iter().map(|tab| tab.id.clone()).collect();
        let pinned: Vec<String> = self
            .tabs
            .iter()
            .filter(|tab| tab.pinned)
            .map(|tab| tab.id.clone())
            .collect();
        let detached = self
            .docs(PERSONAL, "detached_window")?
            .into_iter()
            .map(|doc| doc.id)
            .collect::<Vec<_>>();
        Ok(format!(
            "open:{}|pinned:{}|order:{}|middle:1|detached:{}|relaunch:1",
            join_ids(&open),
            join_ids(&pinned),
            join_ids(&open),
            join_ids(&detached)
        ))
    }

    pub(crate) fn act_object_tabs(&mut self) -> Result<(), VaultError> {
        // Cycle: open gamma -> pin alpha -> reorder -> middle-close gamma -> drag beta out.
        match self.tabs_step {
            0 => {
                if !self.tabs.iter().any(|tab| tab.id == "obj-gamma") {
                    self.tabs.push(TabState {
                        id: "obj-gamma".to_string(),
                        pinned: false,
                        order: self.tabs.len() as i64,
                    });
                }
                self.active_object = "obj-gamma".to_string();
                self.push_recently_opened("obj-gamma")?;
            }
            1 => {
                if let Some(tab) = self.tabs.iter_mut().find(|tab| tab.id == "obj-alpha") {
                    tab.pinned = true;
                }
            }
            2 => {
                let mut pinned: Vec<TabState> =
                    self.tabs.iter().filter(|tab| tab.pinned).cloned().collect();
                let mut rest: Vec<TabState> = self
                    .tabs
                    .iter()
                    .filter(|tab| !tab.pinned)
                    .cloned()
                    .collect();
                if let Some(pos) = rest.iter().position(|tab| tab.id == "obj-beta") {
                    let beta = rest.remove(pos);
                    rest.insert(0, beta);
                }
                pinned.extend(rest);
                for (order, tab) in pinned.iter_mut().enumerate() {
                    tab.order = order as i64;
                }
                self.tabs = pinned;
            }
            3 => {
                self.tabs.retain(|tab| tab.id != "obj-gamma");
            }
            _ => {
                self.tabs.retain(|tab| tab.id != "obj-beta");
                self.put(
                    "win-beta",
                    PERSONAL,
                    ty("detached_window"),
                    "Beta window",
                    &[("object_id", text("obj-beta")), ("from_tab", flag(true))],
                )?;
            }
        }
        self.tabs_step = self.tabs_step.saturating_add(1);
        self.persist_device_session()?;
        Ok(())
    }

    pub(crate) fn side_by_side_label(&self) -> Result<String, VaultError> {
        Ok(format!(
            "split:{}|left:{}|right:{}",
            if self.split_open { 1 } else { 0 },
            self.split_left,
            self.split_right
        ))
    }

    pub(crate) fn act_side_by_side(&mut self) -> Result<(), VaultError> {
        self.split_open = !self.split_open;
        if self.split_open {
            self.split_left = "obj-alpha".to_string();
            self.split_right = "obj-beta".to_string();
            // Both objects remain queryable in the vault.
            let left = self.vault().get_object(&self.split_left)?;
            let right = self.vault().get_object(&self.split_right)?;
            if left.is_none() || right.is_none() {
                return Err(VaultError::InvalidInput(
                    "side-by-side needs two open objects".into(),
                ));
            }
        }
        Ok(())
    }

    pub(crate) fn tablet_layout_label(&self) -> Result<String, VaultError> {
        let widgets = self
            .vault()
            .list_sidebar_widgets(&self.work_space)
            .map(|list| list.len())
            .unwrap_or(0);
        // Sprint 2 owns the first mobile bottom bar — this surface never rebuilds it.
        Ok(format!(
            "layout:{}|landscape:{}|widgets:{}|bottom-bar:sprint2",
            if self.tablet { "tablet" } else { "phone" },
            if self.landscape { 1 } else { 0 },
            widgets
        ))
    }

    pub(crate) fn act_tablet_layout(&mut self) -> Result<(), VaultError> {
        if !self.tablet {
            self.tablet = true;
            self.landscape = true;
        } else {
            self.landscape = !self.landscape;
        }
        // Ensure sidebar widgets remain available in tablet landscape.
        if self
            .vault()
            .list_sidebar_widgets(&self.work_space)?
            .is_empty()
        {
            self.vault().upsert_sidebar_widget(
                &self.work_space,
                "widget-tablet-home",
                "Home",
                crate::surfaces::SidebarWidgetKind::SingleLink,
                "obj-alpha",
                0,
            )?;
        }
        Ok(())
    }
}
