//! One item of a text, written out the way the tools show it (`D207`): its
//! code point, name, general category and bytes. `nkb tool` writes them into
//! a table and the "Tools" window into its list, from here, so an item reads
//! the same on both faces.
//!
//! The notation is the standard's, not a language's: `U+0041`, bytes in
//! hexadecimal, the code point label of section 4.8 (`<control-000A>`), the
//! names of the character database. Only the words for an item that is not a
//! character are the palette's language (`i18n`).
//!
//! What each face shows of the character itself differs, and stays with each:
//! the command line writes an invisible character escaped, as a pack file
//! does, and the window draws the palette's marker in its own colour. Both
//! put a mark on [`MARK_BASE`].

use nkb_core::character::{Category, Unnamed};
use nkb_core::inspect::Described;

use crate::i18n;

/// Drawn in front of a mark shown alone, as the code charts of the standard
/// draw it, so the mark has something to sit on: U+25CC DOTTED CIRCLE.
pub const MARK_BASE: char = '\u{25CC}';

/// The cells every face writes the same way.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cells {
    /// `U+0041`, or nothing for a byte that is not UTF-8.
    pub code_point: Option<String>,
    /// The two letters of the general category, or nothing for a byte.
    pub category: Option<&'static str>,
    /// The bytes in UTF-8, `CC 81`. A byte that is not UTF-8 is its own byte,
    /// and a lone surrogate has none.
    pub utf8: Option<String>,
    /// The units in UTF-16, `0301`. A byte that is not UTF-8 has none.
    pub utf16: Option<String>,
    /// The name, with the Unicode 1.0 name of a control after it - or the
    /// code point label of a character without a name, or what the item is.
    pub name: String,
}

/// The version of the standard the names and categories come from: `17.0.0`.
#[must_use]
pub fn unicode_version() -> String {
    let (major, minor, patch) = nkb_core::UNICODE_VERSION;
    format!("{major}.{minor}.{patch}")
}

/// A code point as the standard writes it, four digits at least: `U+0041`.
#[must_use]
pub fn code_point(code: u32) -> String {
    format!("U+{code:04X}")
}

/// The bytes of a character in UTF-8, in hexadecimal: `C3 A9`.
#[must_use]
pub fn hex_bytes(character: char) -> String {
    let mut buffer = [0u8; 4];
    let bytes: Vec<String> = character
        .encode_utf8(&mut buffer)
        .bytes()
        .map(|byte| format!("{byte:02X}"))
        .collect();
    bytes.join(" ")
}

/// The units of a character in UTF-16, in hexadecimal: `D83D DE00`.
#[must_use]
pub fn hex_units(character: char) -> String {
    let mut buffer = [0u16; 2];
    let units: Vec<String> = character
        .encode_utf16(&mut buffer)
        .iter()
        .map(|unit| format!("{unit:04X}"))
        .collect();
    units.join(" ")
}

/// The code point label of section 4.8 of the standard, `<control-000A>`.
#[must_use]
pub fn label(unnamed: Unnamed, code: u32) -> String {
    format!("<{}-{code:04X}>", unnamed.label_word())
}

/// A character on [`MARK_BASE`] when it is a mark, which shown alone would
/// sit on whatever stands before it - itself otherwise.
#[must_use]
pub fn on_mark_base(character: char, category: Category) -> String {
    if category.is_mark() {
        format!("{MARK_BASE}{character}")
    } else {
        character.to_string()
    }
}

/// The cells of one item.
#[must_use]
pub fn cells(what: &Described) -> Cells {
    match what {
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
                (None, None) => "-".to_owned(),
            };
            Cells {
                code_point: Some(code_point(code)),
                category: Some(category.abbreviation()),
                utf8: Some(hex_bytes(*character)),
                utf16: Some(hex_units(*character)),
                name: unicode_1_name.map_or(named.clone(), |old| format!("{named} {old}")),
            }
        }
        Described::BadByte(byte) => Cells {
            code_point: None,
            category: None,
            utf8: Some(format!("{byte:02X}")),
            utf16: None,
            name: i18n::bad_byte_name().to_owned(),
        },
        Described::LoneSurrogate(unit) => {
            let code = u32::from(*unit);
            Cells {
                code_point: Some(code_point(code)),
                category: Some(Category::Cs.abbreviation()),
                utf8: None,
                utf16: Some(format!("{unit:04X}")),
                name: i18n::lone_surrogate_name(&label(Unnamed::Surrogate, code)),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nkb_core::inspect::describe;

    #[test]
    fn a_character_is_written_in_the_notation_of_the_standard() {
        let acute = cells(&describe('\u{301}'));
        assert_eq!(acute.code_point.as_deref(), Some("U+0301"));
        assert_eq!(acute.category, Some("Mn"));
        assert_eq!(acute.utf8.as_deref(), Some("CC 81"));
        assert_eq!(acute.utf16.as_deref(), Some("0301"));
        assert_eq!(acute.name, "COMBINING ACUTE ACCENT");
        let face = cells(&describe('\u{1F600}'));
        assert_eq!(face.utf8.as_deref(), Some("F0 9F 98 80"));
        assert_eq!(face.utf16.as_deref(), Some("D83D DE00"));
    }

    #[test]
    fn a_control_gets_its_label_and_its_old_name() {
        assert_eq!(cells(&describe('\n')).name, "<control-000A> LINE FEED (LF)");
    }

    #[test]
    fn an_item_that_is_not_a_character_says_what_it_is() {
        let byte = cells(&Described::BadByte(0xFF));
        assert_eq!(byte.code_point, None);
        assert_eq!(byte.utf8.as_deref(), Some("FF"));
        assert_eq!(byte.name, "(a byte that is not UTF-8)");
        let lone = cells(&Described::LoneSurrogate(0xD800));
        assert_eq!(lone.code_point.as_deref(), Some("U+D800"));
        assert_eq!(lone.category, Some("Cs"));
        assert_eq!(lone.utf8, None);
        assert_eq!(lone.name, "<surrogate-D800> (a lone surrogate)");
    }

    #[test]
    fn a_mark_alone_sits_on_a_dotted_circle_and_a_letter_on_nothing() {
        assert_eq!(on_mark_base('\u{301}', Category::Mn), "\u{25CC}\u{301}");
        assert_eq!(on_mark_base('a', Category::Ll), "a");
    }
}
