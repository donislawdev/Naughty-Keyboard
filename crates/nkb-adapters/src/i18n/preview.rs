//! A value described beside its preview (`ux-spec.md` 6 G): the line the preview
//! draws, how much of the value it is, what the value is made of, and what the
//! shipped typeface does not promise to draw.

use nkb_core::preview::{ShapeFact, ValuePreview};

use super::fill;
use super::foreign::code_point;
use super::palette::{PaletteLabel, pattern_palette_label};
use crate::language::said;

/// The pattern for one shape fact. `ux-spec.md` 6, section G.
///
/// # Why the counted facts read `name × N` rather than `N names`
///
/// 🔴 Because there is no plural mechanism here, and two patterns would not be
/// enough to build one. The sketch in `ux-spec.md` 2 draws `3 zero-width spaces`,
/// which needs English plural agreement. Polish needs THREE forms for the same
/// sentence, and the next language may need more. A form that carries the number
/// beside an uninflected name is the only one that survives translation without
/// a mechanism we do not have. The sketch says of itself that it is "content, not
/// appearance", so this is a rendering of it rather than a departure from it.
///
/// `×` is `U+00D7`, already in the document's own sketch (`100 000 × "a"`), and
/// present in the shipped typeface.
fn pattern_shape(fact: ShapeFact) -> &'static str {
    said!(match fact {
        // Reordering first in the list the core builds, and named plainly here:
        // a tester who misses this reads the field backwards rather than seeing
        // a defect.
        ShapeFact::BidiControl(_) => "reordering control × {count}",
        ShapeFact::ZeroWidth(_) => "zero-width × {count}",
        ShapeFact::UnusualSpace(_) => "unusual space × {count}",
        ShapeFact::SoftHyphen(_) => "soft hyphen × {count}",
        ShapeFact::LineBreak(_) => "line break × {count}",
        ShapeFact::Tab(_) => "tab × {count}",
        ShapeFact::OtherControl(_) => "control character × {count}",
        // No count: these are about WHERE, and there is only one of each end.
        ShapeFact::LeadingSpace => "leading space",
        ShapeFact::TrailingSpace => "trailing space",
    })
}

/// One shape fact as a person reads it.
#[must_use]
pub fn shape_fact(fact: ShapeFact) -> String {
    let count = match fact {
        ShapeFact::BidiControl(n)
        | ShapeFact::ZeroWidth(n)
        | ShapeFact::UnusualSpace(n)
        | ShapeFact::SoftHyphen(n)
        | ShapeFact::LineBreak(n)
        | ShapeFact::Tab(n)
        | ShapeFact::OtherControl(n) => n,
        ShapeFact::LeadingSpace | ShapeFact::TrailingSpace => 0,
    };
    fill(pattern_shape(fact), &[("count", &count.to_string())])
}

/// Every fact about the value, on one line, in the order the core put them.
///
/// The separator is `·` (`U+00B7`), from the sketch in `ux-spec.md` 2. Joining
/// happens here rather than in the core because a separator is text, and
/// untouchable rule 9 keeps text out of the layer below.
#[must_use]
pub fn shape_line(facts: &[ShapeFact]) -> String {
    facts
        .iter()
        .map(|fact| shape_fact(*fact))
        .collect::<Vec<_>>()
        .join(" · ")
}

/// The line a preview draws, and - when it is a fragment - the sentence that
/// says how much of the value it is. One function for the band of the value
/// that went out, the band of the one about to go, and every value row of the
/// value window (the owner's point 5), so the three cannot preview one value
/// two ways.
#[must_use]
pub fn preview_line(preview: &ValuePreview) -> (String, String) {
    match preview {
        ValuePreview::Text(text) => (
            text.shown.clone(),
            // An empty string rather than an Option, because the view's switch
            // is set from `is_empty()` and a second representation of "nothing"
            // would be one more thing that can disagree with the first.
            text.elided_total.map_or_else(String::new, |total| {
                preview_elided(text.shown.chars().count(), total)
            }),
        ),
        // A recipe is the whole value, exactly, so nothing is elided and there
        // is nothing to confess.
        ValuePreview::Recipe(made) => (recipe(made.count, &made.unit), String::new()),
        ValuePreview::Padded { padding, rest } => (
            padded_recipe(
                &recipe(padding.count, &padding.unit),
                &recipe(rest.count, &rest.unit),
            ),
            String::new(),
        ),
    }
}

/// What the palette says when the preview is only part of the value.
///
/// 🔴 Said out loud, never implied. A preview showing a hundred characters of a
/// million without a word would be the tool answering "what did I send" with a
/// fragment presented as the whole - which is the silence untouchable rule 1
/// forbids.
#[must_use]
pub fn preview_elided(shown: usize, total: usize) -> String {
    fill(
        pattern_palette_label(PaletteLabel::PreviewElided),
        &[("shown", &shown.to_string()), ("total", &total.to_string())],
    )
}

/// A generated value as the preview shows it: `255 × "a"`.
///
/// The count is written in plain digits. `ux-spec.md` 2 sketches `100 000`,
/// and grouping digits is a locale's decision this module has no mechanism
/// for, the same gap as the plural in `OBS-120`. Plain digits also match the
/// counters on the line below, which print them that way too.
///
/// `unit` arrives with its invisible characters already replaced by the marker.
/// A unit holding a quotation mark reads as `3 × """`: ambiguous to the eye and
/// still true, and no catalogue value has one.
#[must_use]
pub fn recipe(count: u32, unit: &str) -> String {
    fill(
        pattern_palette_label(PaletteLabel::Recipe),
        &[("count", &count.to_string()), ("unit", unit)],
    )
}

/// A generated value of two parts as the preview shows it:
/// `1 × "a" + 25 × "ł"`. Each part is a [`recipe`], already written.
#[must_use]
pub fn padded_recipe(padding: &str, rest: &str) -> String {
    fill(
        pattern_palette_label(PaletteLabel::PaddedRecipe),
        &[("padding", padding), ("rest", rest)],
    )
}

/// How many characters the typeface note names before it counts the rest.
///
/// Eight, because the longest list any shipped value produces is eight - the
/// full-width Latin one - so every shipped value is named whole. Past that the
/// note grows by a line for roughly every eight more and pushes the counters,
/// which a tester came to read, down the palette. Measured 2026-09-23 in the
/// palette render: six code points take two lines, the first holding five
/// after the words.
const NOT_GUARANTEED_LISTED: usize = 8;

/// The note under the preview naming what the shipped typeface does not draw.
///
/// `None` for an empty list, so "nothing to say" has one representation and a
/// caller cannot show a note that ends in a colon.
///
/// The characters are written as `U+30B9`, never as themselves, and that is the
/// whole point of the note: a character outside the guarantee may draw as the
/// empty rectangle the note exists to explain. The notation is the Unicode
/// standard's own and reads the same in every language, which is why it is
/// written here rather than behind a key of its own.
#[must_use]
pub fn not_guaranteed(outside: &[char]) -> Option<String> {
    if outside.is_empty() {
        return None;
    }
    let list = outside
        .iter()
        .take(NOT_GUARANTEED_LISTED)
        .copied()
        .map(code_point)
        .collect::<Vec<_>>()
        .join(" ");
    let rest = outside.len().saturating_sub(NOT_GUARANTEED_LISTED);
    Some(if rest == 0 {
        fill(
            pattern_palette_label(PaletteLabel::NotGuaranteed),
            &[("list", &list)],
        )
    } else {
        fill(
            pattern_palette_label(PaletteLabel::NotGuaranteedMore),
            &[("list", &list), ("rest", &rest.to_string())],
        )
    })
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;

    #[test]
    fn a_recipe_reads_the_way_the_sketch_draws_it() {
        // The sketch in `ux-spec.md` 2, less the digit grouping - see `recipe`.
        assert_eq!(recipe(100_000, "a"), "100000 \u{D7} \"a\"");
        // A unit holding braces is copied, never substituted a second time.
        assert_eq!(recipe(2, "{count}"), "2 \u{D7} \"{count}\"");
    }

    #[test]
    fn the_typeface_note_names_code_points_and_counts_what_it_does_not_name() {
        // Nothing outside the guarantee: nothing to say, and no way to say it.
        assert_eq!(not_guaranteed(&[]), None);

        // Written as code points, padded to four digits in the basic plane and
        // five above it - the form a tester can paste into a search.
        assert_eq!(
            not_guaranteed(&['\u{1F600}']).as_deref(),
            Some("may not show in the palette's font: U+1F600")
        );
        assert_eq!(
            not_guaranteed(&['\u{E9}', '\u{1D407}']).as_deref(),
            Some("may not show in the palette's font: U+00E9 U+1D407")
        );

        // Exactly as many as the note lists: named whole, no tail.
        let eight: Vec<char> = ('\u{FF41}'..='\u{FF48}').collect();
        let whole = not_guaranteed(&eight).expect("eight characters are something to say");
        assert!(whole.ends_with("U+FF48"), "{whole}");
        assert!(!whole.contains("more"), "{whole}");

        // One past it: the ninth is counted, not named.
        let nine: Vec<char> = ('\u{FF41}'..='\u{FF49}').collect();
        let counted = not_guaranteed(&nine).expect("nine characters are something to say");
        assert!(counted.ends_with("U+FF48 and 1 more"), "{counted}");
        assert!(!counted.contains("U+FF49"), "{counted}");
        assert!(
            !counted.contains('{'),
            "a placeholder was left standing: {counted}"
        );
    }
}
