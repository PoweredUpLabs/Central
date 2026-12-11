//! Which conversation owns speaker output (one at a time).

use std::sync::{Arc, RwLock};

/// Conversation identifier for Central Talk audio routing.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ConversationId(pub String);

/// Only the focused conversation may play TTS.
#[derive(Debug, Clone, Default)]
pub struct AudioFocus {
    inner: Arc<RwLock<Option<ConversationId>>>,
}

impl AudioFocus {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn focus(&self, id: ConversationId) {
        *self.inner.write().expect("audio focus lock") = Some(id);
    }

    pub fn focused(&self) -> Option<ConversationId> {
        self.inner.read().expect("audio focus lock").clone()
    }

    pub fn holds_focus(&self, id: &ConversationId) -> bool {
        self.focused().as_ref() == Some(id)
    }

    pub fn background_label(&self, id: &ConversationId) -> Option<&'static str> {
        if self.holds_focus(id) {
            None
        } else {
            Some("Silent (background)")
        }
    }
}
