//! What a generated value says about itself, held to the text it makes, for any
//! unit and any count - the count of characters and both kinds of preview.

// A failed expectation in a test is a failed test.
#![allow(clippy::panic, clippy::expect_used)]

use nkb_core::graphemes::{count, count_runs};
use nkb_core::preview::{ValuePreview, preview_as_is, preview_of};
use nkb_core::text::LiteralText;
use nkb_core::value::ValueBody;
use proptest::prelude::*;

/// Characters that join with what stands beside them, each by another rule of
/// UAX #29, beside a few that never do.
const JOINING: [char; 20] = [
    'a',
    ' ',
    '\u{0301}',  // a combining accent
    '\u{200D}',  // the joiner of an emoji sequence
    '\u{1F469}', // a woman
    '\u{1F3FD}', // a skin tone
    '\u{FE0F}',  // emoji presentation
    '\u{1F1F5}', // half a flag
    '\u{1F1F1}', // the other half
    '\u{1100}',  // Hangul, a leading consonant
    '\u{1161}',  // Hangul, a vowel
    '\u{11A8}',  // Hangul, a trailing consonant
    '\u{AC00}',  // a whole Hangul syllable
    '\u{0915}',  // Devanagari, a consonant
    '\u{094D}',  // the sign that joins two of them
    '\u{0600}',  // stands before what follows
    '\u{0903}',  // stands after what came before
    '\r',
    '\n',
    '\u{200B}', // a zero-width space, a control
];

fn unit() -> impl Strategy<Value = String> {
    prop::collection::vec(prop::sample::select(JOINING.as_slice()), 1..5)
        .prop_map(|unit| unit.into_iter().collect())
}

/// One or two repeated units, as a value makes them.
fn recipe() -> impl Strategy<Value = ValueBody> {
    let one = (unit(), 1u32..40).prop_map(|(unit, count)| ValueBody::Repeat {
        unit: LiteralText::new(unit),
        count,
    });
    let two =
        (unit(), 1u32..12, unit(), 1u32..40).prop_map(|(padding, padding_count, unit, count)| {
            ValueBody::Padded {
                padding: LiteralText::new(padding),
                padding_count,
                unit: LiteralText::new(unit),
                count,
            }
        });
    prop_oneof![one, two]
}

proptest! {
    #[test]
    fn a_recipe_counts_the_characters_of_the_text_it_makes(body in recipe()) {
        let text = body.materialise().expect("a small recipe can be built");
        prop_assert_eq!(body.graphemes(), count(&text));
    }

    #[test]
    fn the_two_previews_differ_in_nothing_but_what_stands_for_a_character(body in recipe()) {
        let lengths = |preview: &ValuePreview| match preview {
            ValuePreview::Text(text) => vec![text.shown.chars().count()],
            ValuePreview::Recipe(made) => vec![made.unit.chars().count()],
            ValuePreview::Padded { padding, rest } => {
                vec![padding.unit.chars().count(), rest.unit.chars().count()]
            }
        };
        prop_assert_eq!(lengths(&preview_of(&body)), lengths(&preview_as_is(&body)));
    }

    #[test]
    fn a_preview_as_it_is_holds_the_text_itself(text in prop::collection::vec(any::<char>(), 0..90)) {
        let text: String = text.into_iter().collect();
        let body = ValueBody::Literal(LiteralText::new(text.clone()));
        let ValuePreview::Text(shown) = preview_as_is(&body) else {
            panic!("a written value is shown as its text");
        };
        prop_assert_eq!(shown.shown, text);
        prop_assert_eq!(shown.elided_total, None);
    }
}

/// The canary: a unit's own count times its repetitions is the answer nobody
/// would check, and it is wrong for every one of these.
#[test]
fn repetitions_join_where_a_product_would_not_see_it() {
    for (unit, times) in [("\u{0301}", 1000), ("\u{1F1F5}", 1001), ("\u{1100}", 500)] {
        let counted = count_runs(&[(unit, times)]);
        assert_eq!(counted, count(&unit.repeat(times as usize)), "{unit:?}");
        assert_ne!(counted, count(unit) * times as usize, "{unit:?}");
    }
}

/// A million characters are counted from a handful, so this ends at once.
#[test]
fn the_longest_value_the_format_allows_is_counted_without_being_built() {
    assert_eq!(count_runs(&[("a", 1_000_000)]), 1_000_000);
    assert_eq!(
        count_runs(&[("a", u32::MAX), ("b", u32::MAX)]),
        2 * u32::MAX as usize
    );
}
