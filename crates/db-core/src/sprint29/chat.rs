//! Chat pin/forward/code/attachments and object discussion apart from Space conversation.

use super::{flag, join_ids, number, ptext, text, ty, Sprint29Session, PERSONAL};
use crate::types::{ObjectType, QueryCapability};
use crate::vault::{VaultError, SPACE_CONVERSATION_ROLE};

impl Sprint29Session {
    pub(crate) fn seed_chat(&mut self) -> Result<(), VaultError> {
        self.put(
            "conv-space",
            PERSONAL,
            ty("conversation"),
            "Space chat",
            &[
                ("kind", text("space")),
                ("role", text(SPACE_CONVERSATION_ROLE)),
            ],
        )?;
        self.put(
            "msg-chat-1",
            PERSONAL,
            ty("chat_message"),
            "Ship it",
            &[
                ("conversation_id", text("conv-space")),
                ("author", text("Ada")),
                ("body", text("Ship it")),
                ("pinned", flag(false)),
                ("forwarded_to", text("")),
                ("posted_at", number(10)),
            ],
        )?;
        self.put(
            "file-chat-a",
            PERSONAL,
            ObjectType::File,
            "spec.pdf",
            &[("conversation_id", text("conv-space"))],
        )?;
        self.put(
            "file-chat-b",
            PERSONAL,
            ObjectType::File,
            "notes.txt",
            &[("conversation_id", text("conv-space"))],
        )?;
        self.put(
            "msg-chat-attach",
            PERSONAL,
            ty("chat_message"),
            "Files",
            &[
                ("conversation_id", text("conv-space")),
                ("author", text("Ben")),
                ("body", text("see files")),
                ("attachment_ids", text("file-chat-a,file-chat-b")),
                ("posted_at", number(20)),
            ],
        )?;
        self.put(
            "composer-space",
            PERSONAL,
            ty("chat_composer"),
            "Composer",
            &[
                ("conversation_id", text("conv-space")),
                ("mode", text("text")),
                ("draft", text("")),
            ],
        )?;

        // Object discussion is a separate thread on the object, not the space conversation.
        self.put(
            "disc-alpha",
            PERSONAL,
            ty("object_discussion"),
            "Alpha discussion",
            &[
                ("object_id", text("obj-alpha")),
                ("space_conversation", text("")),
                ("apart", flag(true)),
            ],
        )?;
        self.put(
            "disc-msg-1",
            PERSONAL,
            ty("discussion_message"),
            "Looks good",
            &[
                ("discussion_id", text("disc-alpha")),
                ("object_id", text("obj-alpha")),
                ("author", text("Ada")),
                ("body", text("Looks good")),
                ("reply_to", text("")),
                ("reaction", text("")),
                ("attachment", text("")),
                ("posted_at", number(1)),
            ],
        )?;
        Ok(())
    }

    pub(crate) fn chat_actions_label(&self) -> Result<String, VaultError> {
        let msg = self.must("msg-chat-1")?;
        let composer = self.must("composer-space")?;
        let attachments = ptext(&self.must("msg-chat-attach")?, "attachment_ids");
        Ok(format!(
            "pinned:{}|forwarded:{}|code:{}|downloaded:{}|attachments:{}",
            if super::pbool(&msg, "pinned") { 1 } else { 0 },
            ptext(&msg, "forwarded_to"),
            if self.composer_code || ptext(&composer, "mode") == "code" {
                1
            } else {
                0
            },
            join_ids(&self.downloaded),
            attachments
        ))
    }

    pub(crate) fn act_chat_actions(&mut self) -> Result<(), VaultError> {
        match self.chat_step {
            0 => {
                self.vault()
                    .set_property_value("msg-chat-1", "pinned", flag(true), true)?;
            }
            1 => {
                self.vault().set_property_value(
                    "msg-chat-1",
                    "forwarded_to",
                    text("conv-space"),
                    true,
                )?;
            }
            2 => {
                self.composer_code = true;
                self.vault()
                    .set_property_value("composer-space", "mode", text("code"), true)?;
                self.vault().set_property_value(
                    "composer-space",
                    "draft",
                    text("fn main() {}"),
                    true,
                )?;
            }
            3 => {
                self.downloaded = vec!["file-chat-a".into()];
            }
            _ => {
                self.downloaded = vec!["file-chat-a".into(), "file-chat-b".into()];
            }
        }
        self.chat_step = self.chat_step.saturating_add(1);
        Ok(())
    }

    pub(crate) fn object_discussion_label(&self) -> Result<String, VaultError> {
        let discussion = self.must("disc-alpha")?;
        let messages = self.docs(PERSONAL, "discussion_message")?;
        let replies = messages
            .iter()
            .filter(|doc| !ptext(doc, "reply_to").is_empty())
            .count();
        let reactions = messages
            .iter()
            .filter(|doc| !ptext(doc, "reaction").is_empty())
            .count();
        let attachments = messages
            .iter()
            .filter(|doc| !ptext(doc, "attachment").is_empty())
            .count();
        // Prove space conversation is a different object and role.
        let space_conv = self
            .vault()
            .query_objects(
                PERSONAL,
                Some(&ty("conversation")),
                &[],
                Some(&QueryCapability::owner()),
            )?
            .into_iter()
            .filter(|doc| ptext(doc, "role") == SPACE_CONVERSATION_ROLE)
            .map(|doc| doc.id)
            .collect::<Vec<_>>();
        Ok(format!(
            "object:{}|discussion:{}|replies:{}|reactions:{}|attachments:{}|space-conv:{}|apart:{}",
            ptext(&discussion, "object_id"),
            discussion.id,
            replies,
            reactions,
            attachments,
            join_ids(&space_conv),
            if super::pbool(&discussion, "apart")
                && !space_conv.iter().any(|id| id == &discussion.id)
            {
                1
            } else {
                0
            }
        ))
    }

    pub(crate) fn act_object_discussion(&mut self) -> Result<(), VaultError> {
        match self.discussion_step {
            0 => {
                self.put(
                    "disc-msg-2",
                    PERSONAL,
                    ty("discussion_message"),
                    "Reply",
                    &[
                        ("discussion_id", text("disc-alpha")),
                        ("object_id", text("obj-alpha")),
                        ("author", text("Ben")),
                        ("body", text("Agreed")),
                        ("reply_to", text("disc-msg-1")),
                        ("reaction", text("")),
                        ("attachment", text("")),
                        ("posted_at", number(2)),
                    ],
                )?;
            }
            1 => {
                self.vault()
                    .set_property_value("disc-msg-1", "reaction", text("👍"), true)?;
            }
            _ => {
                self.put(
                    "file-disc-1",
                    PERSONAL,
                    ObjectType::File,
                    "sketch.png",
                    &[("discussion_id", text("disc-alpha"))],
                )?;
                self.vault().set_property_value(
                    "disc-msg-2",
                    "attachment",
                    text("file-disc-1"),
                    true,
                )?;
            }
        }
        self.discussion_step = self.discussion_step.saturating_add(1);
        Ok(())
    }
}
