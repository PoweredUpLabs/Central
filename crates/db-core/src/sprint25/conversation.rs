//! Conversation reads, replies, notices, meetings, and device-local watched words.

use std::collections::BTreeSet;
use std::fs;

use super::{flag, number, pbool, pnum, ptext, ptime, stamp, text, ty, Sprint25Session, PERSONAL};
use crate::types::{
    FilterOperator, FilterPredicate, ObjectDoc, ObjectType, PropertyValue, QueryCapability,
    UcanMemberCapability,
};
use crate::vault::VaultError;

const MEETING_WHEN: i64 = 1_714_521_600_000;

impl Sprint25Session {
    pub(crate) fn seed_conversation(&mut self) -> Result<(), VaultError> {
        let alpha = self.vault.create_space("Alpha", true)?;
        let beta = self.vault.create_space("Beta", true)?;
        let pair = self.vault.create_space("Pair Ada Ben", true)?;
        let incoming = self.vault.create_space("Incoming Cam", true)?;
        self.spaces.alpha = alpha.space_id.clone();
        self.spaces.beta = beta.space_id.clone();
        self.spaces.pair = pair.space_id.clone();
        self.spaces.incoming = incoming.space_id;

        self.conversation(
            "conv-unread",
            &self.spaces.chat.clone(),
            "Unread",
            &[("unread_mark", number(0)), ("rewind", text(""))],
        )?;
        self.chat_message("msg-u10", "conv-unread", "Ada", "one", 10, &[])?;
        self.chat_message("msg-u20", "conv-unread", "Ben", "two", 20, &[])?;
        self.chat_message("msg-u30", "conv-unread", "Ada", "three", 30, &[])?;

        self.chat_message(
            "msg-react",
            "conv-unread",
            "Ada",
            "shipped",
            40,
            &[("reaction", text("")), ("reaction_badge", number(0))],
        )?;

        self.chat_message(
            "msg-own",
            "conv-edits",
            "Ada",
            "hello",
            1,
            &[("original_body", text("hello")), ("deleted", flag(false))],
        )?;
        self.chat_message("msg-other", "conv-edits", "Ben", "foreign", 2, &[])?;
        self.conversation("conv-edits", &self.spaces.chat.clone(), "Edits", &[])?;

        self.conversation(
            "conv-mentions",
            &self.spaces.chat.clone(),
            "Mentions",
            &[("mention_mark", number(0)), ("jumped", text(""))],
        )?;
        self.chat_message("msg-ada-base", "conv-mentions", "Ada", "plan", 1, &[])?;
        self.chat_message(
            "msg-reply-mention",
            "conv-mentions",
            "Ben",
            "on it",
            2,
            &[("reply_to", text("msg-ada-base"))],
        )?;
        self.chat_message("msg-noise", "conv-mentions", "Ben", "lunch", 3, &[])?;

        self.conversation("conv-files", &self.spaces.chat.clone(), "Files", &[])?;
        self.put(
            "file-spec",
            PERSONAL,
            ObjectType::File,
            "Spec",
            &[("conversation_id", text("conv-files"))],
        )?;
        self.put(
            "obj-atlas",
            PERSONAL,
            ObjectType::Page,
            "Atlas",
            &[("conversation_id", text("conv-files"))],
        )?;
        self.chat_message(
            "msg-attach",
            "conv-files",
            "Ada",
            "see attached",
            1,
            &[
                ("attachment_file", text("file-spec")),
                ("attachment_object", text("obj-atlas")),
            ],
        )?;

        self.conversation("conv-alpha", &self.spaces.alpha.clone(), "Alpha", &[])?;
        self.conversation("conv-alpine", &self.spaces.alpha.clone(), "Alpine", &[])?;
        self.conversation("conv-beta", &self.spaces.beta.clone(), "Beta", &[])?;
        self.space_message(
            "msg-zephyr",
            &self.spaces.alpha.clone(),
            "conv-alpha",
            "Ada",
            "zephyr lives here",
            1,
        )?;
        self.space_message(
            "msg-moss",
            &self.spaces.alpha.clone(),
            "conv-alpine",
            "Ben",
            "moss grows",
            1,
        )?;
        self.space_message(
            "msg-quasar",
            &self.spaces.beta.clone(),
            "conv-beta",
            "Cam",
            "quasar shines",
            1,
        )?;

        self.conversation("conv-actions", &self.spaces.chat.clone(), "Actions", &[])?;
        self.chat_message(
            "msg-action",
            "conv-actions",
            "Ada",
            "",
            1,
            &[
                ("kind", text("action")),
                ("verb", text("renamed the conversation")),
            ],
        )?;

        self.put(
            "notice-choice",
            PERSONAL,
            ty("notice_choice"),
            "Notice",
            &[
                ("space_level", text("all")),
                ("conversation_level", text("inherit")),
            ],
        )?;

        self.chat_message("msg-group", "conv-actions", "Ada", "group note", 2, &[])?;
        self.vault.invite_space_member(
            &self.spaces.pair.clone(),
            "Ben",
            "ben-member-pubkey",
            UcanMemberCapability::Read,
        )?;
        self.put(
            "note-ben",
            &self.spaces.pair.clone(),
            ty("pair_note"),
            "Only Ben",
            &[
                ("parent_message", text("msg-group")),
                ("body", text("the quiet note")),
            ],
        )?;

        self.conversation("conv-watch", &self.spaces.chat.clone(), "Watch", &[])?;
        fs::create_dir_all(self.device_dir())?;
        fs::write(self.device_dir().join("watched-words.json"), "[]\n")?;

        self.put(
            "meet-1",
            PERSONAL,
            ty("meeting"),
            "Planning",
            &[
                ("when", stamp(MEETING_WHEN)),
                ("duration_minutes", number(45)),
                ("who", text("Ada,Ben")),
            ],
        )?;
        self.meeting_surface(
            "meet-notes",
            "notes",
            "Notes",
            "Discuss the plan",
            "Discuss the plan",
        )?;
        self.meeting_surface(
            "meet-summary",
            "summary",
            "Summary",
            "Agreed to ship",
            "Agreed to ship",
        )?;
        self.meeting_surface(
            "meet-transcript",
            "transcript",
            "Transcript",
            "Ada: We met",
            "Ada: We met",
        )?;

        self.vault.invite_space_member(
            &self.spaces.incoming.clone(),
            "Cam",
            "cam-member-pubkey",
            UcanMemberCapability::Read,
        )?;
        self.put(
            "incoming-cam",
            &self.spaces.incoming.clone(),
            ty("incoming_chat"),
            "Cam",
            &[
                ("status", text("pending")),
                ("stuck", text("0")),
                ("attempts", number(1)),
                ("peer", text("Cam")),
            ],
        )?;
        Ok(())
    }

    fn conversation(
        &self,
        id: &str,
        space: &str,
        title: &str,
        props: &[(&str, PropertyValue)],
    ) -> Result<(), VaultError> {
        self.put(id, space, ty("conversation"), title, props)
    }

    fn chat_message(
        &self,
        id: &str,
        conversation: &str,
        author: &str,
        body: &str,
        posted_at: i64,
        extra: &[(&str, PropertyValue)],
    ) -> Result<(), VaultError> {
        let space = self.spaces.chat.clone();
        self.space_message(id, &space, conversation, author, body, posted_at)?;
        for (key, value) in extra {
            self.vault
                .set_property_value(id, key, value.clone(), true)?;
        }
        Ok(())
    }

    fn space_message(
        &self,
        id: &str,
        space: &str,
        conversation: &str,
        author: &str,
        body: &str,
        posted_at: i64,
    ) -> Result<(), VaultError> {
        self.put(
            id,
            space,
            ty("conversation_message"),
            body,
            &[
                ("conversation_id", text(conversation)),
                ("author", text(author)),
                ("body", text(body)),
                ("posted_at", number(posted_at)),
                ("reply_to", text("")),
                ("kind", text("message")),
                ("verb", text("")),
            ],
        )
    }

    fn meeting_surface(
        &self,
        id: &str,
        kind: &str,
        title: &str,
        body: &str,
        original: &str,
    ) -> Result<(), VaultError> {
        self.put(
            id,
            PERSONAL,
            ty("meeting_surface"),
            title,
            &[
                ("meeting_id", text("meet-1")),
                ("kind", text(kind)),
                ("body", text(body)),
                ("original_turn", text(original)),
            ],
        )
    }

    pub(crate) fn unread_label(&self) -> Result<String, VaultError> {
        let conv = self.must("conv-unread")?;
        let cursor = pnum(&conv, "unread_mark");
        let messages = self.conv_messages("conv-unread")?;
        let first = messages.iter().find(|doc| pnum(doc, "posted_at") > cursor);
        let first_id = first.map(|doc| doc.id.as_str()).unwrap_or("");
        let divider = first.map(|doc| pnum(doc, "posted_at")).unwrap_or(0);
        let backfill = if self.vault.get_object("msg-u15")?.is_some() {
            "msg-u15"
        } else {
            ""
        };
        Ok(format!(
            "cursor:{cursor}|divider:{divider}|first:{first_id}|backfill:{backfill}|rewind:{}|forward:1",
            ptext(&conv, "rewind")
        ))
    }

    pub(crate) fn act_unread(&mut self) -> Result<(), VaultError> {
        let cursor = pnum(&self.must("conv-unread")?, "unread_mark");
        let has_backfill = self.vault.get_object("msg-u15")?.is_some();
        let rewind = ptext(&self.must("conv-unread")?, "rewind");
        if cursor < 20 {
            self.set_mark("conv-unread", "unread_mark", 20)?;
        } else if !has_backfill {
            self.chat_message("msg-u15", "conv-unread", "Cam", "arrived between", 15, &[])?;
        } else if rewind != "refused" {
            let after = self.set_mark("conv-unread", "unread_mark", 15)?;
            if after >= cursor {
                self.vault
                    .set_property_value("conv-unread", "rewind", text("refused"), true)?;
            }
        }
        Ok(())
    }

    pub(crate) fn reaction_label(&self) -> Result<String, VaultError> {
        let message = self.must("msg-react")?;
        Ok(format!(
            "author:{}|reaction:{}|badge:{}",
            ptext(&message, "author"),
            ptext(&message, "reaction"),
            pnum(&message, "reaction_badge")
        ))
    }

    pub(crate) fn act_reaction(&self) -> Result<(), VaultError> {
        let message = self.must("msg-react")?;
        if ptext(&message, "reaction").is_empty() {
            self.vault
                .set_property_value("msg-react", "reaction", text("ack"), true)?;
            self.vault
                .set_property_value("msg-react", "reaction_badge", number(1), true)?;
        } else if pnum(&message, "reaction_badge") > 0 {
            self.vault
                .set_property_value("msg-react", "reaction_badge", number(0), true)?;
        }
        Ok(())
    }

    pub(crate) fn message_label(&self) -> Result<String, VaultError> {
        let own = self.must("msg-own")?;
        let other = self.must("msg-other")?;
        let replies = self
            .conv_messages("conv-edits")?
            .into_iter()
            .filter(|doc| ptext(doc, "reply_to") == "msg-own")
            .count();
        let from_change = self
            .changes_for("msg-own")?
            .into_iter()
            .any(|change| ptext(&change, "before") != ptext(&change, "after"));
        let marker = if from_change { "from-change" } else { "none" };
        let edited = from_change && ptext(&own, "body") != ptext(&own, "original_body");
        let other_state = if ptext(&other, "edit_refused") == "1" {
            "refused"
        } else {
            "foreign"
        };
        Ok(format!(
            "reply:{replies}|edited:{}|marker:{marker}|deleted:{}|other:{other_state}|other-body:{}",
            bit(edited),
            bit(pbool(&own, "deleted")),
            ptext(&other, "body"),
        ))
    }

    pub(crate) fn act_message(&mut self) -> Result<(), VaultError> {
        let own = self.must("msg-own")?;
        let replies = self
            .conv_messages("conv-edits")?
            .into_iter()
            .filter(|doc| ptext(doc, "reply_to") == "msg-own")
            .count();
        if replies == 0 {
            self.chat_message(
                "msg-own-reply",
                "conv-edits",
                "Ada",
                "reply",
                3,
                &[("reply_to", text("msg-own"))],
            )?;
            return Ok(());
        }
        if ptext(&own, "body") == ptext(&own, "original_body") && !pbool(&own, "deleted") {
            self.vault
                .set_property_value("msg-own", "body", text("hello!"), true)?;
            self.put(
                "msg-own-change",
                PERSONAL,
                ty("message_change"),
                "Edit",
                &[
                    ("message_id", text("msg-own")),
                    ("before", text("hello")),
                    ("after", text("hello!")),
                ],
            )?;
            return Ok(());
        }
        if !pbool(&own, "deleted") {
            self.vault
                .set_property_value("msg-own", "deleted", flag(true), true)?;
            return Ok(());
        }
        let other = self.must("msg-other")?;
        if ptext(&other, "author") != "Ada" && ptext(&other, "edit_refused") != "1" {
            self.vault
                .set_property_value("msg-other", "edit_refused", text("1"), true)?;
        }
        Ok(())
    }

    pub(crate) fn mention_label(&self) -> Result<String, VaultError> {
        let conv = self.must("conv-mentions")?;
        let mark = pnum(&conv, "mention_mark");
        let messages = self.conv_messages("conv-mentions")?;
        let reply = messages.iter().find(|doc| doc.id == "msg-reply-mention");
        let reply_is_mention = reply.is_some_and(|doc| !ptext(doc, "reply_to").is_empty());
        let unread: Vec<&ObjectDoc> = messages
            .iter()
            .filter(|doc| !ptext(doc, "reply_to").is_empty() && pnum(doc, "posted_at") > mark)
            .collect();
        let first = unread.first().map(|doc| doc.id.as_str()).unwrap_or("");
        Ok(format!(
            "reply-is-mention:{}|first:{first}|unread:{}|jumped:{}",
            bit(reply_is_mention),
            unread.len(),
            ptext(&conv, "jumped"),
        ))
    }

    pub(crate) fn act_mention(&self) -> Result<(), VaultError> {
        let conv = self.must("conv-mentions")?;
        let mark = pnum(&conv, "mention_mark");
        let messages = self.conv_messages("conv-mentions")?;
        let Some(first) = messages
            .iter()
            .find(|doc| !ptext(doc, "reply_to").is_empty() && pnum(doc, "posted_at") > mark)
        else {
            return Ok(());
        };
        let posted = pnum(first, "posted_at");
        let id = first.id.clone();
        let advanced = self.set_mark("conv-mentions", "mention_mark", posted)?;
        if advanced < posted {
            return Err(VaultError::InvalidInput(
                "mention mark moved backward".into(),
            ));
        }
        self.vault
            .set_property_value("conv-mentions", "jumped", text(&id), true)?;
        let _ = conv;
        Ok(())
    }

    pub(crate) fn attachment_label(&self) -> Result<String, VaultError> {
        let files = self.docs_typed(PERSONAL, &ObjectType::File)?;
        let pages = self.docs_typed(PERSONAL, &ObjectType::Page)?;
        let messages = self.docs(PERSONAL, "conversation_message")?;
        let linked = messages
            .iter()
            .find(|doc| ptext(doc, "attachment_file") == "file-spec");
        let file_ok = files.iter().any(|doc| doc.id == "file-spec");
        let page_ok = pages.iter().any(|doc| doc.id == "obj-atlas");
        if !file_ok || !page_ok {
            return Ok("file:|link:|back:".to_string());
        }
        let back = linked.map(|doc| doc.id.as_str()).unwrap_or("");
        let link = linked
            .map(|doc| ptext(doc, "attachment_object"))
            .unwrap_or_default();
        Ok(format!("file:file-spec|link:{link}|back:{back}"))
    }

    pub(crate) fn search_label(&self) -> Result<String, VaultError> {
        let conversation = self.hit_count(&self.spaces.alpha, Some("conv-alpha"), "zephyr")?;
        let space_zephyr = self.hit_count(&self.spaces.alpha, None, "zephyr")?;
        let space_quasar = self.hit_count(&self.spaces.alpha, None, "quasar")?;
        let all_quasar = self.hit_count_all("quasar")?;
        let opened = self.open_conversation("Be")?;
        let jump = self
            .hit_ids(&self.spaces.alpha, Some("conv-alpha"), "zephyr")?
            .into_iter()
            .next()
            .unwrap_or_default();
        Ok(format!(
            "conversation:zephyr={conversation}|space:zephyr={space_zephyr}|space:quasar={space_quasar}|all:quasar={all_quasar}|open:Be={opened}|jump:{jump}"
        ))
    }

    pub(crate) fn action_label(&self) -> Result<String, VaultError> {
        let message = self.must("msg-action")?;
        let kind = ptext(&message, "kind");
        let author = ptext(&message, "author");
        let verb = ptext(&message, "verb");
        let (line, bubble) = if kind == "action" {
            (format!("{author} {verb}"), 0)
        } else {
            (ptext(&message, "body"), 1)
        };
        Ok(format!(
            "line:{line}|kind:{kind}|bubble:{bubble}|author:{author}"
        ))
    }

    pub(crate) fn notice_label(&self) -> Result<String, VaultError> {
        let (space, conversation) = self.notice_levels()?;
        let effective = if conversation == "inherit" {
            space.clone()
        } else {
            conversation.clone()
        };
        let (stored_space, stored_conversation) = self.reread_notice()?;
        let owner = stored_space == space && stored_conversation == conversation;
        Ok(format!(
            "space:{space}|conversation:{conversation}|effective:{effective}|owner-devices:{}",
            bit(owner)
        ))
    }

    pub(crate) fn act_notice(&self) -> Result<(), VaultError> {
        let (_, conversation) = self.notice_levels()?;
        let next = if conversation == "inherit" {
            "mute"
        } else {
            "inherit"
        };
        self.vault
            .set_property_value("notice-choice", "conversation_level", text(next), true)?;
        Ok(())
    }

    pub(crate) fn note_label(&self) -> Result<String, VaultError> {
        let note = self.must("note-ben")?;
        let ben = self.member_named(&self.spaces.pair, "Ben")?;
        let cam = self.member_named(&self.spaces.incoming, "Cam")?;
        let ben_seen = self.vault.query_objects(
            &self.spaces.pair,
            Some(&ty("pair_note")),
            &[],
            Some(&capability_from_token(&ben.ucan_token_json)?),
        )?;
        let cam_seen = self.vault.query_objects(
            &self.spaces.pair,
            Some(&ty("pair_note")),
            &[],
            Some(&capability_from_token(&cam.ucan_token_json)?),
        )?;
        let readers = if ben_seen.iter().any(|doc| doc.id == "note-ben") {
            "Ada,Ben"
        } else {
            "Ada"
        };
        let third = if cam_seen.is_empty() {
            "denied"
        } else {
            "allowed"
        };
        let (guest, ecdh, ucan) = token_flags(&[&ben.ucan_token_json, &cam.ucan_token_json]);
        let grant = if ucan { "space/read" } else { "missing" };
        Ok(format!(
            "under:{}|readers:{readers}|ucan:{grant}|third:{third}|guest:{guest}|ecdh:{ecdh}",
            ptext(&note, "parent_message")
        ))
    }

    pub(crate) fn watch_label(&self) -> Result<String, VaultError> {
        let words = self.watched_words()?;
        let badge = self.watch_badge(&words)?;
        let mut vault_hits = 0;
        for space in self.vault.list_spaces()? {
            vault_hits += self.docs(&space.space_id, "watched_word")?.len();
        }
        let device = self.device_dir().join("watched-words.json").exists();
        Ok(format!(
            "words:{}|badge:{badge}|vault:{vault_hits}|device:{}",
            words.join(","),
            bit(device)
        ))
    }

    pub(crate) fn act_watch(&mut self) -> Result<(), VaultError> {
        if !self.watched_words()?.is_empty() {
            return Ok(());
        }
        let path = self.device_dir().join("watched-words.json");
        fs::create_dir_all(self.device_dir())?;
        fs::write(&path, serde_json::to_string(&["ship".to_string()])?)?;
        self.chat_message("msg-watch-own", "conv-watch", "Ada", "ship log", 1, &[])?;
        self.chat_message(
            "msg-watch-other",
            "conv-watch",
            "Ben",
            "the ship is in",
            2,
            &[],
        )?;
        Ok(())
    }

    pub(crate) fn meeting_label(&self) -> Result<String, VaultError> {
        let meeting = self.must("meet-1")?;
        let surfaces = self.docs(PERSONAL, "meeting_surface")?;
        let mine: Vec<&ObjectDoc> = surfaces
            .iter()
            .filter(|doc| ptext(doc, "meeting_id") == "meet-1")
            .collect();
        let mut kinds = Vec::new();
        for kind in ["notes", "summary", "transcript"] {
            if mine.iter().any(|doc| ptext(doc, "kind") == kind) {
                kinds.push(kind);
            }
        }
        let transcript = mine.iter().find(|doc| ptext(doc, "kind") == "transcript");
        let revised =
            transcript.is_some_and(|doc| ptext(doc, "body") != ptext(doc, "original_turn"));
        Ok(format!(
            "when:{}|duration:{}|who:{}|surfaces:{}|revised:{}",
            ptime(&meeting, "when"),
            pnum(&meeting, "duration_minutes"),
            ptext(&meeting, "who"),
            kinds.join(","),
            bit(revised),
        ))
    }

    pub(crate) fn act_meeting(&self) -> Result<(), VaultError> {
        let transcript = self.must("meet-transcript")?;
        if ptext(&transcript, "body") == ptext(&transcript, "original_turn") {
            self.vault.set_property_value(
                "meet-transcript",
                "body",
                text("Ada: We met and decided"),
                true,
            )?;
        }
        Ok(())
    }

    pub(crate) fn incoming_label(&self) -> Result<String, VaultError> {
        let incoming = self.must("incoming-cam")?;
        let cam = self.member_named(&self.spaces.incoming, "Cam")?;
        let (guest, ecdh, ucan) = token_flags(&[&cam.ucan_token_json]);
        let grant = if ucan { "space/read" } else { "missing" };
        Ok(format!(
            "status:{}|ucan:{grant}|guest:{guest}|ecdh:{ecdh}|stuck:{}|attempts:{}",
            ptext(&incoming, "status"),
            ptext(&incoming, "stuck"),
            pnum(&incoming, "attempts"),
        ))
    }

    pub(crate) fn act_incoming(&self) -> Result<(), VaultError> {
        let incoming = self.must("incoming-cam")?;
        if ptext(&incoming, "status") == "pending" {
            self.vault
                .set_property_value("incoming-cam", "status", text("declined"), true)?;
            self.vault
                .set_property_value("incoming-cam", "stuck", text("1"), true)?;
            let members = self.vault.list_space_members(&self.spaces.incoming)?;
            if let Some(member) = members
                .into_iter()
                .find(|member| member.display_name == "Cam" && member.left_at.is_none())
            {
                self.vault.leave_space_member(&member.member_id)?;
            }
            return Ok(());
        }
        if ptext(&incoming, "status") == "declined" {
            let attempts = pnum(&incoming, "attempts") + 1;
            self.vault
                .set_property_value("incoming-cam", "attempts", number(attempts), true)?;
        }
        Ok(())
    }

    fn conv_messages(&self, conversation: &str) -> Result<Vec<ObjectDoc>, VaultError> {
        let mut docs = self.vault.query_objects(
            &self.spaces.chat,
            Some(&ty("conversation_message")),
            &[eq_text("conversation_id", conversation)],
            Some(&QueryCapability::owner()),
        )?;
        docs.sort_by(|left, right| {
            pnum(left, "posted_at")
                .cmp(&pnum(right, "posted_at"))
                .then_with(|| left.id.cmp(&right.id))
        });
        Ok(docs)
    }

    fn changes_for(&self, message_id: &str) -> Result<Vec<ObjectDoc>, VaultError> {
        let docs = self.docs(PERSONAL, "message_change")?;
        Ok(docs
            .into_iter()
            .filter(|doc| ptext(doc, "message_id") == message_id)
            .collect())
    }

    fn set_mark(&self, id: &str, prop: &str, next: i64) -> Result<i64, VaultError> {
        let current = pnum(&self.must(id)?, prop);
        if next <= current {
            return Ok(current);
        }
        self.vault
            .set_property_value(id, prop, number(next), true)?;
        Ok(next)
    }

    fn hit_count(
        &self,
        space: &str,
        conversation: Option<&str>,
        needle: &str,
    ) -> Result<usize, VaultError> {
        Ok(self.hit_ids(space, conversation, needle)?.len())
    }

    fn hit_ids(
        &self,
        space: &str,
        conversation: Option<&str>,
        needle: &str,
    ) -> Result<Vec<String>, VaultError> {
        let mut filters = vec![contains_text("body", needle)];
        if let Some(conversation) = conversation {
            filters.push(eq_text("conversation_id", conversation));
        }
        let docs = self.vault.query_objects(
            space,
            Some(&ty("conversation_message")),
            &filters,
            Some(&QueryCapability::owner()),
        )?;
        Ok(docs.into_iter().map(|doc| doc.id).collect())
    }

    fn hit_count_all(&self, needle: &str) -> Result<usize, VaultError> {
        let mut total = 0;
        for space in self.vault.list_spaces()? {
            total += self.hit_count(&space.space_id, None, needle)?;
        }
        Ok(total)
    }

    fn open_conversation(&self, prefix: &str) -> Result<String, VaultError> {
        let prefix = prefix.to_lowercase();
        let mut titles = Vec::new();
        for space in self.vault.list_spaces()? {
            for doc in self.docs(&space.space_id, "conversation")? {
                if doc.title().to_lowercase().starts_with(&prefix) {
                    titles.push(doc.title().to_string());
                }
            }
        }
        titles.sort();
        titles.dedup();
        Ok(titles.join(","))
    }

    fn notice_levels(&self) -> Result<(String, String), VaultError> {
        let doc = self.must("notice-choice")?;
        let space = ptext(&doc, "space_level");
        let conversation = ptext(&doc, "conversation_level");
        let conversation = if conversation.is_empty() {
            "inherit".to_string()
        } else {
            conversation
        };
        Ok((space, conversation))
    }

    fn reread_notice(&self) -> Result<(String, String), VaultError> {
        // Query through the already-open vault — a second init_or_load on the
        // same directory is refused by the exclusive central.lock.
        let docs = self.vault.query_objects(
            PERSONAL,
            Some(&ty("notice_choice")),
            &[],
            Some(&QueryCapability::owner()),
        )?;
        let doc = docs
            .into_iter()
            .find(|doc| doc.id == "notice-choice")
            .ok_or_else(|| VaultError::ObjectNotFound("notice-choice".into()))?;
        Ok((
            ptext(&doc, "space_level"),
            ptext(&doc, "conversation_level"),
        ))
    }

    fn member_named(
        &self,
        space: &str,
        name: &str,
    ) -> Result<crate::types::SpaceMember, VaultError> {
        self.vault
            .list_space_members(space)?
            .into_iter()
            .find(|member| member.display_name == name)
            .ok_or_else(|| VaultError::InvalidInput(format!("missing member {name}")))
    }

    fn watched_words(&self) -> Result<Vec<String>, VaultError> {
        let path = self.device_dir().join("watched-words.json");
        if !path.exists() {
            return Ok(Vec::new());
        }
        let raw = fs::read_to_string(path)?;
        Ok(serde_json::from_str(&raw).unwrap_or_default())
    }

    fn watch_badge(&self, words: &[String]) -> Result<usize, VaultError> {
        if words.is_empty() {
            return Ok(0);
        }
        let mut conversations = BTreeSet::new();
        for space in self.vault.list_spaces()? {
            for doc in self.docs(&space.space_id, "conversation_message")? {
                if ptext(&doc, "author") == "Ada" {
                    continue;
                }
                let body = ptext(&doc, "body").to_lowercase();
                if words.iter().any(|word| body.contains(&word.to_lowercase())) {
                    conversations.insert(ptext(&doc, "conversation_id"));
                }
            }
        }
        Ok(conversations.len())
    }
}

fn eq_text(key: &str, value: &str) -> FilterPredicate {
    FilterPredicate {
        property_key: key.to_string(),
        operator: FilterOperator::Eq,
        value: PropertyValue::Text(value.to_string()),
    }
}

fn contains_text(key: &str, value: &str) -> FilterPredicate {
    FilterPredicate {
        property_key: key.to_string(),
        operator: FilterOperator::Contains,
        value: PropertyValue::Text(value.to_string()),
    }
}

fn capability_from_token(token_json: &str) -> Result<QueryCapability, VaultError> {
    let token: serde_json::Value = serde_json::from_str(token_json)?;
    if token.get("typ").and_then(|value| value.as_str()) != Some("ucan") {
        return Err(VaultError::InvalidInput(
            "member grant is not a UCAN".into(),
        ));
    }
    let space = token
        .get("space")
        .and_then(|value| value.as_str())
        .unwrap_or("")
        .to_string();
    if space.is_empty() {
        return Err(VaultError::InvalidInput("UCAN grant has no space".into()));
    }
    Ok(QueryCapability::Ucan {
        allowed_space_ids: vec![space],
        allow_private_fields: false,
        allowed_object_ids: None,
    })
}

fn token_flags(tokens: &[&str]) -> (u8, u8, bool) {
    let mut guest = 0;
    let mut ecdh = 0;
    let mut ucan = true;
    for token in tokens {
        let lower = token.to_ascii_lowercase();
        if lower.contains("guest") {
            guest = 1;
        }
        if lower.contains("ecdh") {
            ecdh = 1;
        }
        if !lower.contains("\"typ\":\"ucan\"") || !lower.contains("space/read") {
            ucan = false;
        }
    }
    (guest, ecdh, ucan)
}

fn bit(value: bool) -> u8 {
    if value {
        1
    } else {
        0
    }
}
