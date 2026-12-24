//! One item of a text, written out: the cells of a table row and the members
//! of a JSON item. `nkb tool inspect` writes every item this way and
//! `nkb tool compare` the items where two texts differ, so an item reads the
//! same in both.

use crate::json::Json;
use nkb_adapters::character_cells::{self, hex_bytes, hex_units, label, on_mark_base};
use nkb_adapters::english::{listed, plural};
use nkb_core::character::{Category, Unnamed};
use nkb_core::inspect::{Described, Row, Summary};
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

/// What a text holds that the four counts of it leave out, as one phrase, or
/// `None` when the counts say it all.
pub(super) fn not_counted(counted: &Summary) -> Option<String> {
    let mut apart = Vec::new();
    if counted.bad_bytes > 0 {
        let verb = if counted.bad_bytes == 1 { "is" } else { "are" };
        apart.push(format!(
            "{} that {verb} not UTF-8",
            plural(counted.bad_bytes, "byte")
        ));
    }
    if counted.lone_surrogates > 0 {
        apart.push(plural(counted.lone_surrogates, "lone surrogate"));
    }
    (!apart.is_empty()).then(|| listed(&apart))
}

/// The version of the standard the names and categories come from.
pub(super) fn unicode() -> String {
    character_cells::unicode_version()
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

/// `cell` with spaces after it up to `width` columns of a terminal. A
/// nonspacing or enclosing mark sits on the character before it and takes no
/// column, so the mark of a row, drawn on its dotted circle, is one column
/// wide and the cells after it stay in line. A wide character, which most
/// terminals draw two columns wide, is counted as one: the table has no East
/// Asian Width to go by.
pub(super) fn padded(cell: &str, width: usize) -> String {
    let columns = cell
        .chars()
        .filter(|c| {
            !matches!(
                nkb_core::character::category(*c),
                Category::Mn | Category::Me
            )
        })
        .count();
    format!("{cell}{}", " ".repeat(width.saturating_sub(columns)))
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
    if written == character.to_string() {
        on_mark_base(character, category)
    } else {
        written
    }
}

pub(super) fn cells(row: &Row) -> Cells {
    let dash = || "-".to_owned();
    let shared = character_cells::cells(&row.what);
    let shown = match &row.what {
        Described::Character {
            character,
            category,
            ..
        } => shown(*character, *category),
        Described::BadByte(_) | Described::LoneSurrogate(_) => dash(),
    };
    Cells {
        grapheme: row.grapheme.map_or_else(dash, |n| n.to_string()),
        shown,
        code_point: shared.code_point.unwrap_or_else(dash),
        category: shared.category.map_or_else(dash, str::to_owned),
        utf8: shared.utf8.unwrap_or_else(dash),
        utf16: shared.utf16.unwrap_or_else(dash),
        name: shared.name,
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
            text_or_null(code.map(character_cells::code_point)),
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

#[cfg(test)]
mod tests {
    use super::padded;

    #[test]
    fn a_mark_on_its_dotted_circle_takes_one_column_like_any_character() {
        let mark = "\u{25CC}\u{301}";
        let enclosed = "\u{25CC}\u{20DD}";
        for cell in ["c", mark, enclosed] {
            assert_eq!(
                padded(cell, 10),
                format!("{cell}{}", " ".repeat(9)),
                "{cell:?}"
            );
        }
        let escaped = format!("{}u0020", '\\');
        assert_eq!(padded(&escaped, 10), format!("{escaped}    "));
        assert_eq!(padded("abcdefghijkl", 10), "abcdefghijkl");
    }
}
