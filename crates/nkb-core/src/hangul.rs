//! The arithmetic of Hangul syllables, section 3.12 of the standard.
//!
//! The 11 172 precomposed syllables from `U+AC00` to `U+D7A3` are not listed
//! one by one in `UnicodeData.txt`. Each is a leading consonant, a vowel and
//! an optional trailing consonant, and both its name (rule NR1, in
//! `character`) and its decomposition (in `normalization`) are worked out from
//! those three parts. The numbers live here once, for both.

/// The first syllable, `SBase`.
pub(crate) const SYLLABLE_BASE: u32 = 0xAC00;
/// The first leading consonant, `LBase`.
pub(crate) const LEADING_BASE: u32 = 0x1100;
/// The first vowel, `VBase`.
pub(crate) const VOWEL_BASE: u32 = 0x1161;
/// One before the first trailing consonant, `TBase`: trailing index 0 is a
/// syllable without one.
pub(crate) const TRAILING_BASE: u32 = 0x11A7;
/// How many leading consonants there are, `LCount`.
pub(crate) const LEADING: u32 = 19;
/// How many vowels there are, `VCount`.
pub(crate) const VOWELS: u32 = 21;
/// How many trailing consonants there are, the missing one included, `TCount`.
pub(crate) const TRAILING: u32 = 28;
/// How many syllables there are, `SCount`.
pub(crate) const SYLLABLES: u32 = LEADING * VOWELS * TRAILING;

/// The three parts of a syllable as indexes into the three lists: leading
/// consonant, vowel, and trailing consonant with 0 for none. `None` for a code
/// point that is not a precomposed syllable.
pub(crate) const fn parts(code: u32) -> Option<(u32, u32, u32)> {
    let Some(index) = code.checked_sub(SYLLABLE_BASE) else {
        return None;
    };
    if index >= SYLLABLES {
        return None;
    }
    Some((
        index / (VOWELS * TRAILING),
        (index % (VOWELS * TRAILING)) / TRAILING,
        index % TRAILING,
    ))
}

/// The syllable a leading consonant and a vowel make, without a trailing one.
pub(crate) fn leading_and_vowel(leading: u32, vowel: u32) -> Option<u32> {
    let leading = leading.checked_sub(LEADING_BASE).filter(|&l| l < LEADING)?;
    let vowel = vowel.checked_sub(VOWEL_BASE).filter(|&v| v < VOWELS)?;
    Some(SYLLABLE_BASE + (leading * VOWELS + vowel) * TRAILING)
}

/// The syllable a syllable without a trailing consonant makes with one.
pub(crate) fn with_trailing(syllable: u32, trailing: u32) -> Option<u32> {
    let (_, _, none) = parts(syllable)?;
    let trailing = trailing
        .checked_sub(TRAILING_BASE)
        .filter(|&t| t > 0 && t < TRAILING)?;
    (none == 0).then_some(syllable + trailing)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_syllable_comes_apart_into_its_three_indexes() {
        assert_eq!(parts(0xAC00), Some((0, 0, 0)), "GA");
        assert_eq!(parts(0xAC01), Some((0, 0, 1)), "GAG");
        assert_eq!(parts(0xD7A3), Some((18, 20, 27)), "HIH, the last");
        assert_eq!(parts(0xABFF), None);
        assert_eq!(parts(0xD7A4), None);
    }

    #[test]
    fn the_parts_make_the_syllable_again() {
        assert_eq!(leading_and_vowel(0x1100, 0x1161), Some(0xAC00));
        assert_eq!(with_trailing(0xAC00, 0x11A8), Some(0xAC01));
        assert_eq!(leading_and_vowel(0x1112, 0x1175), Some(0xD788));
        assert_eq!(with_trailing(0xD788, 0x11C2), Some(0xD7A3));
    }

    #[test]
    fn what_is_not_a_part_makes_nothing() {
        assert_eq!(leading_and_vowel(0x1113, 0x1161), None, "past LCount");
        assert_eq!(leading_and_vowel(0x1100, 0x1176), None, "past VCount");
        assert_eq!(
            with_trailing(0xAC00, 0x11A7),
            None,
            "TBase is not a consonant"
        );
        assert_eq!(with_trailing(0xAC00, 0x11C3), None, "past TCount");
        assert_eq!(
            with_trailing(0xAC01, 0x11A8),
            None,
            "the syllable has one already"
        );
        assert_eq!(with_trailing(0x0041, 0x11A8), None);
    }
}
