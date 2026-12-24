//! One character of a text, and the counts of a whole one, as the answers write them.

use nkb_adapters::character_cells::{cells, label, on_mark_base};
use nkb_adapters::json::Object;
use nkb_core::boundary::Sizes;
use nkb_core::character::Unnamed;
use nkb_core::inspect::{Described, Summary};
use nkb_core::preview::is_invisible;

/// Its code point and its name in the standard, and the character itself where there is
/// something to see. A surrogate without its partner is named by its code point label.
pub fn described(what: &Described) -> Object {
    let cells = cells(what);
    let (name, shown) = match what {
        Described::Character {
            character,
            category,
            ..
        } => (
            cells.name,
            (!is_invisible(*character)).then(|| on_mark_base(*character, *category)),
        ),
        Described::LoneSurrogate(unit) => (label(Unnamed::Surrogate, u32::from(*unit)), None),
        Described::BadByte(_) => (cells.name, None),
    };
    Object::new()
        .text_if("code_point", cells.code_point.as_deref())
        .text("name", &name)
        .text_if("character", shown.as_deref())
}

/// How long the whole text is, in the units a limit is counted in.
pub fn counts(of: &Summary) -> String {
    Object::new()
        .number("graphemes", of.graphemes)
        .number("code_points", of.code_points + of.lone_surrogates)
        .number("utf16", of.utf16_units + of.lone_surrogates)
        .number("bytes", of.bytes)
        .close()
}

/// The same for a text made here.
pub fn sizes(of: Sizes) -> String {
    Object::new()
        .number("graphemes", of.graphemes)
        .number("code_points", of.code_points)
        .number("utf16", of.utf16_units)
        .number("bytes", of.bytes)
        .close()
}
