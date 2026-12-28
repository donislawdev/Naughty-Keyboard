//! The module of the tools on the project's website: what a page may ask about a text,
//! compiled to WebAssembly.
//!
//! # Facts, not sentences
//!
//! A page is in one of many languages, and its words stand in `web/i18n/`. So an answer
//! holds numbers, positions, names of the Unicode standard and identifiers, and the
//! page's script finds the words for them. The identifiers are the ones the program's
//! own documents use where it has them.
//!
//! # A text comes in as code units
//!
//! A string of JavaScript may hold a surrogate without its partner, and turned into a
//! string of Rust it would come out as another character. The script hands over the code
//! units, one number each, as the browser extension does.
//!
//! # What this package must never do
//!
//! Send anything, or ask the system anything. The page forbids its scripts every
//! connection, and `web/build_tools.py` refuses a module that imports anything but the
//! bridge `wasm-bindgen` writes.

#![forbid(unsafe_code)]

mod compare;
mod count;
mod inspect;
mod item;
mod length;

use nkb_core::inspect::items_of_utf16;
use wasm_bindgen::prelude::wasm_bindgen;

/// The most code units a text may have. A longer one is not read at all, and the page
/// says so: half an answer about a text would pass for a whole one.
///
/// Every key typed into a box works the answer out again. Measured on 2026-12-23 at this
/// length: 70 ms for the hidden characters and 210 ms for a comparison.
pub const LONGEST_TEXT: usize = 200_000;

/// The same for a text that is only counted, which takes far less: a long novel. Measured on
/// 2026-12-28 at this length: from 70 to 170 ms, which is less than a browser takes to draw it.
pub const LONGEST_COUNTED: usize = 1_000_000;

/// The most characters [`text_of_length`] makes, which is the most the program does.
pub use nkb_core::boundary::MAX_LIMIT;

/// [`LONGEST_TEXT`], for the page to say it.
#[wasm_bindgen]
#[must_use]
pub fn longest_text() -> usize {
    LONGEST_TEXT
}

/// The hidden characters of a text and the text without them, as JSON, or an empty
/// string for a text longer than [`LONGEST_TEXT`].
#[wasm_bindgen]
#[must_use]
pub fn inspected(text: &[u16]) -> String {
    if text.len() > LONGEST_TEXT {
        return String::new();
    }
    inspect::answer(&items_of_utf16(text))
}

/// [`LONGEST_COUNTED`], for the page to keep to it.
#[wasm_bindgen]
#[must_use]
pub fn longest_counted_text() -> usize {
    LONGEST_COUNTED
}

/// How long a text is in every unit a person or a program counts in, as JSON, or an empty
/// string for a text longer than [`LONGEST_COUNTED`].
#[wasm_bindgen]
#[must_use]
pub fn counted(text: &[u16]) -> String {
    if text.len() > LONGEST_COUNTED {
        return String::new();
    }
    count::answer(text)
}

/// Whether two texts are the same, and where they are not, as JSON, or an empty string
/// when one of them is longer than [`LONGEST_TEXT`].
#[wasm_bindgen]
#[must_use]
pub fn compared(first: &[u16], second: &[u16]) -> String {
    if first.len().max(second.len()) > LONGEST_TEXT {
        return String::new();
    }
    compare::answer(&items_of_utf16(first), &items_of_utf16(second))
}

/// The longest text [`text_of_length`] makes, in any unit.
#[wasm_bindgen]
#[must_use]
pub fn longest_made_text() -> u32 {
    nkb_core::boundary::MAX_LIMIT
}

/// A text exactly `length` long in `unit`, made of `fill`, as JSON, or an empty string
/// when there is none: a length out of range, a word that is no unit or fill, or fewer
/// bytes than one character of the fill has.
#[wasm_bindgen]
#[must_use]
pub fn text_of_length(length: u32, unit: &str, fill: &str) -> String {
    length::answer(length, unit, fill).unwrap_or_default()
}
