//! Reading JSON that another program wrote: the messages of an assistant app
//! (`mcp.rs`).
//!
//! # Why it is stricter than JSON asks
//!
//! A message two readers could take differently is not one to act on. So a key
//! given twice is refused, although JSON leaves it open, and nesting ends at
//! [`DEEPEST`], because a message is a few levels deep and a deeper one is there
//! to run a reader out of its stack.
//!
//! # What is kept as it was written
//!
//! A number stays the text it was: `0.10` asked for as the step of a field is not
//! `0.1`, and a number past what a computer counts in is refused by whoever
//! needed it, with a sentence about that number.
//!
//! Half of a surrogate pair, `\ud83d` with nothing after it, is legal JSON and no
//! text. The message around it is still read, so the answer can say which text
//! was wrong. Refused here, the request would have no number to answer to.

use std::collections::HashSet;
use std::fmt;

/// The deepest nesting that is read.
pub const DEEPEST: usize = 64;

/// The members of an object in the order they came.
pub type Members = Vec<(String, Value)>;

/// A JSON value somebody else wrote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Null,
    Bool(bool),
    /// The digits as they were written.
    Number(String),
    Text(String),
    /// A text that held half of a surrogate pair, and which half.
    HalfPair(u16),
    Array(Vec<Self>),
    Object(Members),
}

impl Value {
    /// The text, when this is one.
    #[must_use]
    pub fn as_text(&self) -> Option<&str> {
        match self {
            Self::Text(text) => Some(text),
            _ => None,
        }
    }

    /// The members, when this is an object.
    #[must_use]
    pub fn as_object(&self) -> Option<&Members> {
        match self {
            Self::Object(members) => Some(members),
            _ => None,
        }
    }
}

/// The member called `name`.
#[must_use]
pub fn member<'a>(members: &'a Members, name: &str) -> Option<&'a Value> {
    members
        .iter()
        .find_map(|(key, value)| (key == name).then_some(value))
}

/// Why a line is not JSON this program reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unreadable {
    NotUtf8,
    /// The byte the reading stopped at, counted from 0.
    NotJson(usize),
    TooDeep,
    KeyTwice(String),
}

impl fmt::Display for Unreadable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotUtf8 => write!(f, "it is not UTF-8"),
            Self::NotJson(at) => write!(f, "it stops being JSON at byte {at}"),
            Self::TooDeep => write!(f, "it is nested deeper than {DEEPEST} levels"),
            Self::KeyTwice(key) => write!(
                f,
                "it gives \"{}\" twice",
                nkb_core::text::shown_prose(key, 60)
            ),
        }
    }
}

/// Reads one whole JSON value and nothing after it but white space.
///
/// # Errors
///
/// [`Unreadable`] when the bytes are not one JSON value, or one this program
/// refuses.
pub fn read(bytes: &[u8]) -> Result<Value, Unreadable> {
    let text = std::str::from_utf8(bytes).map_err(|_| Unreadable::NotUtf8)?;
    let mut reader = Reader { text, at: 0 };
    let value = reader.value(1)?;
    reader.white_space();
    if reader.at == text.len() {
        Ok(value)
    } else {
        Err(reader.wrong())
    }
}

/// Reads the escapes in a text that somebody wrote the way a JSON string is written,
/// without the quotes around it. A quote or a line break in it is itself.
///
/// # Errors
///
/// [`Unreadable::NotJson`] where a backslash starts no escape of JSON.
pub fn unescaped(written: &str) -> Result<Value, Unreadable> {
    let mut reader = Reader {
        text: written,
        at: 0,
    };
    reader.run(|_| false).map(Text::value)
}

/// A text as it was read, and the half of a pair in it if there was one.
struct Text {
    text: String,
    half: Option<u16>,
}

impl Text {
    fn value(self) -> Value {
        self.half
            .map_or_else(|| Value::Text(self.text), Value::HalfPair)
    }
}

struct Reader<'a> {
    text: &'a str,
    /// Always at the start of a character.
    at: usize,
}

impl Reader<'_> {
    const fn wrong(&self) -> Unreadable {
        Unreadable::NotJson(self.at)
    }

    fn rest(&self) -> &str {
        self.text.get(self.at..).unwrap_or_default()
    }

    fn peek(&self) -> Option<u8> {
        self.text.as_bytes().get(self.at).copied()
    }

    /// Goes past `byte`, or says the line is wrong here.
    fn expect(&mut self, byte: u8) -> Result<(), Unreadable> {
        if self.peek() != Some(byte) {
            return Err(self.wrong());
        }
        self.at += 1;
        Ok(())
    }

    fn white_space(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.at += 1;
        }
    }

    fn value(&mut self, depth: usize) -> Result<Value, Unreadable> {
        if depth > DEEPEST {
            return Err(Unreadable::TooDeep);
        }
        self.white_space();
        match self.peek() {
            Some(b'{') => self.object(depth),
            Some(b'[') => self.array(depth),
            Some(b'"') => self.string().map(Text::value),
            Some(b't') => self.word("true", Value::Bool(true)),
            Some(b'f') => self.word("false", Value::Bool(false)),
            Some(b'n') => self.word("null", Value::Null),
            Some(b'-' | b'0'..=b'9') => self.number(),
            _ => Err(self.wrong()),
        }
    }

    fn word(&mut self, word: &str, value: Value) -> Result<Value, Unreadable> {
        if !self.rest().starts_with(word) {
            return Err(self.wrong());
        }
        self.at += word.len();
        Ok(value)
    }

    fn array(&mut self, depth: usize) -> Result<Value, Unreadable> {
        let mut items = Vec::new();
        self.block(b'[', b']', |reader| {
            items.push(reader.value(depth + 1)?);
            Ok(())
        })?;
        Ok(Value::Array(items))
    }

    fn object(&mut self, depth: usize) -> Result<Value, Unreadable> {
        let mut members = Members::new();
        let mut keys = HashSet::new();
        self.block(b'{', b'}', |reader| {
            reader.white_space();
            if reader.peek() != Some(b'"') {
                return Err(reader.wrong());
            }
            let key = reader.string()?.text;
            if !keys.insert(key.clone()) {
                return Err(Unreadable::KeyTwice(key));
            }
            reader.white_space();
            reader.expect(b':')?;
            members.push((key, reader.value(depth + 1)?));
            Ok(())
        })?;
        Ok(Value::Object(members))
    }

    /// What an array and an object share: the two ends, and a comma between two
    /// items and nowhere else.
    fn block(
        &mut self,
        open: u8,
        close: u8,
        mut item: impl FnMut(&mut Self) -> Result<(), Unreadable>,
    ) -> Result<(), Unreadable> {
        self.expect(open)?;
        self.white_space();
        if self.peek() == Some(close) {
            self.at += 1;
            return Ok(());
        }
        loop {
            item(self)?;
            self.white_space();
            if self.peek() == Some(b',') {
                self.at += 1;
            } else {
                return self.expect(close);
            }
        }
    }

    fn number(&mut self) -> Result<Value, Unreadable> {
        let start = self.at;
        if self.peek() == Some(b'-') {
            self.at += 1;
        }
        if self.peek() == Some(b'0') {
            self.at += 1;
        } else {
            self.digits()?;
        }
        if self.peek() == Some(b'.') {
            self.at += 1;
            self.digits()?;
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.at += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.at += 1;
            }
            self.digits()?;
        }
        let written = self.text.get(start..self.at).unwrap_or_default();
        Ok(Value::Number(written.to_owned()))
    }

    /// One digit or more.
    fn digits(&mut self) -> Result<(), Unreadable> {
        let start = self.at;
        while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.at += 1;
        }
        if self.at == start {
            Err(self.wrong())
        } else {
            Ok(())
        }
    }

    /// A string, from its opening quote past its closing one.
    fn string(&mut self) -> Result<Text, Unreadable> {
        self.expect(b'"')?;
        // A control character as itself is not allowed inside a string of JSON.
        let read = self.run(|c| c == '"' || c < ' ')?;
        self.expect(b'"')?;
        Ok(read)
    }

    /// The text up to a character that `ends` it or to the end of the line, with every
    /// escape on the way read.
    fn run(&mut self, ends: fn(char) -> bool) -> Result<Text, Unreadable> {
        let mut text = String::new();
        let mut half = None;
        loop {
            let rest = self.rest();
            let plain = rest
                .find(|c: char| c == '\\' || ends(c))
                .unwrap_or(rest.len());
            text.push_str(rest.get(..plain).unwrap_or_default());
            self.at += plain;
            if self.peek() != Some(b'\\') {
                return Ok(Text { text, half });
            }
            self.at += 1;
            let read = self.escape()?;
            text.push(read.unwrap_or(char::REPLACEMENT_CHARACTER));
            half = half.or_else(|| read.err());
        }
    }

    /// The character after a backslash, or the half of a pair that stood alone.
    fn escape(&mut self) -> Result<Result<char, u16>, Unreadable> {
        let character = match self.peek() {
            Some(b'"') => '"',
            Some(b'\\') => '\\',
            Some(b'/') => '/',
            Some(b'b') => '\u{0008}',
            Some(b'f') => '\u{000C}',
            Some(b'n') => '\n',
            Some(b'r') => '\r',
            Some(b't') => '\t',
            Some(b'u') => {
                self.at += 1;
                return self.unit().map(|unit| self.paired(unit));
            }
            _ => return Err(self.wrong()),
        };
        self.at += 1;
        Ok(Ok(character))
    }

    /// The four digits of a `\u` escape.
    fn unit(&mut self) -> Result<u16, Unreadable> {
        let digits = self
            .rest()
            .get(..4)
            .filter(|digits| digits.bytes().all(|b| b.is_ascii_hexdigit()));
        let unit = digits.and_then(|digits| u16::from_str_radix(digits, 16).ok());
        let unit = unit.ok_or_else(|| self.wrong())?;
        self.at += 4;
        Ok(unit)
    }

    /// The character `first` starts, with the second half taken from the escape
    /// after it when that is one.
    fn paired(&mut self, first: u16) -> Result<char, u16> {
        if let Some(character) = char::from_u32(u32::from(first)) {
            return Ok(character);
        }
        let before = self.at;
        if self.rest().starts_with("\\u") {
            self.at += 2;
            if let Ok(second) = self.unit()
                && let Some(Ok(character)) = char::decode_utf16([first, second]).next()
            {
                return Ok(character);
            }
        }
        self.at = before;
        Err(first)
    }
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;
    use crate::json::Json;

    fn text(text: &str) -> Value {
        Value::Text(text.to_owned())
    }

    #[test]
    fn every_kind_of_value_is_read() {
        let read = read(br#" {"a": [null, true, false, -0.50e+3], "b": {"c": "d"}, "e": []} "#)
            .expect("JSON");
        assert_eq!(
            read,
            Value::Object(vec![
                (
                    "a".to_owned(),
                    Value::Array(vec![
                        Value::Null,
                        Value::Bool(true),
                        Value::Bool(false),
                        // As it was written: the zero at the end is what was asked.
                        Value::Number("-0.50e+3".to_owned()),
                    ])
                ),
                (
                    "b".to_owned(),
                    Value::Object(vec![("c".to_owned(), text("d"))])
                ),
                ("e".to_owned(), Value::Array(Vec::new())),
            ])
        );
    }

    #[test]
    fn a_string_is_read_with_its_escapes() {
        for (written, meant) in [
            (r#""a\"\\\/\b\f\n\r\tb""#, "a\"\\/\u{8}\u{c}\n\r\tb"),
            (r#""a\u200bb""#, "a\u{200b}b"),
            (r#""a\ud83d\udc4db""#, "a\u{1F44D}b"),
            (r#""\\u200b""#, "\\u200b"),
            (
                "\"za\u{17c}\u{f3}\u{142}\u{107}\"",
                "za\u{17c}\u{f3}\u{142}\u{107}",
            ),
            (r#""""#, ""),
        ] {
            assert_eq!(read(written.as_bytes()), Ok(text(meant)), "{written}");
        }
    }

    /// The same escapes as in a string, and nothing else changes: the quotes and the line
    /// breaks of a text somebody pasted are part of it.
    #[test]
    fn a_text_written_with_escapes_is_read_without_quotes_around_it() {
        for (written, meant) in [
            (r"a\u00a0b", "a\u{a0}b"),
            (r"\ud83d\udc4d", "\u{1F44D}"),
            (r"C:\\temp", "C:\\temp"),
            ("\"a\"\n\tb", "\"a\"\n\tb"),
            ("a\u{200b}b", "a\u{200b}b"),
            ("", ""),
        ] {
            assert_eq!(unescaped(written), Ok(text(meant)), "{written}");
        }
        assert_eq!(unescaped(r"a\ud83d b"), Ok(Value::HalfPair(0xD83D)));
        for (wrong, at) in [
            (r"C:\Users", 3),
            (r"ab\", 3),
            (r"\u{200b}", 2),
            (r"\u12", 2),
        ] {
            assert_eq!(unescaped(wrong), Err(Unreadable::NotJson(at)), "{wrong}");
        }
    }

    #[test]
    fn half_of_a_pair_is_told_apart_from_a_text_and_the_message_is_still_read() {
        for (written, half) in [
            (r#""\ud83d""#, 0xD83D),
            (r#""a\udc4d b""#, 0xDC4D),
            // Two first halves: neither has its second.
            (r#""\ud83d\ud83d""#, 0xD83D),
            (r#""\ud83d\u0041""#, 0xD83D),
        ] {
            assert_eq!(
                read(written.as_bytes()),
                Ok(Value::HalfPair(half)),
                "{written}"
            );
        }
        let whole = read(br#"{"id": 7, "text": "\ud83d"}"#).expect("JSON");
        let members = whole.as_object().expect("an object");
        assert_eq!(member(members, "id"), Some(&Value::Number("7".to_owned())));
    }

    #[test]
    fn what_is_not_one_json_value_is_refused() {
        for wrong in [
            "",
            " ",
            "{",
            "[1,]",
            "[1 2]",
            "{\"a\"}",
            "{\"a\":}",
            "{a:1}",
            "{\"a\":1,}",
            "01",
            "1.",
            ".5",
            "+1",
            "-",
            "1e",
            "tru",
            "nul",
            "'a'",
            "\"a",
            "\"a\nb\"",
            "\"\\x\"",
            "\"\\u12\"",
            "\"\\u+123\"",
            "\"\\u12\u{17c}\"",
            "1 1",
            "{} {}",
            "\u{feff}{}",
            "NaN",
            "[",
        ] {
            assert!(
                matches!(read(wrong.as_bytes()), Err(Unreadable::NotJson(_))),
                "{wrong:?} gave {:?}",
                read(wrong.as_bytes())
            );
        }
        assert_eq!(read(b"\"\xff\""), Err(Unreadable::NotUtf8));
    }

    #[test]
    fn a_key_given_twice_is_refused_and_named() {
        let refused = read(br#"{"a": 1, "b": 2, "a": 3}"#).expect_err("two of a");
        assert_eq!(refused.to_string(), "it gives \"a\" twice");
        // One key in two objects is not that.
        assert!(read(br#"[{"a": 1}, {"a": 1}]"#).is_ok());
    }

    #[test]
    fn nesting_ends_at_the_deepest_level_and_not_in_the_stack() {
        let nested = |levels: usize| format!("{}{}", "[".repeat(levels), "]".repeat(levels));
        assert!(read(nested(DEEPEST).as_bytes()).is_ok());
        assert_eq!(
            read(nested(DEEPEST + 1).as_bytes()),
            Err(Unreadable::TooDeep)
        );
        assert_eq!(
            read("{\"a\":".repeat(200_000).as_bytes()),
            Err(Unreadable::TooDeep)
        );
    }

    #[test]
    fn what_this_program_writes_it_reads_back() {
        let hostile = "a\"\\/\u{0}\u{1f}\u{7f}\u{200b}\u{2028}\u{202e}\u{1F468}\u{200d}\u{FFFD}z";
        let written = Json::Object(vec![
            (hostile.to_owned(), Json::text(hostile)),
            ("n".to_owned(), Json::Number(-42)),
        ]);
        let meant = Value::Object(vec![
            (hostile.to_owned(), text(hostile)),
            ("n".to_owned(), Value::Number("-42".to_owned())),
        ]);
        assert_eq!(read(written.render().as_bytes()), Ok(meant.clone()));
        for escape in [|_: char| false, |c: char| !c.is_ascii()] {
            let line = written.on_one_line(escape);
            assert!(!line.contains('\n'), "{line}");
            assert_eq!(read(line.as_bytes()), Ok(meant.clone()), "{line}");
        }
    }

    /// Bytes nobody chose: a valid message with a few of them changed, taken out
    /// or doubled. The reader answers with a value or a reason, and never stops.
    #[test]
    fn a_damaged_message_is_read_or_refused_and_never_stops_the_program() {
        let whole = br#"{"jsonrpc":"2.0","id":"a\u00e9","params":{"n":[-1.5e3,true,null],"t":"\ud83d\udc4d"}}"#;
        let mut state = 0x9E37_79B9_7F4A_7C15_u64;
        let mut next = |below: usize| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            usize::try_from(state % below as u64).expect("small")
        };
        let mut read_back = 0;
        for _ in 0..20_000 {
            let mut bytes = whole.to_vec();
            for _ in 0..=next(3) {
                let at = next(bytes.len());
                match next(3) {
                    0 => bytes[at] = u8::try_from(next(256)).expect("a byte"),
                    1 => drop(bytes.remove(at)),
                    _ => bytes.insert(at, bytes[at]),
                }
            }
            if read(&bytes).is_ok() {
                read_back += 1;
            }
        }
        // Some damage lands inside a text and changes only the text.
        assert!((1_000..19_000).contains(&read_back), "{read_back}");
    }
}
