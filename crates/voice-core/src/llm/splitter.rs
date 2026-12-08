//! Dewey: `VC.LX.EN.004.002` — sentence splitter for streaming TTS.
//!
//! Tokens are pushed as they stream from the LLM; every completed sentence is
//! returned immediately so TTS can start before the reply is finished.

/// Lower-cased abbreviations (without the final period) that do not end a sentence.
const ABBREVIATIONS: &[&str] = &[
    "mr", "mrs", "ms", "dr", "prof", "sr", "jr", "st", "vs", "etc", "e.g", "i.e", "approx", "no",
    "inc", "ltd", "co", "fig", "mt", "u.s",
];

const CLOSERS: &[char] = &['"', '\'', ')', ']', '”', '’'];

/// Incremental sentence splitter.
#[derive(Debug, Clone, Default)]
pub struct SentenceSplitter {
    buf: String,
}

impl SentenceSplitter {
    pub fn new() -> Self {
        Self::default()
    }

    /// Append streamed text and return every sentence it completes.
    pub fn push(&mut self, token: &str) -> Vec<String> {
        self.buf.push_str(token);
        let mut sentences = Vec::new();
        while let Some(end) = find_boundary(&self.buf) {
            let sentence = self.buf[..end].trim().to_string();
            self.buf.replace_range(..end, "");
            if !sentence.is_empty() {
                sentences.push(sentence);
            }
        }
        sentences
    }

    /// Flush the trailing text at end of stream.
    pub fn finish(&mut self) -> Option<String> {
        let rest = std::mem::take(&mut self.buf);
        let rest = rest.trim();
        (!rest.is_empty()).then(|| rest.to_string())
    }

    pub fn clear(&mut self) {
        self.buf.clear();
    }
}

/// Split a complete text into sentences (including an unterminated tail).
pub fn split_sentences(text: &str) -> Vec<String> {
    let mut splitter = SentenceSplitter::new();
    let mut out = splitter.push(text);
    out.extend(splitter.finish());
    out
}

/// Byte index just past the first sentence boundary, if a complete one exists.
///
/// A boundary is `.`, `!`, `?`, `…` (or a run of them, plus closing quotes or
/// brackets) followed by whitespace, or a newline. A terminator at the very end
/// of the buffer is not a boundary yet: the next token may be `5` in `3.5` or
/// another `.` in `...`.
fn find_boundary(buf: &str) -> Option<usize> {
    let chars: Vec<(usize, char)> = buf.char_indices().collect();
    let mut i = 0;
    while i < chars.len() {
        let (idx, c) = chars[i];
        if c == '\n' {
            if buf[..idx].trim().is_empty() {
                i += 1;
                continue;
            }
            return Some(idx + 1);
        }
        if matches!(c, '.' | '!' | '?' | '…') {
            let mut j = i + 1;
            while j < chars.len() && matches!(chars[j].1, '.' | '!' | '?' | '…') {
                j += 1;
            }
            while j < chars.len() && CLOSERS.contains(&chars[j].1) {
                j += 1;
            }
            if j >= chars.len() {
                return None;
            }
            if chars[j].1.is_whitespace() {
                if c == '.' && j == i + 1 && is_abbreviation(&buf[..idx]) {
                    i = j;
                    continue;
                }
                return Some(chars[j].0);
            }
            i = j;
            continue;
        }
        i += 1;
    }
    None
}

fn is_abbreviation(before_period: &str) -> bool {
    let word = before_period
        .rsplit(|c: char| c.is_whitespace() || c == '(' || c == '"')
        .next()
        .unwrap_or("");
    if word.is_empty() {
        return false;
    }
    let lower = word.to_lowercase();
    // Single capital initials ("J. R. R. Tolkien").
    if word.chars().count() == 1 && word.chars().all(|c| c.is_uppercase()) {
        return true;
    }
    ABBREVIATIONS.contains(&lower.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stream(tokens: &[&str]) -> Vec<String> {
        let mut splitter = SentenceSplitter::new();
        let mut out = Vec::new();
        for token in tokens {
            out.extend(splitter.push(token));
        }
        out.extend(splitter.finish());
        out
    }

    #[test]
    fn emits_sentences_as_soon_as_complete() {
        let mut splitter = SentenceSplitter::new();
        assert!(splitter.push("Hello there").is_empty());
        // A terminator is held until the next character proves it ends the sentence.
        assert!(splitter.push(".").is_empty());
        assert_eq!(splitter.push(" How are"), vec!["Hello there."]);
        assert!(splitter.push(" you?").is_empty());
        assert_eq!(splitter.push(" I'm"), vec!["How are you?"]);
        assert_eq!(splitter.finish().as_deref(), Some("I'm"));
    }

    #[test]
    fn handles_exclamation_question_and_ellipsis() {
        assert_eq!(
            split_sentences("Wow! Really?! Well... okay."),
            vec!["Wow!", "Really?!", "Well...", "okay."]
        );
    }

    #[test]
    fn keeps_decimals_and_abbreviations_together() {
        assert_eq!(
            stream(&["It costs 3", ".", "5 dollars, says Dr", ". Smith. Next."]),
            vec!["It costs 3.5 dollars, says Dr. Smith.", "Next."]
        );
        assert_eq!(
            split_sentences("Use e.g. a fork. Then eat."),
            vec!["Use e.g. a fork.", "Then eat."]
        );
    }

    #[test]
    fn closing_quotes_stay_with_sentence() {
        assert_eq!(
            split_sentences("She said \"hi.\" Then left."),
            vec!["She said \"hi.\"", "Then left."]
        );
    }

    #[test]
    fn newlines_split_list_items() {
        assert_eq!(
            split_sentences("Steps:\n- one\n- two"),
            vec!["Steps:", "- one", "- two"]
        );
    }

    #[test]
    fn utf8_safe() {
        assert_eq!(
            split_sentences("Ça va… très bien! 你好。"),
            vec!["Ça va…", "très bien!", "你好。"]
        );
    }

    #[test]
    fn empty_input_yields_nothing() {
        assert!(split_sentences("   ").is_empty());
    }
}
