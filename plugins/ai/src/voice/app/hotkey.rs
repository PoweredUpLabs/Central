//! Central Talk push-to-talk (`Alt+V`) and shell toggle routing.

/// What a shortcut should do in the focused Central Talk window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PttAction {
    None,
    Press,
    Release,
}

/// Map a Slint key event to push-to-talk down/up (`Alt` held + `v`).
pub fn ptt_from_key(alt: bool, text: &str, pressed: bool) -> PttAction {
    if !alt {
        return PttAction::None;
    }
    let key = text.trim();
    if !key.eq_ignore_ascii_case("v") {
        return PttAction::None;
    }
    if pressed {
        PttAction::Press
    } else {
        PttAction::Release
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alt_v_press_and_release() {
        assert_eq!(ptt_from_key(true, "v", true), PttAction::Press);
        assert_eq!(ptt_from_key(true, "V", false), PttAction::Release);
        assert_eq!(ptt_from_key(false, "v", true), PttAction::None);
    }
}
