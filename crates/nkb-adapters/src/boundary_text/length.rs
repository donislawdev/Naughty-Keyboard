//! The words of the values made for a limit on length.

use nkb_core::boundary::{Content, Fill, LengthValue, Limit, Recipe, Side, Unit};

use crate::i18n::fill;

/// The command that makes the values of any rule, before its options.
pub(super) const COMMAND: &str = "nkb boundary";

/// What mishandling `value` shows.
pub(super) fn breaks(value: &LengthValue) -> &'static str {
    pattern_length_phrase(match value.fill() {
        None => LengthPhrase::BreaksEmpty,
        Some(Fill::Letters) => LengthPhrase::BreaksLetters,
        Some(Fill::Counterstring) => LengthPhrase::BreaksCounterstring,
        Some(Fill::TwoByte | Fill::ThreeByte) => LengthPhrase::BreaksBytes,
        Some(Fill::FourByte) => LengthPhrase::BreaksFourByte,
        Some(Fill::Cluster) => LengthPhrase::BreaksCluster,
        Some(Fill::Email | Fill::Url) => LengthPhrase::BreaksAddress,
        Some(Fill::LocalPart) => LengthPhrase::BreaksLocalPart,
        Some(Fill::UrlTwoByte) => LengthPhrase::BreaksUrlTwoByte,
    })
}

/// What a field that keeps to `limit` does with `value`.
pub(super) fn expected(limit: Limit, value: &LengthValue) -> String {
    let phrase = match (value.side(), value.length()) {
        (Side::Accepted, 0) => LengthPhrase::ExpectEmptyAccepted,
        (Side::Accepted, _) => LengthPhrase::ExpectAccepted,
        (Side::Refused, 0) => LengthPhrase::ExpectEmptyUnder,
        (Side::Refused, length) if limit.max().is_some_and(|most| length > most) => {
            LengthPhrase::ExpectOver
        }
        (Side::Refused, _) => LengthPhrase::ExpectUnder,
        (Side::Depends, _) => match value.fill() {
            Some(Fill::LocalPart) => LengthPhrase::ExpectLocalPart,
            Some(Fill::UrlTwoByte) => LengthPhrase::ExpectUrlTwoByte,
            _ => LengthPhrase::ExpectLongEmail,
        },
    };
    fill(
        pattern_length_phrase(phrase),
        &[
            ("length", &value.length().to_string()),
            ("bounds", &bounds(limit)),
        ],
    )
}

/// One sentence or name this module writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LengthPhrase {
    /// The name of the value with no characters.
    NameEmpty,
    NameCounterstring,
    /// A character repeated: how many, and which.
    NameRepeated,
    /// The same with letters `a` in front.
    NamePadded,
    /// An e-mail address, by its length.
    NameEmail,
    /// An e-mail address by the length of the part before the at sign.
    NameLocalPart,
    NameUrl,
    /// A web address with a letter outside ASCII, named by its code point.
    NameUrlTwoByte,
    SetName,
    SetNameEmail,
    SetNameUrl,
    BoundsAtMost,
    BoundsAtLeast,
    BoundsBetween,
    /// The command that makes the same values, for a report block.
    Command,
    CommandMin,
    CommandMax,
    CommandContent,
    ExpectAccepted,
    /// Nothing typed, and no least to be under.
    ExpectEmptyAccepted,
    ExpectOver,
    ExpectUnder,
    /// Nothing typed, under a least.
    ExpectEmptyUnder,
    /// An address the limit takes and mail does not.
    ExpectLongEmail,
    ExpectLocalPart,
    ExpectUrlTwoByte,
    BreaksEmpty,
    BreaksLetters,
    BreaksCounterstring,
    /// The fills of two and of three bytes: one code point, more bytes.
    BreaksBytes,
    BreaksFourByte,
    BreaksCluster,
    BreaksAddress,
    BreaksLocalPart,
    BreaksUrlTwoByte,
}

fn pattern_length_phrase(phrase: LengthPhrase) -> &'static str {
    match phrase {
        LengthPhrase::NameEmpty => "Empty value",
        LengthPhrase::NameCounterstring => "Counterstring of {length}",
        LengthPhrase::NameRepeated => "{count} x {character}",
        LengthPhrase::NamePadded => "{padding} x a + {repeated}",
        LengthPhrase::NameEmail => "E-mail address of {length}",
        LengthPhrase::NameLocalPart => "E-mail address with {local} before the at sign",
        LengthPhrase::NameUrl => "Web address of {length}",
        LengthPhrase::NameUrlTwoByte => "Web address of {length} with {character}",
        LengthPhrase::SetName => "Length limit: {bounds}",
        LengthPhrase::SetNameEmail => "Length limit of an e-mail address: {bounds}",
        LengthPhrase::SetNameUrl => "Length limit of a web address: {bounds}",
        LengthPhrase::BoundsAtMost => "at most {max} {unit}",
        LengthPhrase::BoundsAtLeast => "at least {min} {unit}",
        LengthPhrase::BoundsBetween => "{min} to {max} {unit}",
        LengthPhrase::Command => "{command}{bounds} --unit {unit}{content}",
        LengthPhrase::CommandMin => " --min-length {min}",
        LengthPhrase::CommandMax => " --max-length {max}",
        LengthPhrase::CommandContent => " --content {content}",
        LengthPhrase::ExpectAccepted => {
            "Accepted: a length of {length} is inside the limit of {bounds}."
        }
        LengthPhrase::ExpectEmptyAccepted => {
            "Accepted, unless the field must be filled in: the limit of {bounds} sets no least."
        }
        LengthPhrase::ExpectOver => {
            "Refused, or cut to the limit: a length of {length} is over the limit of {bounds}."
        }
        LengthPhrase::ExpectUnder => {
            "Refused: a length of {length} is under the limit of {bounds}."
        }
        LengthPhrase::ExpectEmptyUnder => "Refused: nothing is under the limit of {bounds}.",
        LengthPhrase::ExpectLongEmail => {
            "Accepted by the limit of {bounds}, or refused as an address: mail cannot be sent to one of more than 254 characters."
        }
        LengthPhrase::ExpectLocalPart => {
            "Accepted by the limit of {bounds}, or refused as an address: mail allows 64 characters before the at sign."
        }
        LengthPhrase::ExpectUrlTwoByte => {
            "Accepted and kept whole, or refused for a letter outside ASCII: a length of {length} is inside the limit of {bounds}."
        }
        LengthPhrase::BreaksEmpty => {
            "A field that must be filled in, and code that reads the first character of what it was given."
        }
        LengthPhrase::BreaksLetters => {
            "A limit that is one off: the check lets one character too many through, or stops one short."
        }
        LengthPhrase::BreaksCounterstring => {
            "A field that cuts what it is given instead of refusing it: the last number left says where it cut."
        }
        LengthPhrase::BreaksBytes => {
            "A limit counted in bytes where the specification counts characters: the field takes fewer of these than it says."
        }
        LengthPhrase::BreaksFourByte => {
            "A limit counted in UTF-16 units or in bytes: this character is two units and four bytes, and a cut can go through the middle of it."
        }
        LengthPhrase::BreaksCluster => {
            "A limit counted in code points, UTF-16 units or bytes: one character to the eye is five code points, eight units and eighteen bytes."
        }
        LengthPhrase::BreaksAddress => {
            "A limit that is one off, tried with an address: a plain run of letters would be refused for its shape and say nothing about the limit."
        }
        LengthPhrase::BreaksLocalPart => {
            "A check or a column with less room before the at sign than mail allows, in a field whose own limit leaves room for more."
        }
        LengthPhrase::BreaksUrlTwoByte => {
            "A limit counted after the address is encoded for sending: each of these letters becomes six characters."
        }
    }
}

/// The unit of a limit as a noun after a number. English inflects it, and a
/// text that is English by decision may (`report_text.rs`).
fn pattern_unit_noun(unit: Unit, one: bool) -> &'static str {
    match unit {
        Unit::Graphemes if one => "grapheme",
        Unit::Graphemes => "graphemes",
        Unit::CodePoints if one => "code point",
        Unit::CodePoints => "code points",
        Unit::Utf16 if one => "UTF-16 unit",
        Unit::Utf16 => "UTF-16 units",
        Unit::Bytes if one => "byte",
        Unit::Bytes => "bytes",
    }
}

/// What a person calls the value: how it is made, in plain ASCII. A character
/// outside ASCII is named by its code points, because a name is read in a
/// terminal and in a bug report, and one of these characters is joined by
/// characters nobody can see.
pub(super) fn value_name(value: &LengthValue) -> String {
    match value.recipe() {
        Recipe::Empty => pattern_length_phrase(LengthPhrase::NameEmpty).to_owned(),
        Recipe::Counterstring { length } => fill(
            pattern_length_phrase(LengthPhrase::NameCounterstring),
            &[("length", &length.to_string())],
        ),
        Recipe::Repeated {
            padding,
            character,
            count,
        } => {
            let repeated = fill(
                pattern_length_phrase(LengthPhrase::NameRepeated),
                &[
                    ("count", &count.to_string()),
                    ("character", &spelled(character)),
                ],
            );
            if padding == 0 {
                return repeated;
            }
            // The padding is always the letter a (`nkb_core::boundary`).
            fill(
                pattern_length_phrase(LengthPhrase::NamePadded),
                &[("padding", &padding.to_string()), ("repeated", &repeated)],
            )
        }
        Recipe::Email { local, .. } if value.fill() == Some(Fill::LocalPart) => fill(
            pattern_length_phrase(LengthPhrase::NameLocalPart),
            &[("local", &local.to_string())],
        ),
        Recipe::Email { .. } => fill(
            pattern_length_phrase(LengthPhrase::NameEmail),
            &[("length", &value.length().to_string())],
        ),
        Recipe::Url { character, .. } => {
            let phrase = if character.is_ascii() {
                LengthPhrase::NameUrl
            } else {
                LengthPhrase::NameUrlTwoByte
            };
            fill(
                pattern_length_phrase(phrase),
                &[
                    ("length", &value.length().to_string()),
                    ("character", &spelled(character)),
                ],
            )
        }
    }
}

fn spelled(character: &str) -> String {
    if character.is_ascii() {
        return character.to_owned();
    }
    let points: Vec<String> = character
        .chars()
        .map(|point| format!("U+{:04X}", u32::from(point)))
        .collect();
    points.join(" ")
}

/// What the palette calls the set: `Length limit: at most 50 bytes`.
pub(super) fn set_name(limit: Limit) -> String {
    let phrase = match limit.content() {
        Content::Text => LengthPhrase::SetName,
        Content::Email => LengthPhrase::SetNameEmail,
        Content::Url => LengthPhrase::SetNameUrl,
    };
    fill(pattern_length_phrase(phrase), &[("bounds", &bounds(limit))])
}

/// The limit in words: `at most 50 bytes`, `at least 8 graphemes`,
/// `8 to 50 code points`. The noun follows the last number.
fn bounds(limit: Limit) -> String {
    let (phrase, last) = match (limit.min(), limit.max()) {
        (Some(_), Some(most)) => (LengthPhrase::BoundsBetween, most),
        (None, Some(most)) => (LengthPhrase::BoundsAtMost, most),
        (Some(least), None) => (LengthPhrase::BoundsAtLeast, least),
        // A limit has a bound (`Limit::new`). Said as no number rather than
        // reached into.
        (None, None) => (LengthPhrase::BoundsAtMost, 0),
    };
    let number = |bound: Option<u32>| bound.map_or_else(String::new, |bound| bound.to_string());
    fill(
        pattern_length_phrase(phrase),
        &[
            ("min", &number(limit.min())),
            ("max", &number(limit.max())),
            ("unit", pattern_unit_noun(limit.unit(), last == 1)),
        ],
    )
}

/// The command that makes the values of `limit`. The unit is written even
/// where it is the one the command counts in by itself: a report is read by
/// somebody who does not know which one that is.
pub(super) fn command(limit: Limit) -> String {
    let option = |phrase, name, bound: Option<u32>| {
        bound.map_or_else(String::new, |bound| {
            fill(pattern_length_phrase(phrase), &[(name, &bound.to_string())])
        })
    };
    let bounds = option(LengthPhrase::CommandMin, "min", limit.min())
        + &option(LengthPhrase::CommandMax, "max", limit.max());
    let content = match limit.content() {
        Content::Text => String::new(),
        other => fill(
            pattern_length_phrase(LengthPhrase::CommandContent),
            &[("content", other.id())],
        ),
    };
    fill(
        pattern_length_phrase(LengthPhrase::Command),
        &[
            ("command", COMMAND),
            ("bounds", &bounds),
            ("unit", limit.unit().id()),
            ("content", &content),
        ],
    )
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;
    use nkb_core::boundary::{FieldRule, MadeValue};

    fn limit(unit: Unit, min: Option<u32>, max: Option<u32>) -> Limit {
        Limit::new(unit, min, max).expect("a limit in range")
    }

    fn values(limit: Limit) -> Vec<LengthValue> {
        nkb_core::boundary::values(FieldRule::Length(limit))
            .into_iter()
            .map(|value| match value {
                MadeValue::Length(value) => value,
                other => panic!("not a length: {other:?}"),
            })
            .collect()
    }

    fn named(limit: Limit, id: &str) -> LengthValue {
        values(limit)
            .into_iter()
            .find(|value| value.id() == id)
            .unwrap_or_else(|| panic!("no value called {id}"))
    }

    #[test]
    fn a_name_is_the_recipe_in_plain_ascii() {
        let bytes = limit(Unit::Bytes, None, Some(50));
        let names: Vec<String> = ["empty", "letters-49", "counterstring-50", "two-byte-50"]
            .iter()
            .map(|id| value_name(&named(bytes, id)))
            .collect();
        assert_eq!(
            names,
            [
                "Empty value",
                "49 x a",
                "Counterstring of 50",
                "25 x U+0142"
            ]
        );
        // One letter in front, so the limit falls inside the last character.
        assert_eq!(
            value_name(&named(bytes, "two-byte-51")),
            "1 x a + 25 x U+0142"
        );
        // The family, whose joiners nobody can see, by its code points.
        assert_eq!(
            value_name(&named(bytes, "cluster-50")),
            "14 x a + 2 x U+1F468 U+200D U+1F469 U+200D U+1F467"
        );
        for value in values(bytes) {
            assert!(value_name(&value).is_ascii(), "{}", value.id());
        }
    }

    #[test]
    fn what_a_name_says_about_the_padding_is_what_the_text_starts_with() {
        let bytes = values(limit(Unit::Bytes, None, Some(50)));
        let names: Vec<String> = bytes.iter().map(value_name).collect();
        for expected in [
            "Counterstring of 51",
            "1 x a + 24 x U+0142",
            "2 x a + 16 x U+20AC",
            "3 x a + 12 x U+1F600",
            "15 x a + 2 x U+1F468 U+200D U+1F469 U+200D U+1F467",
        ] {
            assert!(names.iter().any(|name| name == expected), "{expected}");
        }
        for (value, name) in bytes.iter().zip(&names) {
            if let Recipe::Repeated { padding, .. } = value.recipe() {
                let text = MadeValue::Length(*value).materialise();
                let letters = text.chars().take_while(|&c| c == 'a').count();
                assert!(letters >= padding as usize, "{name}");
            }
        }
    }

    #[test]
    fn the_set_is_named_by_its_limit_and_the_noun_follows_the_number() {
        let name = |unit, min, max| set_name(limit(unit, min, max));
        assert_eq!(
            name(Unit::Bytes, None, Some(50)),
            "Length limit: at most 50 bytes"
        );
        assert_eq!(
            name(Unit::Graphemes, Some(8), None),
            "Length limit: at least 8 graphemes"
        );
        assert_eq!(
            name(Unit::CodePoints, Some(8), Some(50)),
            "Length limit: 8 to 50 code points"
        );
        assert_eq!(
            name(Unit::Utf16, None, Some(1)),
            "Length limit: at most 1 UTF-16 unit"
        );
        assert_eq!(
            name(Unit::Graphemes, Some(1), None),
            "Length limit: at least 1 grapheme"
        );
    }

    #[test]
    fn the_command_writes_every_option_in_the_words_of_the_command() {
        assert_eq!(
            command(limit(Unit::Graphemes, None, Some(50))),
            "nkb boundary --max-length 50 --unit graphemes"
        );
        assert_eq!(
            command(limit(Unit::CodePoints, Some(8), None)),
            "nkb boundary --min-length 8 --unit code-points"
        );
        assert_eq!(
            command(limit(Unit::Utf16, Some(8), Some(50))),
            "nkb boundary --min-length 8 --max-length 50 --unit utf16"
        );
    }

    #[test]
    fn what_to_expect_follows_which_side_of_the_limit_the_length_is_on() {
        let both = limit(Unit::Graphemes, Some(8), Some(50));
        let expected = |id: &str| super::expected(both, &named(both, id));
        assert_eq!(
            expected("empty"),
            "Refused: nothing is under the limit of 8 to 50 graphemes."
        );
        assert_eq!(
            expected("letters-7"),
            "Refused: a length of 7 is under the limit of 8 to 50 graphemes."
        );
        assert_eq!(
            expected("letters-8"),
            "Accepted: a length of 8 is inside the limit of 8 to 50 graphemes."
        );
        assert_eq!(
            expected("letters-50"),
            "Accepted: a length of 50 is inside the limit of 8 to 50 graphemes."
        );
        assert_eq!(
            expected("letters-51"),
            "Refused, or cut to the limit: a length of 51 is over the limit of 8 to 50 graphemes."
        );

        let most = limit(Unit::Bytes, None, Some(50));
        assert_eq!(
            super::expected(most, &named(most, "empty")),
            "Accepted, unless the field must be filled in: the limit of at most 50 bytes sets no least."
        );
    }

    #[test]
    fn an_address_is_named_by_its_length_and_the_command_says_what_it_is() {
        let of = |content, most| {
            limit(Unit::Bytes, None, Some(most))
                .of_content(content)
                .expect("long enough")
        };
        let email = of(Content::Email, 320);
        assert_eq!(
            set_name(email),
            "Length limit of an e-mail address: at most 320 bytes"
        );
        assert_eq!(
            command(email),
            "nkb boundary --max-length 320 --unit bytes --content email"
        );
        assert_eq!(
            value_name(&named(email, "email-320")),
            "E-mail address of 320"
        );
        assert_eq!(
            value_name(&named(email, "local-part-65")),
            "E-mail address with 65 before the at sign"
        );
        assert_eq!(
            super::expected(email, &named(email, "email-320")),
            "Accepted by the limit of at most 320 bytes, or refused as an address: mail cannot be sent to one of more than 254 characters."
        );
        let url = of(Content::Url, 50);
        assert_eq!(value_name(&named(url, "url-50")), "Web address of 50");
        assert_eq!(
            value_name(&named(url, "url-two-byte-50")),
            "Web address of 50 with U+0142"
        );
        assert_eq!(
            super::expected(url, &named(url, "url-two-byte-51")),
            "Refused, or cut to the limit: a length of 51 is over the limit of at most 50 bytes."
        );
    }
}
