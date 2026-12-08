//! Escape arbitrary UTF-8 text, including JSON C0 control characters.
use std::fmt::Write as _;

pub(super) fn quoted(text: &str) -> String {
    let mut result = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => result.push_str("\\\""),
            '\\' => result.push_str("\\\\"),
            '\n' => result.push_str("\\n"),
            '\r' => result.push_str("\\r"),
            '\t' => result.push_str("\\t"),
            c if c < ' ' => write!(result, "\\u{:04x}", c as u32).expect("String write"),
            c => result.push(c),
        }
    }
    result.push('"');
    result
}
