//! The four normalization forms of UAX #15: NFD, NFC, NFKD and NFKC.
//!
//! # The algorithm is the standard's
//!
//! Three steps, as section 3.11 of the standard states them:
//!
//! 1. Decompose every character, again and again until nothing decomposes:
//!    by its canonical mapping, and for NFKD and NFKC by its compatibility
//!    mapping too. A Hangul syllable comes apart by arithmetic (`hangul`).
//! 2. Put every run of combining marks in canonical order: a stable sort by
//!    combining class, which never moves a mark across a character of class 0.
//! 3. For NFC and NFKC, compose again. A character joins the last starter
//!    before it when nothing between them blocks it and the two are a primary
//!    composite: a canonical mapping of two characters that
//!    `Full_Composition_Exclusion` does not exclude.
//!
//! The mappings are kept one level deep, the way `UnicodeData.txt` writes
//! them, so the table reads line by line against the file, and the recursion
//! of step 1 is code. `tests/normalization_conformance.rs` writes the table
//! from the files and runs the whole conformance suite of the standard,
//! `NormalizationTest.txt`, and every code point the suite leaves out.
//!
//! # What it costs
//!
//! Every step is linear in the text, apart from sorting a run of marks, which
//! is `n log n` in the length of the run. A character decomposes into 18 at
//! most (`U+FDFA`), so the worst megabyte becomes some tens of megabytes of
//! characters for a moment - the limits of the callers keep it there.

use super::combining_class;
use super::mappings::{COMPOSITIONS, DECOMPOSITIONS, EXPANSIONS};
use crate::hangul;

/// A normalization form.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    /// Canonical composition: what most systems store.
    Nfc,
    /// Canonical decomposition: what the file systems of macOS keep a name in.
    Nfd,
    /// Compatibility composition: also folds fullwidth letters, ligatures,
    /// superscripts and their kind into plain ones.
    Nfkc,
    /// Compatibility decomposition.
    Nfkd,
}

impl Form {
    /// The four, in the order the standard's tables give them a column.
    pub const ALL: [Self; 4] = [Self::Nfc, Self::Nfd, Self::Nfkc, Self::Nfkd];

    /// The name the standard gives the form.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Nfc => "NFC",
            Self::Nfd => "NFD",
            Self::Nfkc => "NFKC",
            Self::Nfkd => "NFKD",
        }
    }

    const fn compatibility(self) -> bool {
        matches!(self, Self::Nfkc | Self::Nfkd)
    }

    const fn composes(self) -> bool {
        matches!(self, Self::Nfc | Self::Nfkc)
    }
}

/// `text` in normalization form `form`.
#[must_use]
pub fn normalize(text: &str, form: Form) -> String {
    let mut characters = Vec::with_capacity(text.len());
    for character in text.chars() {
        decompose(character, form.compatibility(), &mut characters);
    }
    order_marks(&mut characters);
    if form.composes() {
        characters = composed(&characters);
    }
    characters.into_iter().collect()
}

/// The mapping of one character as `UnicodeData.txt` writes it: whether it
/// is a compatibility mapping, and its characters.
fn mapping(character: char) -> Option<(bool, &'static [char])> {
    let code = u32::from(character);
    let at = DECOMPOSITIONS
        .binary_search_by_key(&code, |&(listed, ..)| listed)
        .ok()?;
    let &(_, compatibility, start, length) = DECOMPOSITIONS.get(at)?;
    let start = usize::from(start);
    let parts = EXPANSIONS.get(start..start + usize::from(length))?;
    Some((compatibility, parts))
}

/// Writes the full decomposition of one character to `out`.
fn decompose(character: char, compatibility: bool, out: &mut Vec<char>) {
    if let Some((leading, vowel, trailing)) = hangul::parts(u32::from(character)) {
        out.extend(char::from_u32(hangul::LEADING_BASE + leading));
        out.extend(char::from_u32(hangul::VOWEL_BASE + vowel));
        if trailing != 0 {
            out.extend(char::from_u32(hangul::TRAILING_BASE + trailing));
        }
        return;
    }
    match mapping(character) {
        Some((is_compatibility, parts)) if compatibility || !is_compatibility => {
            for &part in parts {
                decompose(part, compatibility, out);
            }
        }
        _ => out.push(character),
    }
}

/// Sorts every run of characters of a class other than 0 by class, keeping
/// the order of equal classes.
fn order_marks(characters: &mut [char]) {
    let mut start = 0;
    while start < characters.len() {
        let run = characters
            .get(start..)
            .unwrap_or_default()
            .iter()
            .take_while(|&&character| combining_class(character) != 0)
            .count();
        if run > 1
            && let Some(marks) = characters.get_mut(start..start + run)
        {
            marks.sort_by_key(|&mark| combining_class(mark));
        }
        start += run.max(1);
    }
}

/// The character two characters compose into, if they are a primary
/// composite or the parts of a Hangul syllable.
fn composite(first: char, second: char) -> Option<char> {
    let (a, b) = (u32::from(first), u32::from(second));
    if let Some(syllable) = hangul::leading_and_vowel(a, b).or_else(|| hangul::with_trailing(a, b))
    {
        return char::from_u32(syllable);
    }
    let at = COMPOSITIONS
        .binary_search_by_key(&(first, second), |&(x, y, _)| (x, y))
        .ok()?;
    COMPOSITIONS.get(at).map(|&(_, _, made)| made)
}

/// Canonical composition of a decomposed text in canonical order.
///
/// A character is blocked from the last starter when a character between them
/// has class 0 or a class not below its own. In canonical order that is the
/// last character kept since the starter, so one class is all it remembers.
fn composed(characters: &[char]) -> Vec<char> {
    let mut out: Vec<char> = Vec::with_capacity(characters.len());
    // Where the last starter stands in `out`.
    let mut starter: Option<usize> = None;
    // The class of the last character kept after that starter, `None` while
    // the starter is the last character kept.
    let mut between: Option<u8> = None;
    for &character in characters {
        let class = combining_class(character);
        let blocked = between.is_some_and(|last| last == 0 || last >= class);
        if !blocked
            && let Some(slot) = starter.and_then(|at| out.get_mut(at))
            && let Some(made) = composite(*slot, character)
        {
            *slot = made;
            continue;
        }
        if class == 0 {
            starter = Some(out.len());
            between = None;
        } else {
            between = Some(class);
        }
        out.push(character);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    // The suite of the standard runs in `tests/normalization_conformance.rs`.
    // These are the cases a reader of this file can check by eye.

    #[test]
    fn a_letter_and_its_accent_compose_and_come_apart() {
        assert_eq!(normalize("e\u{301}", Form::Nfc), "\u{E9}");
        assert_eq!(normalize("\u{E9}", Form::Nfd), "e\u{301}");
        assert_eq!(normalize("\u{E9}", Form::Nfc), "\u{E9}");
    }

    #[test]
    fn compatibility_characters_fold_only_in_the_k_forms() {
        assert_eq!(normalize("\u{FF21}", Form::Nfc), "\u{FF21}", "fullwidth A");
        assert_eq!(normalize("\u{FF21}", Form::Nfkc), "A");
        assert_eq!(normalize("\u{FB01}", Form::Nfkd), "fi", "the ligature");
    }

    #[test]
    fn a_canonical_mapping_through_a_compatibility_one_parts_ways_by_form() {
        // LONG S WITH DOT ABOVE is canonically a long s and a dot, and the
        // long s is a compatibility s.
        assert_eq!(normalize("\u{1E9B}", Form::Nfd), "\u{17F}\u{307}");
        assert_eq!(normalize("\u{1E9B}", Form::Nfkd), "s\u{307}");
        assert_eq!(normalize("\u{1E9B}", Form::Nfkc), "\u{1E61}");
    }

    #[test]
    fn marks_are_put_in_canonical_order_and_the_first_free_one_composes() {
        // Dot above (230) before dot below (220): the order turns, and the
        // dot below, now first, composes with the D.
        assert_eq!(normalize("D\u{307}\u{323}", Form::Nfd), "D\u{323}\u{307}");
        assert_eq!(normalize("D\u{307}\u{323}", Form::Nfc), "\u{1E0C}\u{307}");
    }

    #[test]
    fn a_mark_of_the_same_class_in_between_blocks() {
        // Two acutes of class 230: the first composes, the second is blocked
        // by it and stays.
        assert_eq!(normalize("a\u{301}\u{301}", Form::Nfc), "\u{E1}\u{301}");
    }

    #[test]
    fn an_excluded_composite_comes_apart_and_stays_apart() {
        // U+0958 DEVANAGARI LETTER QA is excluded from composition.
        assert_eq!(normalize("\u{958}", Form::Nfc), "\u{915}\u{93C}");
        // U+212B ANGSTROM SIGN is a singleton: it becomes A with a ring.
        assert_eq!(normalize("\u{212B}", Form::Nfc), "\u{C5}");
    }

    #[test]
    fn hangul_comes_apart_and_together_by_arithmetic() {
        assert_eq!(normalize("\u{D7A3}", Form::Nfd), "\u{1112}\u{1175}\u{11C2}");
        assert_eq!(normalize("\u{1112}\u{1175}\u{11C2}", Form::Nfc), "\u{D7A3}");
        assert_eq!(normalize("\u{AC00}\u{11A8}", Form::Nfc), "\u{AC01}");
    }

    #[test]
    fn what_has_nothing_to_do_is_left_alone() {
        for form in Form::ALL {
            assert_eq!(normalize("", form), "");
            assert_eq!(normalize("Hello, world", form), "Hello, world");
            assert_eq!(
                normalize("\u{301}x", form),
                "\u{301}x",
                "a mark with no base"
            );
        }
    }
}
