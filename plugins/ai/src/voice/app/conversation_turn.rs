//! Persist voice turns as `conversation_message` objects via the plugin host.

use std::collections::BTreeMap;

use central_plugin_sdk::{serde_json::json, Host, HostError, ObjectQuery};

use crate::voice::app::central_talk_voice::ConversationTurnSink;
use crate::voice::app::host_ctx;

const MESSAGE_TYPE: &str = "conversation_message";

pub struct HostConversationSink;

impl HostConversationSink {
    fn resolve_space_id(host: &dyn Host, conversation_id: &str) -> Result<String, HostError> {
        for ty in ["conversation", "space_conversation"] {
            let rows = host.query(&ObjectQuery::of_type(ty).limit(256))?;
            if let Some(space_id) = rows
                .into_iter()
                .find(|r| r.id == conversation_id)
                .map(|r| r.space_id)
            {
                return Ok(space_id);
            }
        }
        if let Some(row) = host
            .query(
                &ObjectQuery::of_type(MESSAGE_TYPE)
                    .filter("conversation_id", json!(conversation_id))
                    .limit(1),
            )?
            .into_iter()
            .next()
        {
            return Ok(row.space_id);
        }
        host.query(&ObjectQuery::default().limit(1))?
            .into_iter()
            .next()
            .map(|r| r.space_id)
            .ok_or_else(|| HostError::NotFound("no space for conversation".into()))
    }

    fn post_message(
        host: &dyn Host,
        space_id: &str,
        conversation_id: &str,
        author: &str,
        body: &str,
    ) -> Result<(), HostError> {
        let title: String = body.chars().take(120).collect();
        let mut props = BTreeMap::new();
        props.insert("conversation_id".into(), json!(conversation_id));
        props.insert("author".into(), json!(author));
        props.insert("body".into(), json!(body));
        props.insert("title".into(), json!(title));
        let _id = host.create_object(space_id, MESSAGE_TYPE, props)?;
        Ok(())
    }

    fn persist_turn(host: &dyn Host, user: &str, assistant: &str, conversation_id: &str) {
        let Ok(space_id) = Self::resolve_space_id(host, conversation_id) else {
            tracing::warn!(conversation_id, "voice turn: could not resolve space");
            return;
        };
        if let Err(e) = Self::post_message(host, &space_id, conversation_id, "user", user) {
            tracing::warn!(error = %e, "voice turn: user message not stored");
        }
        if let Err(e) = Self::post_message(host, &space_id, conversation_id, "assistant", assistant)
        {
            tracing::warn!(error = %e, "voice turn: assistant message not stored");
        }
    }
}

impl ConversationTurnSink for HostConversationSink {
    fn record_turn(&self, user: &str, assistant: &str, conversation_id: &str) {
        let _ = host_ctx::with_ai_host(|host| {
            Self::persist_turn(host, user, assistant, conversation_id);
        });
    }
}

/// Wire vault persistence for the shared Central Talk voice controller.
pub fn bind_conversation_sink() {
    use std::sync::Arc;

    super::central_talk_voice::voice_controller().set_sink(Arc::new(HostConversationSink));
}
