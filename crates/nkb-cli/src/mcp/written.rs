//! How an answer is written for a model: which characters go out as escapes, and how
//! long an answer may be.

use crate::json::Json;
use nkb_core::character::{Category, category};
use nkb_core::normalization::may_change;
use nkb_core::text::needs_escaping;

/// The largest answer a tool gives, in bytes. A model pays for every one of them, and
/// an app may cut a longer answer off without a word.
pub(super) const LARGEST_ANSWER: usize = 16 * 1024;

/// JSON on one line, with every character a model could lose as its escape.
pub(super) fn written(json: &Json) -> String {
    json.on_one_line(is_lost_in_a_copy)
}

/// The same for the answer of a tool, or a refusal when it is too long. The tools keep
/// their answers short themselves. This holds for the text nobody thought of.
pub(super) fn answer(json: &Json) -> Result<String, String> {
    let text = written(json);
    if text.len() > LARGEST_ANSWER {
        return Err(format!(
            "this answer would take {} bytes, and an app may cut off more than {LARGEST_ANSWER}. Ask about less in one call.",
            text.len()
        ));
    }
    Ok(text)
}

/// Whether an answer is short enough to be sent.
pub(super) fn fits(json: &Json) -> bool {
    written(json).len() <= LARGEST_ANSWER
}

/// The start of a text that somebody else wrote, as far as `most` characters.
pub(super) fn start_of(text: &str, most: usize) -> String {
    match text.char_indices().nth(most) {
        None => text.to_owned(),
        Some((end, _)) => {
            let mut start = text.get(..end).unwrap_or_default().to_owned();
            start.push('\u{2026}');
            start
        }
    }
}

/// Whether a model would lose or change this character on the way from an answer into
/// the code it writes: one nobody sees, one with no meaning of its own yet, and one
/// that a normalized copy replaces or joins to its neighbour - an accent that stands
/// alone, a Kelvin sign that becomes a K. The escape survives where the character
/// does not.
fn is_lost_in_a_copy(character: char) -> bool {
    !character.is_ascii()
        && (needs_escaping(character, false)
            || may_change(character.encode_utf8(&mut [0; 4]))
            || matches!(
                category(character),
                Category::Co | Category::Cn | Category::Cs
            ))
        || character == '\u{7F}'
}
