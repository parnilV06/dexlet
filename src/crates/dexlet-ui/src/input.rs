//! Reusable text input state and deterministic word-wrapping helper.

/// Editable text field supporting single-line and multi-line modes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextFieldState {
    pub text: String,
    pub focused: bool,
    pub multiline: bool,
    pub max_chars: usize,
}

impl TextFieldState {
    /// Create an empty [`TextFieldState`].
    pub fn new(multiline: bool, max_chars: usize) -> Self {
        Self {
            text: String::new(),
            focused: false,
            multiline,
            max_chars,
        }
    }

    /// Create a [`TextFieldState`] pre-populated with `text`.
    pub fn with_text(text: impl Into<String>, multiline: bool, max_chars: usize) -> Self {
        let mut s = Self::new(multiline, max_chars);
        let raw = text.into();
        s.text = raw.chars().take(max_chars).collect();
        s
    }

    /// Insert a printable non-control character if below `max_chars`.
    pub fn insert_char(&mut self, ch: char) -> bool {
        if ch.is_control() || self.text.chars().count() >= self.max_chars {
            return false;
        }
        self.text.push(ch);
        true
    }

    /// Remove the last character from the field.
    pub fn backspace(&mut self) -> bool {
        self.text.pop().is_some()
    }

    /// Handle `Enter`: inserts `'\n'` on multi-line fields and returns `false`;
    /// on single-line fields returns `true` to signal form submission.
    pub fn on_enter(&mut self) -> bool {
        if self.multiline {
            if self.text.chars().count() < self.max_chars {
                self.text.push('\n');
            }
            false
        } else {
            true
        }
    }

    /// Clear all text inside the field.
    pub fn clear(&mut self) {
        self.text.clear();
    }
}

/// Word-wrap `text` into lines each at most `max_chars` characters wide.
///
/// Preserves explicit `\n` line breaks and splits overlong single words cleanly
/// without dropping any characters.
pub fn wrap_text(text: &str, max_chars: usize) -> Vec<String> {
    let limit = max_chars.max(1);
    let mut lines = Vec::new();

    for paragraph in text.split('\n') {
        if paragraph.is_empty() {
            lines.push(String::new());
            continue;
        }

        let mut current = String::new();
        for word in paragraph.split_whitespace() {
            let word_len = word.chars().count();
            let curr_len = current.chars().count();

            if curr_len == 0 {
                if word_len <= limit {
                    current.push_str(word);
                } else {
                    push_hard_wrapped(word, limit, &mut lines, &mut current);
                }
            } else if curr_len + 1 + word_len <= limit {
                current.push(' ');
                current.push_str(word);
            } else {
                lines.push(std::mem::take(&mut current));
                if word_len <= limit {
                    current.push_str(word);
                } else {
                    push_hard_wrapped(word, limit, &mut lines, &mut current);
                }
            }
        }
        lines.push(current);
    }

    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

fn push_hard_wrapped(word: &str, limit: usize, lines: &mut Vec<String>, current: &mut String) {
    let chars: Vec<char> = word.chars().collect();
    let mut idx = 0;
    while idx < chars.len() {
        let end = (idx + limit).min(chars.len());
        let chunk: String = chars[idx..end].iter().collect();
        if end < chars.len() {
            lines.push(chunk);
        } else {
            *current = chunk;
        }
        idx = end;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_field_single_and_multiline_behavior() {
        let mut single = TextFieldState::new(false, 5);
        for ch in "abcdef".chars() {
            single.insert_char(ch);
        }
        assert_eq!(single.text, "abcde");
        assert!(!single.insert_char('\x1b'));
        assert!(single.backspace());
        assert_eq!(single.text, "abcd");
        assert!(single.on_enter()); // single-line signals submit

        let mut multi = TextFieldState::new(true, 10);
        for ch in "hi".chars() {
            multi.insert_char(ch);
        }
        assert!(!multi.on_enter()); // multi-line inserts newline
        assert_eq!(multi.text, "hi\n");
        for ch in "ok".chars() {
            multi.insert_char(ch);
        }
        assert_eq!(multi.text, "hi\nok");
    }

    #[test]
    fn wrap_text_splits_long_lines_without_losing_words() {
        let text = "the quick brown fox jumps over the lazy dog";
        let lines = wrap_text(text, 12);
        assert!(lines.iter().all(|l| l.chars().count() <= 12));
        assert_eq!(lines.join(" "), text);

        let with_nl = wrap_text("alpha\nbeta gamma", 20);
        assert_eq!(with_nl, vec!["alpha", "beta gamma"]);

        let long_word = wrap_text("ABCDEFGHIJ", 4);
        assert_eq!(long_word, vec!["ABCD", "EFGH", "IJ"]);
    }
}
