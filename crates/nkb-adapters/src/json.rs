//! JSON as a script reads it with `JSON.parse`: written here, never read. What this
//! module writes is what the extension's panel and the website's tools are drawn from,
//! so it is the one place a text becomes a JSON string for them.

use std::fmt::Write as _;

/// `text` as a JSON string, quotes included.
///
/// Every character a JSON string may not hold as itself is escaped, and so
/// are the line and paragraph separators, which some readers of JavaScript
/// take for the end of a line. A Rust string holds no lone surrogate, so
/// nothing else can break the text a script parses.
#[must_use]
pub fn quote(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for character in text.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{0}'..='\u{1F}' | '\u{2028}' | '\u{2029}' => {
                let _ = write!(out, "\\u{:04x}", u32::from(character));
            }
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

/// A JSON object, written one member at a time.
#[derive(Debug)]
pub struct Object {
    out: String,
}

impl Default for Object {
    fn default() -> Self {
        Self {
            out: String::from("{"),
        }
    }
}

impl Object {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// A member whose value is already JSON.
    #[must_use]
    pub fn raw(mut self, key: &str, json: &str) -> Self {
        if self.out.len() > 1 {
            self.out.push(',');
        }
        self.out.push_str(&quote(key));
        self.out.push(':');
        self.out.push_str(json);
        self
    }

    #[must_use]
    pub fn text(self, key: &str, value: &str) -> Self {
        self.raw(key, &quote(value))
    }

    #[must_use]
    pub fn flag(self, key: &str, value: bool) -> Self {
        self.raw(key, if value { "true" } else { "false" })
    }

    #[must_use]
    pub fn number(self, key: &str, value: usize) -> Self {
        self.raw(key, &value.to_string())
    }

    /// A member that is there only when it has a value.
    #[must_use]
    pub fn text_if(self, key: &str, value: Option<&str>) -> Self {
        match value {
            Some(value) => self.text(key, value),
            None => self,
        }
    }

    /// A member that is `null` when it has no value.
    #[must_use]
    pub fn or_null(self, key: &str, json: Option<String>) -> Self {
        let json = json.unwrap_or_else(|| "null".to_owned());
        self.raw(key, &json)
    }

    #[must_use]
    pub fn close(mut self) -> String {
        self.out.push('}');
        self.out
    }
}

/// A JSON array of members that are already JSON.
pub fn array(items: impl IntoIterator<Item = String>) -> String {
    let items: Vec<String> = items.into_iter().collect();
    format!("[{}]", items.join(","))
}

/// A JSON array of strings.
pub fn texts<'a>(items: impl IntoIterator<Item = &'a String>) -> String {
    array(items.into_iter().map(|item| quote(item)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_string_escapes_what_json_and_javascript_cannot_hold_as_itself() {
        assert_eq!(quote("a\"b\\c"), r#""a\"b\\c""#);
        assert_eq!(quote("1\n2\t3\u{7}"), r#""1\n2\t3\u0007""#);
        assert_eq!(quote("x\u{2028}y"), "\"x\\u2028y\"");
        assert_eq!(quote("caf\u{E9} \u{1F600}"), "\"caf\u{E9} \u{1F600}\"");
    }

    #[test]
    fn an_object_and_an_array_are_written_in_order() {
        let object = Object::new()
            .text("a", "x")
            .flag("b", true)
            .number("c", 3)
            .text_if("d", None)
            .or_null("e", None)
            .raw("f", &array(["1".to_owned(), "2".to_owned()]))
            .close();
        assert_eq!(object, r#"{"a":"x","b":true,"c":3,"e":null,"f":[1,2]}"#);
        assert_eq!(texts(&["q".to_owned()]), r#"["q"]"#);
        assert_eq!(Object::new().close(), "{}");
    }
}
