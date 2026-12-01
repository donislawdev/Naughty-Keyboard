//! One item of a text, written out: the cells of a table row and the members
//! of a JSON item. `nkb tool inspect` writes every item this way and
//! `nkb tool compare` the items where two texts differ, so an item reads the
//! same in both.

use crate::json::Json;
use nkb_core::character::{Category, Unnamed};
use nkb_core::inspect::{Described, Row};
use nkb_core::text::LiteralText;

/// How much text gathers before it goes out: 64 KiB.
const BLOCK: usize = 64 * 1024;

/// Rows gathered into blocks before they go to standard output.
///
/// Every write to standard output is flushed (`D114`), so a megabyte of text
/// written a row at a time is a million writes and flushes. Measured
/// 2026-12-01 on Windows, release build, `nkb tool inspect` on a megabyte of
/// letters into a file: 9 seconds for the table and 15 for the JSON a row at
/// a time, 3.3 and 5.1 in blocks, the same bytes. A block is still written
/// and flushed whole, and a reader that left is still noticed, one block late
/// at most.
pub(super) struct Blocks<F: FnMut(&str) -> bool> {
    put: F,
    gathered: String,
}

impl<F: FnMut(&str) -> bool> Blocks<F> {
    /// Blocks that go out through `put`, which answers whether somebody is
    /// still reading.
    pub(super) const fn new(put: F) -> Self {
        Self {
            put,
            gathered: String::new(),
        }
    }

    /// Adds a piece, and sends the block on once it is full. Answers whether
    /// somebody is still reading.
    pub(super) fn push(&mut self, piece: &str) -> bool {
        self.gathered.push_str(piece);
        self.gathered.len() < BLOCK || self.send()
    }

    /// Sends what has gathered.
    pub(super) fn send(&mut self) -> bool {
        if self.gathered.is_empty() {
            return true;
        }
        let open = (self.put)(&self.gathered);
        self.gathered.clear();
        open
    }
}

/// Drawn in front of a mark shown alone, as the code charts of the standard
/// draw it, so the mark has something to sit on: U+25CC DOTTED CIRCLE.
const MARK_BASE: char = '\u{25CC}';

/// The version of the standard the names and categories come from.
pub(super) fn unicode() -> String {
    let (major, minor, patch) = nkb_core::UNICODE_VERSION;
    format!("{major}.{minor}.{patch}")
}

/// The cells of one row of a table.
pub(super) struct Cells {
    pub(super) grapheme: String,
    pub(super) shown: String,
    pub(super) code_point: String,
    pub(super) category: String,
    pub(super) utf8: String,
    pub(super) utf16: String,
    pub(super) name: String,
}

/// A character as a pack file would write it when it stands alone. Anything a
/// reader would not see, or a terminal would act on, comes out escaped.
fn escaped(character: char) -> String {
    LiteralText::new(character.to_string()).escape().to_string()
}

/// A character as a table shows it: escaped when it cannot be seen, on a
/// dotted circle when it is a mark, as itself otherwise.
fn shown(character: char, category: Category) -> String {
    let written = escaped(character);
    if written != character.to_string() {
        written
    } else if category.is_mark() {
        format!("{MARK_BASE}{character}")
    } else {
        written
    }
}

fn hex_bytes(character: char) -> String {
    let mut buffer = [0u8; 4];
    let bytes: Vec<String> = character
        .encode_utf8(&mut buffer)
        .bytes()
        .map(|byte| format!("{byte:02X}"))
        .collect();
    bytes.join(" ")
}

fn hex_units(character: char) -> String {
    let mut buffer = [0u16; 2];
    let units: Vec<String> = character
        .encode_utf16(&mut buffer)
        .iter()
        .map(|unit| format!("{unit:04X}"))
        .collect();
    units.join(" ")
}

/// The code point label of section 4.8 of the standard, `<control-000A>`.
fn label(unnamed: Unnamed, code: u32) -> String {
    format!("<{}-{code:04X}>", unnamed.label_word())
}

pub(super) fn cells(row: &Row) -> Cells {
    let grapheme = row
        .grapheme
        .map_or_else(|| "-".to_owned(), |n| n.to_string());
    let dash = || "-".to_owned();
    match &row.what {
        Described::Character {
            character,
            category,
            name,
            unnamed,
            unicode_1_name,
        } => {
            let code = u32::from(*character);
            let named = match (name, unnamed) {
                (Some(name), _) => name.clone(),
                (None, Some(unnamed)) => label(*unnamed, code),
                (None, None) => dash(),
            };
            Cells {
                grapheme,
                shown: shown(*character, *category),
                code_point: format!("U+{code:04X}"),
                category: category.abbreviation().to_owned(),
                utf8: hex_bytes(*character),
                utf16: hex_units(*character),
                name: unicode_1_name.map_or(named.clone(), |old| format!("{named} {old}")),
            }
        }
        Described::BadByte(byte) => Cells {
            grapheme,
            shown: dash(),
            code_point: dash(),
            category: dash(),
            utf8: format!("{byte:02X}"),
            utf16: dash(),
            name: "(a byte that is not UTF-8)".to_owned(),
        },
        Described::LoneSurrogate(unit) => Cells {
            grapheme,
            shown: dash(),
            code_point: format!("U+{unit:04X}"),
            category: Category::Cs.abbreviation().to_owned(),
            utf8: dash(),
            utf16: format!("{unit:04X}"),
            name: format!(
                "{} (a lone surrogate)",
                label(Unnamed::Surrogate, u32::from(*unit))
            ),
        },
    }
}

fn text_or_null(value: Option<String>) -> Json {
    value.map_or(Json::Null, Json::Text)
}

/// One item as JSON. Every item has every member, `null` where it has nothing
/// to say, so a script reads one shape.
pub(super) fn row_json(row: &Row) -> Json {
    let (kind, character, category, name, label_, old, utf8, utf16, code) = match &row.what {
        Described::Character {
            character,
            category,
            name,
            unnamed,
            unicode_1_name,
        } => {
            let code = u32::from(*character);
            (
                "character",
                Some(*character),
                Some(*category),
                name.clone(),
                unnamed.map(|unnamed| label(unnamed, code)),
                unicode_1_name.map(str::to_owned),
                Some(hex_bytes(*character)),
                Some(hex_units(*character)),
                Some(code),
            )
        }
        Described::BadByte(byte) => (
            "bad-byte",
            None,
            None,
            None,
            None,
            None,
            Some(format!("{byte:02X}")),
            None,
            None,
        ),
        Described::LoneSurrogate(unit) => {
            let code = u32::from(*unit);
            (
                "lone-surrogate",
                None,
                Some(Category::Cs),
                None,
                Some(label(Unnamed::Surrogate, code)),
                None,
                None,
                Some(format!("{unit:04X}")),
                Some(code),
            )
        }
    };
    Json::Object(vec![
        ("position".to_owned(), Json::count(row.position)),
        ("kind".to_owned(), Json::text(kind)),
        (
            "grapheme".to_owned(),
            row.grapheme.map_or(Json::Null, Json::count),
        ),
        (
            "code_point".to_owned(),
            text_or_null(code.map(|code| format!("U+{code:04X}"))),
        ),
        (
            "character".to_owned(),
            text_or_null(character.map(String::from)),
        ),
        ("escaped".to_owned(), text_or_null(character.map(escaped))),
        (
            "category".to_owned(),
            text_or_null(category.map(|c| c.abbreviation().to_owned())),
        ),
        ("name".to_owned(), text_or_null(name)),
        ("label".to_owned(), text_or_null(label_)),
        ("unicode_1_name".to_owned(), text_or_null(old)),
        ("utf8".to_owned(), text_or_null(utf8)),
        ("utf16".to_owned(), text_or_null(utf16)),
    ])
}
