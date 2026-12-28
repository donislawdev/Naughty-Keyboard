//! How long a text is, the way each part of the world counts it: what a person sees, what
//! a program counts, words and lines.
//!
//! # What a browser would send
//!
//! A surrogate without its partner has no form in UTF-8, so a browser shows and sends the
//! replacement character in its place. It is counted as that one character of three bytes,
//! which is what a limit on the other side will meet.

use nkb_adapters::json::Object;
use nkb_core::boundary::Sizes;
use nkb_core::graphemes::Tally;
use nkb_core::hidden::{Fate, hidden};
use nkb_core::inspect::items_of_utf16;
use nkb_core::preview::is_invisible;

use crate::item;

/// The numbers a person asks for, next to the four a limit is counted in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Counted {
    sizes: Sizes,
    /// Characters as a person sees them, without spaces, tabs and line ends.
    without_spaces: usize,
    words: usize,
    lines: usize,
    /// Whether a part of the text is in a script that puts no space between words. Its
    /// words are in no number here, and the page says so.
    unspaced: bool,
}

pub fn answer(units: &[u16]) -> String {
    let counted = counted(&String::from_utf16_lossy(units));
    Object::new()
        .raw("counts", &item::sizes(counted.sizes))
        .number("without_spaces", counted.without_spaces)
        .number("words", counted.words)
        .number("lines", counted.lines)
        .flag("unspaced", counted.unspaced)
        .number("hidden", hidden_worth_saying(units))
        .close()
}

/// How many hidden characters the text has, as the page about them counts, and none when
/// the text needs every one of them. A family emoji is no reason to send anybody there.
fn hidden_worth_saying(units: &[u16]) -> usize {
    let found = hidden(&items_of_utf16(units));
    if found.iter().all(|one| matches!(one.fate, Fate::Kept(_))) {
        return 0;
    }
    found.len()
}

/// Everything in one pass, because every key typed into a box asks again.
fn counted(text: &str) -> Counted {
    let mut seen = Tally::default();
    let mut sizes = Sizes {
        graphemes: 0,
        code_points: 0,
        utf16_units: 0,
        bytes: text.len(),
    };
    let mut without_spaces = 0;
    let mut in_without_spaces = false;
    let mut pieces = Pieces::default();
    let mut line_ends = 0;
    let mut before = None;
    for character in text.chars() {
        let begins = seen.push(character);
        sizes.code_points += 1;
        sizes.utf16_units += character.len_utf16();

        // An accent put on a space is seen, so the two are no space. A joiner after one is not.
        in_without_spaces &= !begins;
        let is_seen = begins || !is_invisible(character);
        if !in_without_spaces && is_seen && !character.is_whitespace() {
            without_spaces += 1;
            in_without_spaces = true;
        }

        pieces.push(character);
        line_ends += usize::from(match character {
            '\r' => true,
            '\n' => before != Some('\r'),
            _ => false,
        });
        before = Some(character);
    }
    sizes.graphemes = seen.clusters();
    Counted {
        sizes,
        without_spaces,
        words: pieces.words(),
        lines: if text.is_empty() { 0 } else { line_ends + 1 },
        unspaced: pieces.unspaced,
    }
}

/// The pieces of a text between white space, which are its words.
///
/// A piece with nothing to see in it is none. A dash that stands alone is one, as a word
/// processor counts it. Next to a script without spaces only a piece with a letter or a digit
/// of another script is a word: there the marks around a sentence would be the only "words".
#[derive(Debug, Default)]
struct Pieces {
    seen: usize,
    with_letters: usize,
    in_seen: bool,
    in_with_letters: bool,
    unspaced: bool,
}

impl Pieces {
    fn push(&mut self, character: char) {
        if character.is_whitespace() {
            self.in_seen = false;
            self.in_with_letters = false;
            return;
        }
        if !self.in_seen && !is_invisible(character) {
            self.seen += 1;
            self.in_seen = true;
        }
        let unspaced = is_written_without_spaces(character);
        self.unspaced |= unspaced;
        if !self.in_with_letters && !unspaced && character.is_alphanumeric() {
            self.with_letters += 1;
            self.in_with_letters = true;
        }
    }

    const fn words(&self) -> usize {
        if self.unspaced {
            self.with_letters
        } else {
            self.seen
        }
    }
}

/// Whether a character is of a script that puts no space between words: the Han characters
/// and the Japanese syllables, and the scripts of South East Asia whose line breaks need a
/// dictionary (class SA of the Unicode line breaking rules, UAX #14).
const fn is_written_without_spaces(character: char) -> bool {
    matches!(
        character,
        // Thai, Lao, Myanmar, Khmer.
        '\u{E00}'..='\u{EFF}' | '\u{1000}'..='\u{109F}' | '\u{1780}'..='\u{17FF}'
        // Tai Le, New Tai Lue, Tai Tham, more Myanmar, Tai Viet, Ahom.
        | '\u{1950}'..='\u{19DF}' | '\u{1A20}'..='\u{1AAF}' | '\u{A9E0}'..='\u{A9FF}'
        | '\u{AA60}'..='\u{AADF}' | '\u{11700}'..='\u{1174F}'
        // Hiragana, Katakana, Bopomofo, and the half-width Katakana.
        | '\u{3005}'..='\u{3007}' | '\u{3041}'..='\u{312F}' | '\u{31A0}'..='\u{31BF}'
        | '\u{31F0}'..='\u{31FF}' | '\u{FF66}'..='\u{FF9F}'
        // Han.
        | '\u{3400}'..='\u{4DBF}' | '\u{4E00}'..='\u{9FFF}' | '\u{F900}'..='\u{FAFF}'
        | '\u{20000}'..='\u{3FFFF}'
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked(text: &str) -> String {
        answer(&text.encode_utf16().collect::<Vec<_>>())
    }

    /// Characters, without spaces, words, lines.
    fn four(text: &str) -> [usize; 4] {
        let counted = counted(text);
        [
            counted.sizes.graphemes,
            counted.without_spaces,
            counted.words,
            counted.lines,
        ]
    }

    #[test]
    fn a_text_is_counted_the_way_each_reader_counts_it() {
        assert_eq!(
            asked("Hi caf\u{E9} \u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}"),
            "{\"counts\":{\"graphemes\":9,\"code_points\":13,\"utf16\":16,\"bytes\":27},\
             \"without_spaces\":7,\"words\":3,\"lines\":1,\"unspaced\":false,\"hidden\":0}"
        );
    }

    #[test]
    fn spaces_lines_and_words_are_what_a_person_sees() {
        for (text, wanted) in [
            ("", [0, 0, 0, 0]),
            (" ", [1, 0, 0, 1]),
            ("a", [1, 1, 1, 1]),
            // A line end is a character, and an editor shows the empty line after the last one.
            ("a\n", [2, 1, 1, 2]),
            ("a\r\nb", [3, 2, 2, 2]),
            ("a\rb\n\nc", [6, 3, 3, 4]),
            ("well-known  fact", [16, 14, 2, 1]),
            ("this - that", [11, 9, 3, 1]),
            // A no-break space and a tab part words as a space does.
            ("10\u{A0}kg\tnet", [9, 7, 3, 1]),
            // A letter and its accent apart, and an accent that stands on a space.
            ("e\u{301} \u{301}", [2, 2, 2, 1]),
            // Nothing to see between two spaces is no word, and a joiner makes a space no letter.
            ("a \u{200B} b", [5, 3, 2, 1]),
            ("a \u{200D}b", [3, 2, 2, 1]),
        ] {
            assert_eq!(four(text), wanted, "{text:?}");
        }
    }

    #[test]
    fn a_script_without_spaces_has_no_words_to_count() {
        for (text, words, unspaced) in [
            // "Let us go to Tokyo", and a mark that stands alone.
            (
                "\u{6771}\u{4EAC}\u{3078}\u{884C}\u{3053}\u{3046}\u{3002}",
                0,
                true,
            ),
            ("\u{203B} \u{6771}\u{4EAC}", 0, true),
            ("\u{E44}\u{E17}\u{E22}", 0, true),
            // Among them, only the words of the other script.
            ("We met in \u{6771}\u{4EAC} - twice", 4, true),
            ("Tokyo\u{306F}2", 1, true),
            // Korean parts its words.
            ("\u{C548}\u{B155} \u{C138}\u{ACC4}", 2, false),
        ] {
            let counted = counted(text);
            assert_eq!(
                (counted.words, counted.unspaced),
                (words, unspaced),
                "{text:?}"
            );
        }
    }

    #[test]
    fn hidden_characters_are_said_unless_the_text_needs_them() {
        let hidden = |text: &str| hidden_worth_saying(&text.encode_utf16().collect::<Vec<_>>());
        assert_eq!(hidden("plain text\n"), 0);
        assert_eq!(hidden("\u{1F468}\u{200D}\u{1F469}"), 0);
        assert_eq!(hidden("a\u{200B}b\u{A0}c"), 2);
        // The same number as the page about them says, with the joiner that stays.
        assert_eq!(hidden("\u{1F468}\u{200D}\u{1F469}\u{200B}"), 2);
    }

    #[test]
    fn half_an_emoji_is_the_one_character_a_browser_sends() {
        let answer = answer(&[0x61, 0xD83D]);
        assert!(
            answer.contains("{\"graphemes\":2,\"code_points\":2,\"utf16\":2,\"bytes\":4}"),
            "{answer}"
        );
        assert!(answer.contains("\"hidden\":1"), "{answer}");
    }

    /// Texts put together at random from what texts trip over, the same ones on every run.
    fn random_texts() -> impl Iterator<Item = Vec<u16>> {
        const PARTS: [&str; 16] = [
            "a",
            "Z",
            "7",
            " ",
            "  ",
            "\n",
            "\r\n",
            "\r",
            "\t",
            "-",
            "\u{E9}",
            "\u{301}",
            "\u{200B}",
            "\u{1F468}\u{200D}\u{1F469}",
            "\u{6771}",
            "\u{A0}",
        ];
        let mut state = 0x2026_1228_u32;
        let mut next = move |below: usize| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            usize::try_from(state >> 16).unwrap_or(0) % below
        };
        (0..4_000).map(move |_| {
            let mut units = Vec::new();
            for _ in 0..next(12) {
                match PARTS.get(next(PARTS.len() + 1)) {
                    Some(part) => units.extend(part.encode_utf16()),
                    // Any unit at all, half an emoji among them.
                    None => units.push(u16::try_from(next(0x1_0000)).unwrap_or(0)),
                }
            }
            units
        })
    }

    #[test]
    fn any_text_is_counted_as_the_standard_library_counts_it() {
        let mut with_words = 0;
        for units in random_texts() {
            let text = String::from_utf16_lossy(&units);
            let counted = counted(&text);
            assert_eq!(counted.sizes, Sizes::of(&text), "{text:?}");
            assert_eq!(counted.sizes.utf16_units, units.len(), "{text:?}");
            let plain = text.replace("\r\n", "\n").replace('\r', "\n");
            let lines = if text.is_empty() {
                0
            } else {
                plain.split('\n').count()
            };
            assert_eq!(counted.lines, lines, "{text:?}");
            assert!(
                counted.without_spaces <= counted.sizes.graphemes,
                "{text:?}"
            );
            assert!(counted.words <= counted.without_spaces, "{text:?}");
            if !counted.unspaced
                && !text
                    .chars()
                    .any(|one| is_invisible(one) && !one.is_whitespace())
            {
                assert_eq!(counted.words, text.split_whitespace().count(), "{text:?}");
                with_words += usize::from(counted.words > 1);
            }
        }
        assert!(
            with_words > 300,
            "only {with_words} texts had words to compare"
        );
    }
}
