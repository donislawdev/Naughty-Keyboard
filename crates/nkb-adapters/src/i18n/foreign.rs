//! Text the tool did not write, made fit for a sentence: a part of the settings
//! file, the name of a program, a path, a character a keyboard layout types.
//!
//! Escaped, a control character in it cannot start a second, made-up line in
//! the palette's message band or in a window. Cut where it may be long, it
//! cannot push the palette off the screen.

use std::path::Path;

use nkb_core::text::escaped_prose;

/// At most `longest` characters of `text`, control characters and quotes
/// escaped, with three dots where it was cut.
pub(super) fn shown_text(text: &str, longest: usize) -> String {
    let mut shown: String = text.chars().take(longest).collect::<String>();
    shown = shown.escape_debug().to_string();
    if text.chars().count() > longest {
        shown.push_str("...");
    }
    shown
}

/// A character by its number, `U+00E9`: the Unicode standard's own notation,
/// which reads the same in every language and which a tester can paste into a
/// search.
pub(super) fn code_point(character: char) -> String {
    format!("U+{:04X}", u32::from(character))
}

/// A character a keyboard layout types, fit for a sentence: as it is when it
/// prints as itself, otherwise as its code point - `U+0301`, `U+0022`.
///
/// The character comes from the system, not from us. A combining mark drawn
/// as it is lands on the quote before it, a quote would close the quotes
/// around it, and a control character would not show at all. The code point
/// is the one form that reads the same in every one of those cases - and it
/// has no brace, which a finished sentence must not hold.
pub(super) fn shown_character(character: char) -> String {
    if character.escape_debug().eq(core::iter::once(character)) {
        character.to_string()
    } else {
        code_point(character)
    }
}

/// A path for a sentence or a window: lossy where the system's name is not
/// Unicode, and escaped as somebody else's text.
#[must_use]
pub fn shown_path(path: &Path) -> String {
    escaped_prose(&path.to_string_lossy())
}
