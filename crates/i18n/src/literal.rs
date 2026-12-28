use crate::Message;

/// Encodes a plain translation as a single Fluent label, preserving literal punctuation.
#[must_use]
pub fn literal(key: Message, text: &str) -> String {
    let mut entry = String::from(key.id());
    entry.push_str(" = { \"");
    for ch in text.chars() {
        match ch {
            '"' => entry.push_str("\\\""),
            '\\' => entry.push_str("\\\\"),
            '\n' => entry.push_str("\\u000A"),
            '\r' => entry.push_str("\\u000D"),
            ch => entry.push(ch),
        }
    }
    entry.push_str("\" }\n");
    entry
}
