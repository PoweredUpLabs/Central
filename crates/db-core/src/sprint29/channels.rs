//! Channel rail pins, notifications, contact book, and the sandbox space.

use super::{
    flag, join_ids, ptext, text, ty, Sprint29Session, MEMBER_OTHER, MEMBER_SELF, PERSONAL,
    SANDBOX_MARKER,
};
use crate::types::{ObjectType, UcanMemberCapability};
use crate::vault::VaultError;

impl Sprint29Session {
    pub(crate) fn seed_channels(&mut self) -> Result<(), VaultError> {
        let sandbox = self.vault().create_space("Sandbox", true)?;
        self.sandbox_space = sandbox.space_id.clone();
        self.put(
            "sandbox-marker",
            &self.sandbox_space.clone(),
            ty("space_kind"),
            "Sandbox",
            &[
                ("kind", text(SANDBOX_MARKER)),
                ("user_created", flag(false)),
                ("first_launch", flag(true)),
            ],
        )?;
        self.put(
            "sandbox-welcome",
            &self.sandbox_space.clone(),
            ObjectType::Page,
            "Welcome to Sandbox",
            &[("body", text("try things here"))],
        )?;

        // User-created space stays separate from the sandbox.
        let user = self.vault().create_space("Field Notes", true)?;
        self.user_space = user.space_id.clone();
        self.put(
            "user-space-marker",
            &self.user_space.clone(),
            ty("space_kind"),
            "Field Notes",
            &[
                ("kind", text("user")),
                ("user_created", flag(true)),
                ("first_launch", flag(false)),
            ],
        )?;

        self.work_space = PERSONAL.to_string();
        self.pinned_spaces = vec![
            self.work_space.clone(),
            self.user_space.clone(),
            self.sandbox_space.clone(),
        ];

        // Notifications live as vault objects; badge/background stay host-visible.
        self.put(
            "notif-1",
            PERSONAL,
            ty("notification"),
            "Mention",
            &[
                ("body", text("Ada mentioned you")),
                ("read", flag(false)),
                ("space_id", text(PERSONAL)),
            ],
        )?;
        self.put(
            "notif-2",
            PERSONAL,
            ty("notification"),
            "Reply",
            &[
                ("body", text("Ben replied")),
                ("read", flag(false)),
                ("space_id", text(&self.user_space)),
            ],
        )?;
        self.dock_badge = 2;

        // Contact profiles reachable across spaces (UCAN-addressable people).
        self.put(
            "contact-ada",
            PERSONAL,
            ObjectType::Person,
            "Ada",
            &[
                ("member", text(MEMBER_SELF)),
                ("spaces", text(&format!("{},{}", PERSONAL, self.user_space))),
                ("reachable", flag(true)),
            ],
        )?;
        self.put(
            "contact-ben",
            &self.user_space.clone(),
            ObjectType::Person,
            "Ben",
            &[
                ("member", text(MEMBER_OTHER)),
                ("spaces", text(&format!("{},{}", self.user_space, PERSONAL))),
                ("reachable", flag(true)),
            ],
        )?;
        self.vault().invite_space_member(
            &self.user_space.clone(),
            MEMBER_OTHER,
            "ben-contact-pubkey",
            UcanMemberCapability::Read,
        )?;
        Ok(())
    }

    pub(crate) fn channel_pins_label(&self) -> Result<String, VaultError> {
        let pinned = join_ids(&self.pinned_spaces);
        let shortcut = if self.shortcut_slot == 0 {
            String::new()
        } else {
            self.pinned_spaces
                .get(self.shortcut_slot - 1)
                .cloned()
                .unwrap_or_default()
        };
        Ok(format!(
            "pinned:{}|shortcut:{}|slot:{}|top:{}",
            pinned,
            shortcut,
            self.shortcut_slot,
            self.pinned_spaces.first().cloned().unwrap_or_default()
        ))
    }

    pub(crate) fn act_channel_pins(&mut self) -> Result<(), VaultError> {
        // First click pins user space to top; later clicks cycle shortcuts 1..9.
        if self.shortcut_slot == 0 {
            if let Some(pos) = self
                .pinned_spaces
                .iter()
                .position(|id| id == &self.user_space)
            {
                let space = self.pinned_spaces.remove(pos);
                self.pinned_spaces.insert(0, space);
            }
            self.shortcut_slot = 1;
            self.last_space = self.pinned_spaces[0].clone();
            return Ok(());
        }
        self.shortcut_slot = if self.shortcut_slot >= 9 {
            1
        } else {
            self.shortcut_slot + 1
        };
        if let Some(space) = self.pinned_spaces.get(self.shortcut_slot - 1).cloned() {
            self.last_space = space;
        }
        Ok(())
    }

    pub(crate) fn notifications_label(&self) -> Result<String, VaultError> {
        let inbox = self.docs(PERSONAL, "notification")?;
        let unread = inbox
            .iter()
            .filter(|doc| !super::pbool(doc, "read"))
            .count();
        Ok(format!(
            "inbox:{}|unread:{}|badge:{}|background:{}|alert:{}",
            inbox.len(),
            unread,
            self.dock_badge,
            if self.background { 1 } else { 0 },
            if self.background && unread > 0 { 1 } else { 0 }
        ))
    }

    pub(crate) fn act_notifications(&mut self) -> Result<(), VaultError> {
        if !self.background {
            self.background = true;
            return Ok(());
        }
        // Open inbox: mark first unread as read and refresh dock badge.
        let inbox = self.docs(PERSONAL, "notification")?;
        if let Some(doc) = inbox.into_iter().find(|doc| !super::pbool(doc, "read")) {
            self.vault()
                .set_property_value(&doc.id, "read", flag(true), true)?;
        }
        let unread = self
            .docs(PERSONAL, "notification")?
            .into_iter()
            .filter(|doc| !super::pbool(doc, "read"))
            .count() as i64;
        self.dock_badge = unread;
        Ok(())
    }

    pub(crate) fn contact_book_label(&self) -> Result<String, VaultError> {
        let mut contacts = self.docs_any(PERSONAL)?;
        contacts.extend(self.docs_any(&self.user_space)?);
        contacts.retain(|doc| matches!(doc.object_type, ObjectType::Person));
        contacts.sort_by(|a, b| a.title().cmp(b.title()));
        let names: Vec<String> = contacts
            .iter()
            .map(|doc| doc.title().to_string())
            .collect();
        let spaces: Vec<String> = contacts
            .iter()
            .map(|doc| ptext(doc, "spaces"))
            .collect();
        let reachable = contacts
            .iter()
            .filter(|doc| super::pbool(doc, "reachable"))
            .count();
        Ok(format!(
            "contacts:{}|names:{}|cross-space:{}|reachable:{}",
            names.len(),
            join_ids(&names),
            spaces.iter().any(|s| s.contains(',')),
            reachable
        ))
    }

    pub(crate) fn sandbox_label(&self) -> Result<String, VaultError> {
        let marker = self.must("sandbox-marker")?;
        let user = self.must("user-space-marker")?;
        let spaces = self.vault().list_spaces()?;
        let sandbox_listed = spaces.iter().any(|s| s.space_id == self.sandbox_space);
        let user_listed = spaces.iter().any(|s| s.space_id == self.user_space);
        Ok(format!(
            "sandbox:{}|kind:{}|user-created-sandbox:{}|user-space:{}|user-created:{}|separate:{}|first-launch:{}",
            self.sandbox_space,
            ptext(&marker, "kind"),
            if super::pbool(&marker, "user_created") { 1 } else { 0 },
            self.user_space,
            if super::pbool(&user, "user_created") { 1 } else { 0 },
            if sandbox_listed && user_listed && self.sandbox_space != self.user_space {
                1
            } else {
                0
            },
            if super::pbool(&marker, "first_launch") { 1 } else { 0 }
        ))
    }

    pub(crate) fn act_sandbox(&mut self) -> Result<(), VaultError> {
        // Opening a user space must not convert or merge the sandbox.
        self.last_space = self.user_space.clone();
        let sandbox = self.must("sandbox-marker")?;
        if ptext(&sandbox, "kind") != SANDBOX_MARKER {
            return Err(VaultError::InvalidInput(
                "sandbox marker was overwritten".into(),
            ));
        }
        if self.sandbox_space == self.user_space {
            return Err(VaultError::InvalidInput(
                "sandbox must stay separate from user spaces".into(),
            ));
        }
        Ok(())
    }
}
