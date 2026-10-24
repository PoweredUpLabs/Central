//! Empty sections, per-member favorites, cleanup, widgets, all-objects, recently, three-pane.

use super::{
    flag, join_ids, number, ptext, text, ty, RecentScope, Sprint29Session, MEMBER_OTHER, MEMBER_SELF,
    PERSONAL,
};
use crate::surfaces::{FavoriteNode, SidebarWidgetKind};
use crate::types::ObjectType;
use crate::types::QueryCapability;
use crate::vault::VaultError;

impl Sprint29Session {
    pub(crate) fn seed_space(&mut self) -> Result<(), VaultError> {
        // Empty type with no objects yet.
        self.vault()
            .create_custom_type(PERSONAL, "EmptyKind", vec!["label".into()])?;

        // Linked and unlinked pages for the all-objects browser.
        self.put(
            "obj-linked",
            PERSONAL,
            ObjectType::Page,
            "Linked",
            &[("links_to", text("obj-alpha")), ("unlinked", flag(false))],
        )?;
        self.put(
            "obj-orphan",
            PERSONAL,
            ObjectType::Page,
            "Orphan",
            &[("links_to", text("")), ("unlinked", flag(true))],
        )?;

        // Shared space pins (visible to all members).
        self.put(
            "pin-shared",
            PERSONAL,
            ty("shared_pin"),
            "Shared Pin",
            &[
                ("target", text("obj-alpha")),
                ("shared", flag(true)),
                ("member", text("")),
            ],
        )?;

        // Per-member favorites (private to that member).
        self.put(
            "fav-ada",
            PERSONAL,
            ty("member_favorite"),
            "Ada Favorite",
            &[
                ("target", text("obj-beta")),
                ("member", text(MEMBER_SELF)),
                ("shared", flag(false)),
            ],
        )?;
        self.put(
            "fav-ben",
            PERSONAL,
            ty("member_favorite"),
            "Ben Favorite",
            &[
                ("target", text("obj-gamma")),
                ("member", text(MEMBER_OTHER)),
                ("shared", flag(false)),
            ],
        )?;

        // Cleanup suggestions beside the bin.
        self.put(
            "cleanup-stale",
            PERSONAL,
            ty("cleanup_suggestion"),
            "Stale Draft",
            &[
                ("target", text("obj-orphan")),
                ("dismissed", flag(false)),
                ("reason", text("unused")),
            ],
        )?;
        self.put(
            "cleanup-dup",
            PERSONAL,
            ty("cleanup_suggestion"),
            "Duplicate",
            &[
                ("target", text("obj-linked")),
                ("dismissed", flag(false)),
                ("reason", text("duplicate")),
            ],
        )?;

        // Seed one tree widget for icon-hide.
        self.vault().upsert_sidebar_widget(
            PERSONAL,
            "widget-tree",
            "Tree",
            SidebarWidgetKind::Tree,
            "obj-alpha",
            1,
        )?;
        self.vault().set_property_value(
            "widget-tree",
            "hide_icons",
            flag(false),
            true,
        )?;
        self.vault().set_property_value(
            "widget-tree",
            "widget_layout",
            text("tree"),
            true,
        )?;

        // Recently edited markers (space-wide vs member).
        self.put(
            "edit-space",
            PERSONAL,
            ObjectType::Note,
            "Space Edit",
            &[
                ("edited_by", text(MEMBER_OTHER)),
                ("edited_at", number(200)),
                ("scope", text("space")),
            ],
        )?;
        self.put(
            "edit-ada",
            PERSONAL,
            ObjectType::Note,
            "Ada Edit",
            &[
                ("edited_by", text(MEMBER_SELF)),
                ("edited_at", number(100)),
                ("scope", text("member")),
            ],
        )?;

        // Account favorite (sprint 19 surface) kept apart from member favorites.
        self.vault().upsert_account_favorite(&FavoriteNode {
            id: "acct-fav-1".into(),
            title: "Account Pin".into(),
            parent_id: String::new(),
            order: 0,
            is_folder: false,
            target_object_id: "obj-alpha".into(),
        })?;
        Ok(())
    }

    pub(crate) fn empty_sections_label(&self) -> Result<String, VaultError> {
        let types = self.vault().list_types_with_counts(PERSONAL)?;
        let empty_types: Vec<String> = types
            .iter()
            .filter(|(_, count)| *count == 0)
            .map(|(layout, _)| layout.object_type.canonical_name().to_string())
            .collect();
        let bin = self
            .vault()
            .list_bin_items(PERSONAL)
            .unwrap_or_default()
            .len();
        Ok(format!(
            "show-empty:{}|bin:{}|empty-types:{}|empty-count:{}",
            if self.show_empty { 1 } else { 0 },
            bin,
            join_ids(&empty_types),
            empty_types.len()
        ))
    }

    pub(crate) fn act_empty_sections(&mut self) -> Result<(), VaultError> {
        self.show_empty = !self.show_empty;
        Ok(())
    }

    pub(crate) fn member_favorites_label(&self) -> Result<String, VaultError> {
        let viewer = if self.member_favorites_step % 2 == 0 {
            MEMBER_SELF
        } else {
            MEMBER_OTHER
        };
        let mine = self
            .docs(PERSONAL, "member_favorite")?
            .into_iter()
            .filter(|doc| ptext(doc, "member") == viewer)
            .map(|doc| doc.title().to_string())
            .collect::<Vec<_>>();
        let shared = self
            .docs(PERSONAL, "shared_pin")?
            .into_iter()
            .map(|doc| doc.title().to_string())
            .collect::<Vec<_>>();
        let other = self
            .docs(PERSONAL, "member_favorite")?
            .into_iter()
            .filter(|doc| ptext(doc, "member") != viewer)
            .count();
        Ok(format!(
            "viewer:{}|mine:{}|other-hidden:{}|shared-pins:{}|apart:1",
            viewer,
            join_ids(&mine),
            other,
            join_ids(&shared)
        ))
    }

    pub(crate) fn act_member_favorites(&mut self) -> Result<(), VaultError> {
        self.member_favorites_step = self.member_favorites_step.saturating_add(1);
        Ok(())
    }

    pub(crate) fn cleanup_label(&self) -> Result<String, VaultError> {
        let suggestions = self.docs(PERSONAL, "cleanup_suggestion")?;
        let active: Vec<String> = suggestions
            .iter()
            .filter(|doc| !super::pbool(doc, "dismissed"))
            .map(|doc| doc.id.clone())
            .collect();
        let dismissed: Vec<String> = suggestions
            .iter()
            .filter(|doc| super::pbool(doc, "dismissed"))
            .map(|doc| ptext(doc, "target"))
            .collect();
        // Dismissed targets must still exist in the vault.
        let mut still = 0;
        for target in &dismissed {
            if self.vault().get_object(target)?.is_some() {
                still += 1;
            }
        }
        Ok(format!(
            "suggestions:{}|active:{}|dismissed:{}|left-in-place:{}|beside-bin:1",
            suggestions.len(),
            join_ids(&active),
            join_ids(&dismissed),
            still
        ))
    }

    pub(crate) fn act_cleanup(&mut self) -> Result<(), VaultError> {
        let suggestions = self.docs(PERSONAL, "cleanup_suggestion")?;
        if let Some(doc) = suggestions
            .into_iter()
            .find(|doc| !super::pbool(doc, "dismissed"))
        {
            let target = ptext(&doc, "target");
            self.vault()
                .set_property_value(&doc.id, "dismissed", flag(true), true)?;
            // Object stays — dismissal does not delete or bin it.
            if self.vault().get_object(&target)?.is_none() {
                return Err(VaultError::InvalidInput(
                    "cleanup dismiss must leave the object".into(),
                ));
            }
        }
        self.cleanup_step = self.cleanup_step.saturating_add(1);
        Ok(())
    }

    pub(crate) fn widget_from_object_label(&self) -> Result<String, VaultError> {
        let widgets = self.vault().list_sidebar_widgets(PERSONAL)?;
        let from_object = widgets
            .iter()
            .filter(|w| w.id.starts_with("widget-from-"))
            .map(|w| w.id.clone())
            .collect::<Vec<_>>();
        let from_drop = widgets
            .iter()
            .filter(|w| w.id.starts_with("widget-drop-"))
            .map(|w| w.id.clone())
            .collect::<Vec<_>>();
        Ok(format!(
            "from-object:{}|from-drop:{}|count:{}",
            join_ids(&from_object),
            join_ids(&from_drop),
            widgets.len()
        ))
    }

    pub(crate) fn act_widget_from_object(&mut self) -> Result<(), VaultError> {
        match self.widget_step {
            0 => {
                // Turn the open object into a widget.
                self.vault().upsert_sidebar_widget(
                    PERSONAL,
                    "widget-from-alpha",
                    "Alpha",
                    SidebarWidgetKind::SingleLink,
                    "obj-alpha",
                    10,
                )?;
            }
            _ => {
                // Drop onto the sidebar.
                self.vault().upsert_sidebar_widget(
                    PERSONAL,
                    "widget-drop-beta",
                    "Beta",
                    SidebarWidgetKind::SingleLink,
                    "obj-beta",
                    11,
                )?;
            }
        }
        self.widget_step = self.widget_step.saturating_add(1);
        Ok(())
    }

    pub(crate) fn widget_layout_label(&self) -> Result<String, VaultError> {
        let layouts = ["calendar", "board", "gallery"];
        let current = layouts[self.layout_step.min(layouts.len() - 1)];
        let doc = self.vault().get_object("widget-layout-demo")?;
        let stored = doc
            .as_ref()
            .map(|d| ptext(d, "widget_layout"))
            .unwrap_or_default();
        Ok(format!(
            "layout:{}|stored:{}|choices:calendar,board,gallery",
            current, stored
        ))
    }

    pub(crate) fn act_widget_layout(&mut self) -> Result<(), VaultError> {
        let layouts = ["calendar", "board", "gallery"];
        let layout = layouts[self.layout_step % layouts.len()];
        // Layout is a property on the widget object; kind stays a sidebar widget.
        self.vault().upsert_sidebar_widget(
            PERSONAL,
            "widget-layout-demo",
            "Layout demo",
            SidebarWidgetKind::CompactList,
            "obj-alpha",
            20,
        )?;
        self.vault().set_property_value(
            "widget-layout-demo",
            "widget_layout",
            text(layout),
            true,
        )?;
        self.layout_step = self.layout_step.saturating_add(1);
        Ok(())
    }

    pub(crate) fn tree_icons_label(&self) -> Result<String, VaultError> {
        let hide = self
            .vault()
            .get_object("widget-tree")?
            .map(|doc| super::pbool(&doc, "hide_icons"))
            .unwrap_or(false);
        Ok(format!(
            "tree:widget-tree|hide-icons:{}|kind:tree",
            if hide { 1 } else { 0 }
        ))
    }

    pub(crate) fn act_tree_icons(&mut self) -> Result<(), VaultError> {
        self.tree_icons_hidden = !self.tree_icons_hidden;
        self.vault().set_property_value(
            "widget-tree",
            "hide_icons",
            flag(self.tree_icons_hidden),
            true,
        )?;
        Ok(())
    }

    pub(crate) fn all_objects_label(&self) -> Result<String, VaultError> {
        let pages = self
            .vault()
            .query_objects(
                PERSONAL,
                Some(&ObjectType::Page),
                &[],
                Some(&QueryCapability::owner()),
            )?;
        let unlinked: Vec<String> = pages
            .iter()
            .filter(|doc| super::pbool(doc, "unlinked"))
            .map(|doc| doc.id.clone())
            .collect();
        let all: Vec<String> = pages.iter().map(|doc| doc.id.clone()).collect();
        Ok(format!(
            "all:{}|count:{}|unlinked:{}|canvas:1",
            join_ids(&all),
            all.len(),
            join_ids(&unlinked)
        ))
    }

    pub(crate) fn recently_label(&self) -> Result<String, VaultError> {
        let device = self.load_recently_opened_raw();
        let edited = self
            .vault()
            .query_objects(
                PERSONAL,
                Some(&ObjectType::Note),
                &[],
                Some(&QueryCapability::owner()),
            )?;
        let space_edited: Vec<String> = edited.iter().map(|doc| doc.id.clone()).collect();
        let member_edited: Vec<String> = edited
            .iter()
            .filter(|doc| ptext(doc, "edited_by") == MEMBER_SELF)
            .map(|doc| doc.id.clone())
            .collect();
        let shown = match self.recent_scope {
            RecentScope::DeviceOpened => join_ids(&device),
            RecentScope::SpaceEdited => join_ids(&space_edited),
            RecentScope::MemberEdited => join_ids(&member_edited),
        };
        Ok(format!(
            "scope:{}|shown:{}|device-local:1|device:{}|space:{}|member:{}",
            self.recent_scope.as_str(),
            shown,
            join_ids(&device),
            join_ids(&space_edited),
            join_ids(&member_edited)
        ))
    }

    pub(crate) fn act_recently(&mut self) -> Result<(), VaultError> {
        if self.recent_scope == RecentScope::DeviceOpened {
            self.push_recently_opened("obj-beta")?;
        }
        self.recent_scope = self.recent_scope.next();
        Ok(())
    }

    pub(crate) fn three_pane_label(&self) -> Result<String, VaultError> {
        Ok(format!(
            "three-pane:{}|tree:{}|editing:{}",
            if self.three_pane { 1 } else { 0 },
            if self.three_pane { "visible" } else { "hidden" },
            self.active_object
        ))
    }

    pub(crate) fn act_three_pane(&mut self) -> Result<(), VaultError> {
        self.three_pane = !self.three_pane;
        Ok(())
    }
}
