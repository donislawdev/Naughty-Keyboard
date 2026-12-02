//! What the Unicode standard says about one character: its name and its
//! general category.
//!
//! # The question this closes
//!
//! A tester holding a string that compares wrong needs to know what is in it,
//! and `U+3000` answers that only for somebody who knows the code charts by
//! heart. `IDEOGRAPHIC SPACE` answers it for everybody. The text inspector of
//! `nkb tool inspect` (`D207`) shows every character by name and category, and
//! this module is where the names and categories come from.
//!
//! # Where the answers come from
//!
//! From the vendored Unicode Character Database, `crates/nkb-core/unicode/`,
//! the same standard the grapheme counter is pinned to ([`crate::UNICODE_VERSION`]).
//! `tests/unicode_names.rs` builds both generated files of this module from
//! `UnicodeData.txt`, `DerivedGeneralCategory.txt` and `Jamo.txt` on every run
//! and compares every one of the 1 114 112 code points through the functions
//! below, so the data and the code that reads it are checked together.
//!
//! - `character/table.rs` holds what is small enough to read: the general
//!   category ranges, the names made of a prefix and the code point, the
//!   syllable parts of Hangul names and the old names of the control characters.
//! - `character/names.bin` holds the other 34 594 names, each written as the
//!   numbers of its words in a dictionary of words. Read by the module `names`.
//!
//! # What has no name
//!
//! Controls, private use characters, surrogates, noncharacters and code points
//! the standard has not assigned. The standard gives them a code point label
//! instead (section 4.8), made of a word from [`Unnamed`] and the number, as in
//! `<control-000A>`. A control also carries the name it had in Unicode 1.0,
//! `LINE FEED (LF)`, which is what [`unicode_1_name`] answers.

mod names;
mod table;

/// The `General_Category` of a code point, as the standard abbreviates it.
///
/// The variant names ARE the standard's two-letter abbreviations, which is
/// why they break the usual naming: they are the identifiers a tester reads in
/// every Unicode reference, and translating them would make them unfindable.
#[allow(
    clippy::upper_case_acronyms,
    reason = "the standard's own abbreviations, read as they are written there"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Category {
    /// Uppercase letter.
    Lu,
    /// Lowercase letter.
    Ll,
    /// Titlecase letter.
    Lt,
    /// Modifier letter.
    Lm,
    /// Other letter.
    Lo,
    /// Nonspacing mark.
    Mn,
    /// Spacing mark.
    Mc,
    /// Enclosing mark.
    Me,
    /// Decimal number.
    Nd,
    /// Letter number.
    Nl,
    /// Other number.
    No,
    /// Connector punctuation.
    Pc,
    /// Dash punctuation.
    Pd,
    /// Open punctuation.
    Ps,
    /// Close punctuation.
    Pe,
    /// Initial quote punctuation.
    Pi,
    /// Final quote punctuation.
    Pf,
    /// Other punctuation.
    Po,
    /// Math symbol.
    Sm,
    /// Currency symbol.
    Sc,
    /// Modifier symbol.
    Sk,
    /// Other symbol.
    So,
    /// Space separator.
    Zs,
    /// Line separator.
    Zl,
    /// Paragraph separator.
    Zp,
    /// Control.
    Cc,
    /// Format.
    Cf,
    /// Surrogate.
    Cs,
    /// Private use.
    Co,
    /// Unassigned, noncharacters included.
    Cn,
}

impl Category {
    /// Every category, in the order the standard lists them.
    pub const ALL: [Self; 30] = [
        Self::Lu,
        Self::Ll,
        Self::Lt,
        Self::Lm,
        Self::Lo,
        Self::Mn,
        Self::Mc,
        Self::Me,
        Self::Nd,
        Self::Nl,
        Self::No,
        Self::Pc,
        Self::Pd,
        Self::Ps,
        Self::Pe,
        Self::Pi,
        Self::Pf,
        Self::Po,
        Self::Sm,
        Self::Sc,
        Self::Sk,
        Self::So,
        Self::Zs,
        Self::Zl,
        Self::Zp,
        Self::Cc,
        Self::Cf,
        Self::Cs,
        Self::Co,
        Self::Cn,
    ];

    /// The abbreviation the standard writes, `Lu` for an uppercase letter.
    #[must_use]
    pub const fn abbreviation(self) -> &'static str {
        match self {
            Self::Lu => "Lu",
            Self::Ll => "Ll",
            Self::Lt => "Lt",
            Self::Lm => "Lm",
            Self::Lo => "Lo",
            Self::Mn => "Mn",
            Self::Mc => "Mc",
            Self::Me => "Me",
            Self::Nd => "Nd",
            Self::Nl => "Nl",
            Self::No => "No",
            Self::Pc => "Pc",
            Self::Pd => "Pd",
            Self::Ps => "Ps",
            Self::Pe => "Pe",
            Self::Pi => "Pi",
            Self::Pf => "Pf",
            Self::Po => "Po",
            Self::Sm => "Sm",
            Self::Sc => "Sc",
            Self::Sk => "Sk",
            Self::So => "So",
            Self::Zs => "Zs",
            Self::Zl => "Zl",
            Self::Zp => "Zp",
            Self::Cc => "Cc",
            Self::Cf => "Cf",
            Self::Cs => "Cs",
            Self::Co => "Co",
            Self::Cn => "Cn",
        }
    }

    /// Whether characters of this category are marks, which a reader sees on
    /// the character before them rather than on their own.
    #[must_use]
    pub const fn is_mark(self) -> bool {
        matches!(self, Self::Mn | Self::Mc | Self::Me)
    }
}

/// The general category of `character`.
#[must_use]
pub fn category(character: char) -> Category {
    category_of(u32::from(character))
}

/// The general category of any code point, a surrogate included: what a lone
/// surrogate in UTF-16 text is, is a question this module has to answer too.
#[must_use]
pub fn category_of(code: u32) -> Category {
    let found = table::CATEGORY.binary_search_by(|&(start, end, _)| {
        if end < code {
            std::cmp::Ordering::Less
        } else if start > code {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Equal
        }
    });
    found
        .ok()
        .and_then(|at| table::CATEGORY.get(at))
        .map_or(Category::Cn, |&(_, _, category)| category)
}

/// Whether the standard counts `character` as white space: the property
/// `White_Space` of `PropList.txt`.
///
/// That is every space separator, the line and paragraph separators, and six
/// controls - tab, line feed, line tabulation, form feed, carriage return and
/// next line. Worked out from the category this module already holds rather
/// than from a table of its own, and `tests/unicode_names.rs` compares the
/// answer with the file for every code point, so a version of the standard
/// that adds white space outside those categories fails there by name.
#[must_use]
pub fn is_white_space(character: char) -> bool {
    matches!(character, '\u{9}'..='\u{D}' | '\u{85}')
        || matches!(
            category(character),
            Category::Zs | Category::Zl | Category::Zp
        )
}

/// The name the standard gives `character`, as `UnicodeData.txt` and the two
/// name derivation rules of section 4.8 make it.
///
/// `None` for the characters the standard leaves unnamed: [`Unnamed`] says
/// which kind each one is.
#[must_use]
pub fn name(character: char) -> Option<String> {
    let code = u32::from(character);
    if let Some(name) = hangul_syllable(code) {
        return Some(name);
    }
    if let Some(prefix) = derived_prefix(code) {
        return Some(format!("{prefix}{code:04X}"));
    }
    names::explicit(code)
}

/// The name a control character had in Unicode 1.0, `LINE FEED (LF)` for
/// `U+000A`. The standard keeps it in `UnicodeData.txt` because the control
/// itself has no name. `None` for anything else, and for the four controls
/// that never had one.
#[must_use]
pub fn unicode_1_name(character: char) -> Option<&'static str> {
    let code = u32::from(character);
    table::CONTROL_NAMES
        .binary_search_by_key(&code, |&(at, _)| at)
        .ok()
        .and_then(|at| table::CONTROL_NAMES.get(at))
        .map(|&(_, name)| name)
}

/// Why the standard gives a code point no name: the word of its code point
/// label, section 4.8, table 4-11.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unnamed {
    /// A control character, `Cc`.
    Control,
    /// A private use character, `Co`.
    PrivateUse,
    /// A surrogate, `Cs`. Never a `char`, but a lone one in UTF-16 text is.
    Surrogate,
    /// One of the 66 code points the standard promises never to assign.
    Noncharacter,
    /// A code point the standard has not assigned yet.
    Reserved,
}

impl Unnamed {
    /// What kind of unnamed code point `code` is, or `None` when it is named.
    #[must_use]
    pub fn of(code: u32) -> Option<Self> {
        match category_of(code) {
            Category::Cc => Some(Self::Control),
            Category::Co => Some(Self::PrivateUse),
            Category::Cs => Some(Self::Surrogate),
            Category::Cn if is_noncharacter(code) => Some(Self::Noncharacter),
            Category::Cn => Some(Self::Reserved),
            _ => None,
        }
    }

    /// The word of the label, as the standard writes it: `control`,
    /// `private-use`, `surrogate`, `noncharacter`, `reserved`.
    #[must_use]
    pub const fn label_word(self) -> &'static str {
        match self {
            Self::Control => "control",
            Self::PrivateUse => "private-use",
            Self::Surrogate => "surrogate",
            Self::Noncharacter => "noncharacter",
            Self::Reserved => "reserved",
        }
    }
}

/// Whether `code` is a noncharacter.
///
/// The set is closed by the standard's stability policy, which is why it is
/// written here rather than read from a file: `U+FDD0` to `U+FDEF`, and the
/// last two code points of every plane.
#[must_use]
pub const fn is_noncharacter(code: u32) -> bool {
    (code >= 0xFDD0 && code <= 0xFDEF) || ((code & 0xFFFE) == 0xFFFE && code <= 0x10_FFFF)
}

/// The prefix of a name made of a prefix and the code point in hexadecimal,
/// `CJK UNIFIED IDEOGRAPH-4E00` - rule NR2 of section 4.8.
fn derived_prefix(code: u32) -> Option<&'static str> {
    table::DERIVED
        .binary_search_by(|&(start, end, _)| {
            if end < code {
                std::cmp::Ordering::Less
            } else if start > code {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        })
        .ok()
        .and_then(|at| table::DERIVED.get(at))
        .map(|&(_, _, prefix)| prefix)
}

/// The name of a Hangul syllable - rule NR1 of section 4.8, which spells it
/// from the short names of its three parts in `Jamo.txt`.
fn hangul_syllable(code: u32) -> Option<String> {
    let (leading, vowel, trailing) = crate::hangul::parts(code)?;
    let part = |names: &'static str, at: u32| {
        let at = usize::try_from(at).ok()?;
        names.split(',').nth(at)
    };
    let leading = part(table::JAMO_LEADING, leading)?;
    let vowel = part(table::JAMO_VOWEL, vowel)?;
    let trailing = part(table::JAMO_TRAILING, trailing)?;
    Some(format!("HANGUL SYLLABLE {leading}{vowel}{trailing}"))
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;

    fn named(code: u32) -> Option<String> {
        name(char::from_u32(code).expect("a scalar value"))
    }

    #[test]
    fn a_letter_a_space_and_an_emoji_are_named_as_the_standard_names_them() {
        assert_eq!(named(0x41).as_deref(), Some("LATIN CAPITAL LETTER A"));
        assert_eq!(named(0x3000).as_deref(), Some("IDEOGRAPHIC SPACE"));
        assert_eq!(named(0x1F468).as_deref(), Some("MAN"));
        assert_eq!(named(0x2D).as_deref(), Some("HYPHEN-MINUS"));
        assert_eq!(named(0x0F60).as_deref(), Some("TIBETAN LETTER -A"));
    }

    #[test]
    fn names_made_by_rule_are_spelled_from_the_code_point() {
        assert_eq!(named(0x4E00).as_deref(), Some("CJK UNIFIED IDEOGRAPH-4E00"));
        assert_eq!(
            named(0xF900).as_deref(),
            Some("CJK COMPATIBILITY IDEOGRAPH-F900")
        );
        // The three examples of section 3.12 and the two ends of the block.
        assert_eq!(named(0xAC00).as_deref(), Some("HANGUL SYLLABLE GA"));
        assert_eq!(named(0xD4DB).as_deref(), Some("HANGUL SYLLABLE PWILH"));
        assert_eq!(named(0xD7A3).as_deref(), Some("HANGUL SYLLABLE HIH"));
        assert_eq!(named(0xAC01).as_deref(), Some("HANGUL SYLLABLE GAG"));
        assert_eq!(named(0xC544).as_deref(), Some("HANGUL SYLLABLE A"));
    }

    #[test]
    fn controls_private_use_noncharacters_and_gaps_have_no_name() {
        for code in [0x0A, 0xE000, 0xFFFF, 0x0378] {
            assert_eq!(named(code), None, "U+{code:04X}");
        }
        assert_eq!(Unnamed::of(0x0A), Some(Unnamed::Control));
        assert_eq!(Unnamed::of(0xE000), Some(Unnamed::PrivateUse));
        assert_eq!(Unnamed::of(0xD800), Some(Unnamed::Surrogate));
        assert_eq!(Unnamed::of(0xFDD0), Some(Unnamed::Noncharacter));
        assert_eq!(Unnamed::of(0x10_FFFF), Some(Unnamed::Noncharacter));
        assert_eq!(Unnamed::of(0x0378), Some(Unnamed::Reserved));
        assert_eq!(Unnamed::of(0x41), None);
    }

    #[test]
    fn a_control_answers_with_its_old_name() {
        assert_eq!(unicode_1_name('\n'), Some("LINE FEED (LF)"));
        assert_eq!(unicode_1_name('\u{85}'), Some("NEXT LINE (NEL)"));
        assert_eq!(unicode_1_name('\u{80}'), None);
        assert_eq!(unicode_1_name('A'), None);
    }

    #[test]
    fn categories_come_from_the_table_and_a_gap_is_unassigned() {
        assert_eq!(category('A'), Category::Lu);
        assert_eq!(category('\u{0301}'), Category::Mn);
        assert_eq!(category('\u{3000}'), Category::Zs);
        assert_eq!(category('\u{200B}'), Category::Cf);
        assert_eq!(category_of(0xD800), Category::Cs);
        assert_eq!(category_of(0x0378), Category::Cn);
        assert!(Category::Mn.is_mark() && !Category::Lu.is_mark());
    }

    #[test]
    fn every_abbreviation_is_the_variant_it_names() {
        for category in Category::ALL {
            assert_eq!(category.abbreviation(), format!("{category:?}"));
        }
    }
}
