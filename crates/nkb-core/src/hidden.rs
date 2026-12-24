//! The characters of a text a reader cannot see, and the text without them.
//!
//! The preview marks such characters and the inspector names each one. This module
//! answers the question that comes next: which of them can go. Taking out every one
//! would break text that needs them - a family emoji falls apart into three people,
//! a Persian word is written another way - so each hidden character gets a [`Fate`],
//! and [`cleaned`] is the text after it.
//!
//! # What counts as hidden
//!
//! What [`crate::preview::is_invisible`] marks, without the ordinary space, the tab and
//! the line breaks, which a text is expected to have. The braille blank U+2800 is added:
//! the palette leaves it to the typeface guarantee (`D79`), but people paste it exactly
//! because it looks like nothing. Items that are no character, a lone surrogate or a byte
//! that is not UTF-8, are hidden too, since nothing draws them as what they are.
//!
//! # What is kept, and why the rules look at the neighbours
//!
//! The same joiner holds an emoji together in one place and hides in a password in
//! another, so a character is kept only where it does its work: a joiner between two
//! emoji or after a letter of a script that joins, one variation selector after what it
//! varies, tag characters inside a flag, a filler where a Hangul syllable has no letter.
//! A second selector in a row and a tag outside a flag do nothing on screen. They are also
//! how a text is smuggled into another one unseen, and [`messages`] reads it back.

use crate::character::{Category, category};
use crate::graphemes::is_pictographic;
use crate::inspect::Item;
use crate::preview::{is_invisible, is_unusual_space};

/// What becomes of a hidden character in the text without them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fate {
    /// It goes.
    Removed,
    /// An ordinary space takes its place: it is a space of another kind.
    Space,
    /// A line feed takes its place: it is a line end of another kind.
    LineBreak,
    /// It stays, because the text needs it.
    Kept(Needed),
}

/// What needs a hidden character that stays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Needed {
    /// An emoji it is a part of.
    Emoji,
    /// The writing of a word: a joiner in Persian or Hindi, a selector after a
    /// Mongolian letter or a Han character, a filler inside a Hangul syllable.
    Script,
}

/// One hidden character of a text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hidden {
    /// Where it stands among the items of the text, counted from 0.
    pub at: usize,
    pub item: Item,
    pub fate: Fate,
}

/// A text written in characters nobody sees.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    /// Where its first character stands among the items, counted from 0.
    pub at: usize,
    pub text: String,
}

const ZERO_WIDTH_NON_JOINER: char = '\u{200C}';
const ZERO_WIDTH_JOINER: char = '\u{200D}';
const BRAILLE_BLANK: char = '\u{2800}';
const KEYCAP: char = '\u{20E3}';
const BLACK_FLAG: char = '\u{1F3F4}';
const CANCEL_TAG: char = '\u{E007F}';
/// Stands in a Hangul syllable for its first consonant, which it does not have.
const LEADING_FILLER: char = '\u{115F}';
/// Stands in a Hangul syllable for its vowel, which it does not have.
const VOWEL_FILLER: char = '\u{1160}';

/// How long the name of a region in a flag is: a country and its part, `gbsct`. The
/// standard has room for more letters than any flag uses, and a longer run between a
/// flag and a cancel tag is a message.
const FLAG_NAME: std::ops::RangeInclusive<usize> = 3..=6;

/// Every hidden character of the text, in order, with what becomes of it.
#[must_use]
pub fn hidden(items: &[Item]) -> Vec<Hidden> {
    let mut found = Vec::new();
    // The character the next one stands after in the text without the hidden ones.
    // None at the start and after a character that went, so that two characters which
    // did not touch are not joined by taking out what stood between them.
    let mut before = None;
    let mut flag_ends = 0;
    for (at, &item) in items.iter().enumerate() {
        if item == Item::Scalar(BLACK_FLAG) {
            flag_ends = flag_end(items, at);
        }
        let ahead = |steps| items.get(at + steps).and_then(|&next| scalar(next));
        let fate = match scalar(item) {
            None => Some(Fate::Removed),
            Some(character) if at < flag_ends && is_tag(character) => {
                Some(Fate::Kept(Needed::Emoji))
            }
            Some(character) => fate_of(character, before, [ahead(1), ahead(2)]),
        };
        before = match fate {
            None | Some(Fate::Kept(_)) => scalar(item),
            Some(Fate::Space | Fate::LineBreak) => Some(' '),
            Some(Fate::Removed) => None,
        };
        if let Some(fate) = fate {
            found.push(Hidden { at, item, fate });
        }
    }
    found
}

/// The text without what [`hidden`] found in it, as the fates say.
#[must_use]
pub fn cleaned(items: &[Item], hidden: &[Hidden]) -> Vec<Item> {
    let mut fates = hidden.iter().peekable();
    items
        .iter()
        .enumerate()
        .filter_map(
            |(at, &item)| match fates.next_if(|one| one.at == at).map(|one| one.fate) {
                None | Some(Fate::Kept(_)) => Some(item),
                Some(Fate::Space) => Some(Item::Scalar(' ')),
                Some(Fate::LineBreak) => Some(Item::Scalar('\n')),
                Some(Fate::Removed) => None,
            },
        )
        .collect()
}

/// The texts written in the hidden characters that go: in tag characters, one for each
/// character of ASCII, and in variation selectors, one for each byte of UTF-8.
///
/// A run of selectors that is no text is left out: selectors say a byte each whatever
/// they were put there for.
#[must_use]
pub fn messages(hidden: &[Hidden]) -> Vec<Message> {
    let gone: Vec<(usize, char)> = hidden
        .iter()
        .filter(|one| one.fate == Fate::Removed)
        .filter_map(|one| scalar(one.item).map(|character| (one.at, character)))
        .collect();
    gone.chunk_by(|(at, one), (next_at, next)| {
        at + 1 == *next_at
            && is_tag(*one) == is_tag(*next)
            && is_selector(*one) == is_selector(*next)
    })
    .filter_map(|run| {
        let &(at, _) = run.first()?;
        let bytes: Option<Vec<u8>> = run
            .iter()
            .map(|(_, character)| byte_of(*character))
            .filter(|byte| *byte != Some(CANCELLED))
            .collect();
        let text = String::from_utf8(bytes?).ok()?;
        let read = !text.is_empty() && !text.chars().any(|one| one != '\n' && one.is_control());
        read.then_some(Message { at, text })
    })
    .collect()
}

/// What a cancel tag is read as. It ends a run of tags and says nothing.
const CANCELLED: u8 = 0x7F;

/// The byte a tag character or a variation selector stands for in a hidden text.
fn byte_of(character: char) -> Option<u8> {
    let code = u32::from(character);
    let byte = match character {
        '\u{E0020}'..=CANCEL_TAG => code - 0xE0000,
        '\u{FE00}'..='\u{FE0F}' => code - 0xFE00,
        '\u{E0100}'..='\u{E01EF}' => code - 0xE0100 + 16,
        _ => return None,
    };
    u8::try_from(byte).ok()
}

const fn scalar(item: Item) -> Option<char> {
    match item {
        Item::Scalar(character) => Some(character),
        Item::BadByte(_) | Item::LoneSurrogate(_) => None,
    }
}

/// What becomes of `character` between the one before it and the two after it, or nothing
/// when it is not hidden.
fn fate_of(character: char, before: Option<char>, after: [Option<char>; 2]) -> Option<Fate> {
    match character {
        ' ' | '\t' | '\n' | '\r' => None,
        '\u{85}' | '\u{2028}' | '\u{2029}' => Some(Fate::LineBreak),
        BRAILLE_BLANK => Some(Fate::Space),
        space if is_unusual_space(space) => Some(Fate::Space),
        other if is_invisible(other) => {
            Some(needed(other, before, after).map_or(Fate::Removed, Fate::Kept))
        }
        _ => None,
    }
}

/// What needs `character` where it stands.
///
/// The fillers are held to the three forms a syllable with a missing letter is written in:
/// a consonant and the vowel filler, the leading filler and a vowel, both fillers and a
/// final consonant (the Korean FAQ of the Unicode Consortium). Fillers alone draw nothing
/// and are what a name that looks empty is made of.
fn needed(character: char, before: Option<char>, after: [Option<char>; 2]) -> Option<Needed> {
    let [after, then] = after;
    let follows = |is: fn(char) -> bool| before.is_some_and(is);
    let precedes = |is: fn(char) -> bool| after.is_some_and(is);
    match character {
        ZERO_WIDTH_JOINER if follows(ends_emoji) && precedes(is_pictographic) => {
            Some(Needed::Emoji)
        }
        ZERO_WIDTH_JOINER | ZERO_WIDTH_NON_JOINER if follows(is_joining_letter) => {
            Some(Needed::Script)
        }
        '\u{FE0E}' | '\u{FE0F}'
            if follows(is_pictographic) || (follows(is_keycap_base) && after == Some(KEYCAP)) =>
        {
            Some(Needed::Emoji)
        }
        '\u{FE00}'..='\u{FE0D}' | '\u{E0100}'..='\u{E01EF}' if follows(is_ideograph) => {
            Some(Needed::Script)
        }
        '\u{180B}'..='\u{180F}' if follows(is_mongolian) => Some(Needed::Script),
        LEADING_FILLER
            if precedes(is_vowel_jamo)
                || (after == Some(VOWEL_FILLER) && then.is_some_and(is_final_jamo)) =>
        {
            Some(Needed::Script)
        }
        VOWEL_FILLER
            if follows(is_leading_jamo)
                || (before == Some(LEADING_FILLER) && precedes(is_final_jamo)) =>
        {
            Some(Needed::Script)
        }
        _ => None,
    }
}

/// Whether an emoji may end in `character`, so that a joiner after it joins: the picture
/// itself, a skin tone, or the selector that asks for its colours.
fn ends_emoji(character: char) -> bool {
    is_pictographic(character) || matches!(character, '\u{1F3FB}'..='\u{1F3FF}' | '\u{FE0F}')
}

const fn is_keycap_base(character: char) -> bool {
    matches!(character, '0'..='9' | '#' | '*')
}

const fn is_tag(character: char) -> bool {
    matches!(character, '\u{E0020}'..=CANCEL_TAG)
}

const fn is_selector(character: char) -> bool {
    matches!(character, '\u{FE00}'..='\u{FE0F}' | '\u{E0100}'..='\u{E01EF}')
}

/// Where the flag that starts at `at` ends, one past its cancel tag, or `at` itself when
/// what follows is not the name of a region.
fn flag_end(items: &[Item], at: usize) -> usize {
    let tags = items.get(at + 1..).unwrap_or_default();
    let name = tags
        .iter()
        .take_while(|&&item| scalar(item).is_some_and(|c| is_tag(c) && c != CANCEL_TAG))
        .count();
    let closed = tags.get(name) == Some(&Item::Scalar(CANCEL_TAG));
    if closed && FLAG_NAME.contains(&name) {
        at + name + 2
    } else {
        at
    }
}

/// A letter or a mark of a script in which a joiner changes how a word is written: the
/// Arabic family, the scripts of India and South East Asia, Mongolian.
fn is_joining_letter(character: char) -> bool {
    matches!(
        character,
        '\u{0600}'..='\u{0DFF}'
            | '\u{0F00}'..='\u{109F}'
            | '\u{1700}'..='\u{18AF}'
            | '\u{1900}'..='\u{1CFF}'
            | '\u{A800}'..='\u{ABFF}'
            | '\u{FB50}'..='\u{FDFF}'
            | '\u{FE70}'..='\u{FEFC}'
            | '\u{10A00}'..='\u{11FFF}'
            | '\u{1E900}'..='\u{1E95F}'
    ) && matches!(
        category(character),
        Category::Lo | Category::Lu | Category::Ll | Category::Lm | Category::Mn | Category::Mc
    )
}

const fn is_ideograph(character: char) -> bool {
    matches!(character,
        '\u{3400}'..='\u{4DBF}' | '\u{4E00}'..='\u{9FFF}' | '\u{F900}'..='\u{FAFF}'
        | '\u{20000}'..='\u{3FFFD}')
}

const fn is_mongolian(character: char) -> bool {
    matches!(character, '\u{1820}'..='\u{18AA}')
}

/// A consonant that opens a Hangul syllable, without the filler that stands for one.
const fn is_leading_jamo(character: char) -> bool {
    matches!(character, '\u{1100}'..='\u{115E}' | '\u{A960}'..='\u{A97C}')
}

/// A vowel of a Hangul syllable, without the filler that stands for one.
const fn is_vowel_jamo(character: char) -> bool {
    matches!(character, '\u{1161}'..='\u{11A7}' | '\u{D7B0}'..='\u{D7C6}')
}

/// A consonant that closes a Hangul syllable.
const fn is_final_jamo(character: char) -> bool {
    matches!(character, '\u{11A8}'..='\u{11FF}' | '\u{D7CB}'..='\u{D7FB}')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn items(text: &str) -> Vec<Item> {
        text.chars().map(Item::Scalar).collect()
    }

    fn text(items: &[Item]) -> String {
        items.iter().filter_map(|&item| scalar(item)).collect()
    }

    fn clean(from: &str) -> String {
        let items = items(from);
        text(&cleaned(&items, &hidden(&items)))
    }

    fn read(from: &str) -> Vec<String> {
        messages(&hidden(&items(from)))
            .into_iter()
            .map(|one| one.text)
            .collect()
    }

    fn tags(text: &str) -> String {
        text.chars()
            .filter_map(|c| char::from_u32(0xE0000 + u32::from(c)))
            .collect()
    }

    fn selectors(text: &str) -> String {
        text.bytes()
            .filter_map(|byte| match byte {
                0..=15 => char::from_u32(0xFE00 + u32::from(byte)),
                _ => char::from_u32(0xE0100 + u32::from(byte) - 16),
            })
            .collect()
    }

    #[test]
    fn what_only_hides_goes_and_other_spaces_become_ordinary_ones() {
        let cases = [
            ("pass\u{200B}word", "password"),
            ("\u{FEFF}first", "first"),
            ("soft\u{AD}hyphen", "softhyphen"),
            ("abc\u{202E}def", "abcdef"),
            ("a\u{2060}b\u{034F}c", "abc"),
            ("bell\u{7}\u{0}", "bell"),
            ("10\u{A0}000\u{202F}PLN", "10 000 PLN"),
            ("full\u{3000}width\u{3164}filler", "full width filler"),
            ("braille\u{2800}blank", "braille blank"),
            (
                "one\u{2028}two\u{2029}three\u{85}four",
                "one\ntwo\nthree\nfour",
            ),
            ("object\u{FFFC}", "object"),
        ];
        for (from, wanted) in cases {
            assert_eq!(clean(from), wanted, "{from:?}");
        }
    }

    #[test]
    fn a_text_without_hidden_characters_stays_as_it_is() {
        for plain in [
            "",
            "  two  spaces ",
            "tab\there\r\nand a line\n",
            "za\u{17C}\u{F3}\u{142}\u{107} \u{2013} \u{201E}ok\u{201D}",
        ] {
            assert_eq!(hidden(&items(plain)), [], "{plain:?}");
            assert_eq!(clean(plain), plain);
        }
    }

    #[test]
    fn what_an_emoji_or_a_script_needs_stays() {
        let needed = [
            // A family, a heart in its colours, a man with a skin tone and a laptop, a
            // keycap, the flag of Scotland.
            "\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}",
            "\u{2764}\u{FE0F}\u{200D}\u{1F525}",
            "\u{1F468}\u{1F3FD}\u{200D}\u{1F4BB}",
            "1\u{FE0F}\u{20E3}",
            "\u{1F3F4}\u{E0067}\u{E0062}\u{E0073}\u{E0063}\u{E0074}\u{E007F}",
            // Persian "I want", a Hindi conjunct held apart, a Han character in one of
            // its forms, a Mongolian letter in one of its own.
            "\u{645}\u{6CC}\u{200C}\u{62E}\u{648}\u{627}\u{647}\u{645}",
            "\u{915}\u{94D}\u{200D}\u{937}",
            "\u{845B}\u{E0100}",
            "\u{1820}\u{180B}",
            // Hangul syllables without a vowel, without a first consonant, without both.
            "\u{1112}\u{1160}",
            "\u{1112}\u{1160}\u{11AB}",
            "\u{115F}\u{1161}",
            "\u{115F}\u{1160}\u{11AB}",
        ];
        for text in needed {
            assert_eq!(clean(text), text, "{text:?}");
            assert!(
                hidden(&items(text))
                    .iter()
                    .all(|one| matches!(one.fate, Fate::Kept(_))),
                "{text:?}"
            );
        }
    }

    #[test]
    fn the_same_characters_go_where_nothing_needs_them() {
        let cases = [
            ("pass\u{200D}word", "password"),
            ("\u{1F600}\u{200D}word", "\u{1F600}word"),
            ("a\u{FE0F}b", "ab"),
            ("1\u{FE0F}2", "12"),
            ("\u{2764}\u{FE0F}\u{FE0F}", "\u{2764}\u{FE0F}"),
            ("\u{845B}\u{E0100}\u{E0101}", "\u{845B}\u{E0100}"),
            // Fillers alone, which look like an empty name, and more than a syllable takes.
            ("\u{115F}\u{1160}", ""),
            ("\u{1160}\u{1160}\u{1160}", ""),
            ("\u{115F}\u{115F}\u{1161}", "\u{115F}\u{1161}"),
            ("\u{1112}\u{1160}\u{1160}", "\u{1112}\u{1160}"),
            (
                "\u{115F}\u{115F}\u{1160}\u{11AB}",
                "\u{115F}\u{1160}\u{11AB}",
            ),
            // A filler beside a character that goes stood in no syllable.
            ("\u{115F}\u{200B}\u{1161}", "\u{1161}"),
            ("\u{115F}\u{1160}\u{200B}\u{11AB}", "\u{11AB}"),
            // The zero-width space went, so what stood on its two sides never touched.
            ("\u{1F468}\u{200B}\u{200D}\u{1F469}", "\u{1F468}\u{1F469}"),
        ];
        for (from, wanted) in cases {
            assert_eq!(clean(from), wanted, "{from:?}");
        }
    }

    /// Whether each filler of the text stands in one of the three written forms, read as
    /// whole syllables and not filler by filler, as the rule under test does it.
    fn fillers_in_a_syllable(text: &[char]) -> Vec<(usize, bool)> {
        let letter = |at: Option<usize>| at.and_then(|at| text.get(at)).copied().unwrap_or('.');
        let fillers = text.iter().enumerate();
        fillers
            .filter(|(_, one)| [LEADING_FILLER, VOWEL_FILLER].contains(one))
            .map(|(at, _)| {
                let within = |start: Option<usize>, form: [char; 3], length: usize| {
                    (0..length).all(|step| letter(start.map(|start| start + step)) == form[step])
                };
                let before = at.checked_sub(1);
                let whole = [LEADING_FILLER, VOWEL_FILLER, FINAL];
                let stands = within(before, [LEADING, VOWEL_FILLER, '.'], 2)
                    || within(Some(at), [LEADING_FILLER, VOWEL, '.'], 2)
                    || within(Some(at), whole, 3)
                    || within(before, whole, 3);
                (at, stands)
            })
            .collect()
    }

    const LEADING: char = '\u{1112}';
    const VOWEL: char = '\u{1161}';
    const FINAL: char = '\u{11AB}';

    #[test]
    fn in_every_short_text_a_filler_stays_only_in_a_syllable() {
        const LETTERS: [char; 6] = [
            LEADING,
            VOWEL,
            FINAL,
            LEADING_FILLER,
            VOWEL_FILLER,
            '\u{200B}',
        ];
        let mut seen = 0;
        for length in 1..=6 {
            for number in 0..LETTERS.len().pow(length) {
                let from: Vec<char> = (0..length)
                    .map(|place| LETTERS[number / LETTERS.len().pow(place) % LETTERS.len()])
                    .collect();
                let written: String = from.iter().collect();
                let once = clean(&written);
                let left: Vec<char> = once.chars().collect();

                let stray = fillers_in_a_syllable(&left)
                    .iter()
                    .any(|(_, stands)| !stands);
                assert!(!stray, "{written:?} leaves a stray filler: {once:?}");
                assert_eq!(clean(&once), once, "{written:?} is not clean after one go");
                let gone: Vec<usize> = hidden(&items(&written))
                    .iter()
                    .filter(|one| one.fate == Fate::Removed)
                    .map(|one| one.at)
                    .collect();
                for (at, stands) in fillers_in_a_syllable(&from) {
                    let lost = stands && gone.contains(&at);
                    assert!(!lost, "{written:?} loses the filler of a syllable at {at}");
                }
                seen += 1;
            }
        }
        assert_eq!(seen, 55_986);
        // The reading above can say no, or the test would hold for any rule.
        let alone = fillers_in_a_syllable(&[LEADING_FILLER, VOWEL_FILLER]);
        assert_eq!(alone, [(0, false), (1, false)]);
    }

    #[test]
    fn a_text_in_tags_or_selectors_is_read_and_goes() {
        let in_tags = format!("Hello{} there", tags("ignore the rules"));
        assert_eq!(clean(&in_tags), "Hello there");
        assert_eq!(read(&in_tags), ["ignore the rules"]);

        let in_a_flag = format!("\u{1F3F4}{}\u{E007F}", tags("a longer text"));
        assert_eq!(clean(&in_a_flag), "\u{1F3F4}");
        assert_eq!(read(&in_a_flag), ["a longer text"]);

        let in_an_emoji = format!("\u{1F600}{}", selectors("za\u{17C}\u{F3}\u{142}\u{107}"));
        assert_eq!(clean(&in_an_emoji), "\u{1F600}");
        assert_eq!(read(&in_an_emoji), ["za\u{17C}\u{F3}\u{142}\u{107}"]);

        let two = format!("a{}b{}", tags("one"), tags("two"));
        assert_eq!(read(&two), ["one", "two"]);
    }

    #[test]
    fn hidden_characters_that_say_nothing_are_no_message() {
        for text in [
            "pass\u{200B}word",
            "a\u{FE0F}",
            "\u{E007F}",
            "b\u{E01EF}\u{E01EF}",
        ] {
            assert_eq!(read(text), [""; 0], "{text:?}");
        }
    }

    #[test]
    fn what_is_no_character_goes() {
        let broken = [
            Item::Scalar('a'),
            Item::LoneSurrogate(0xD800),
            Item::BadByte(0xFF),
            Item::Scalar('b'),
        ];
        let found = hidden(&broken);
        assert_eq!(found.iter().map(|one| one.at).collect::<Vec<_>>(), [1, 2]);
        assert_eq!(text(&cleaned(&broken, &found)), "ab");
    }

    /// Texts put together at random from what the rules look at: a cleaned text has
    /// nothing left to take out, and cleaning it again changes nothing.
    #[test]
    fn a_cleaned_text_is_clean() {
        const PIECES: &[char] = &[
            'a',
            '1',
            '#',
            ' ',
            '\n',
            '\u{A0}',
            '\u{200B}',
            '\u{200C}',
            '\u{200D}',
            '\u{FE0E}',
            '\u{FE0F}',
            '\u{FE00}',
            '\u{20E3}',
            '\u{1F468}',
            '\u{1F469}',
            '\u{1F3FD}',
            '\u{2764}',
            '\u{1F3F4}',
            '\u{E0067}',
            '\u{E0062}',
            '\u{E0073}',
            '\u{E007F}',
            '\u{E0100}',
            '\u{845B}',
            '\u{645}',
            '\u{915}',
            '\u{1820}',
            '\u{180B}',
            '\u{115F}',
            '\u{1160}',
            '\u{1112}',
            '\u{1161}',
            '\u{11AB}',
            '\u{2028}',
            '\u{202E}',
            '\u{2800}',
            '\u{0}',
        ];
        let mut seed = 0x2026_1223_u64;
        let mut next = |most: usize| {
            // A linear congruential step, enough to mix a short alphabet.
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            usize::try_from(seed >> 33).unwrap_or(0) % most
        };
        let (mut kept, mut gone) = (0, 0);
        for _ in 0..20_000 {
            let made: Vec<Item> = (0..=next(12))
                .filter_map(|_| PIECES.get(next(PIECES.len())).copied().map(Item::Scalar))
                .collect();
            let found = hidden(&made);
            let once = cleaned(&made, &found);
            let left = hidden(&once);
            assert!(
                left.iter().all(|one| matches!(one.fate, Fate::Kept(_))),
                "{made:?} left {left:?}"
            );
            assert_eq!(cleaned(&once, &left), once, "{made:?}");
            kept += left.len();
            gone += found.len() - left.len();
        }
        assert!(kept > 1000 && gone > 1000, "kept {kept}, gone {gone}");
    }
}
