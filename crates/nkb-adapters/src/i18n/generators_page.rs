//! The words of the page of the generators (`D228`). What a generator asks and
//! what it makes are `generator.rs`'s, which the extension says too.

use nkb_core::boundary::Generator;

use super::fill;
use crate::language::said;

/// The words of the page around the form and its values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GeneratorsLabel {
    Search,
    /// The way back to the list, where the list and the page take turns.
    AllGenerators,
    /// The group of the generators there are.
    Limits,
    /// Under the name of a generator in the list: what it finds out.
    LengthFinds,
    NumberFinds,
    DateFinds,
    /// In a line with nothing typed in it, where nothing means no bound.
    NoLimit,
    /// The same in the line for the step, which most fields say nothing of.
    NotStated,
    /// Under the choice of what a length is counted in.
    UnitNote,
    /// The one thing to do with the values.
    TypeThese,
    /// Over the columns of the values: the name of each, what it is, and what the
    /// rule says about it. A length stands under the name of its unit.
    Value,
    Typed,
    RuleSays,
    /// In place of a value that is no text at all, so that a press which types
    /// nothing is no surprise.
    NothingTyped,
    /// Under the button, where the values have one: what a counterstring is.
    Counterstring,
    /// Beside the button: with the shortcut and without.
    OrderWithKeys,
    OrderWithoutKeys,
    /// In place of the button once these are the values in use, and what to do
    /// then.
    InUse,
    InUseWithKeys,
    InUseWithoutKeys,
}

fn pattern_generators_label(label: GeneratorsLabel) -> &'static str {
    said!(match label {
        GeneratorsLabel::Search => "Search generators",
        GeneratorsLabel::AllGenerators => "All generators",
        GeneratorsLabel::Limits => "Limits of a field",
        GeneratorsLabel::LengthFinds => "How much text a field takes",
        GeneratorsLabel::NumberFinds => "Which numbers a field takes",
        GeneratorsLabel::DateFinds => "Which days a field takes",
        GeneratorsLabel::NoLimit => "no limit",
        GeneratorsLabel::NotStated => "not stated",
        GeneratorsLabel::UnitNote => {
            "An emoji counts as one. Many sites count UTF-16 units instead, and there it counts as 2 or more."
        }
        GeneratorsLabel::TypeThese => "Type these next",
        GeneratorsLabel::Value => "Value",
        GeneratorsLabel::Typed => "What is typed",
        GeneratorsLabel::RuleSays => "Your rule says",
        GeneratorsLabel::NothingTyped => "nothing is typed",
        GeneratorsLabel::Counterstring => {
            "A counterstring counts itself, as in 2*4*6*8*11*. The number before each * is its place, so the end of what the field kept says how much that is."
        }
        GeneratorsLabel::OrderWithKeys => {
            "They are typed in this order from the marked one, one with every press of {keys}."
        }
        GeneratorsLabel::OrderWithoutKeys => {
            "They are typed in this order from the marked one, one with every press of the shortcut that types the next value."
        }
        GeneratorsLabel::InUse => "In use now",
        GeneratorsLabel::InUseWithKeys => {
            "Click a field in any app and press {keys}. Every press types the next value."
        }
        GeneratorsLabel::InUseWithoutKeys => {
            "Click a field in any app and use the shortcut that types the next value."
        }
    })
}

/// A word of the page that carries nothing, ready to show.
#[must_use]
pub fn generators_label(label: GeneratorsLabel) -> &'static str {
    pattern_generators_label(label)
}

/// Beside the button that hands the values to the shortcut: what a press of it
/// does, or - `in_use` - what to do now that it is done. `keys` is the shortcut,
/// where the desktop said which it is.
#[must_use]
pub fn made_order(in_use: bool, keys: Option<&str>) -> String {
    let label = match (in_use, keys) {
        (false, Some(_)) => GeneratorsLabel::OrderWithKeys,
        (false, None) => GeneratorsLabel::OrderWithoutKeys,
        (true, Some(_)) => GeneratorsLabel::InUseWithKeys,
        (true, None) => GeneratorsLabel::InUseWithoutKeys,
    };
    fill(
        pattern_generators_label(label),
        &[("keys", keys.unwrap_or_default())],
    )
}

/// What `generator` finds out about a field, in the few words a list has room
/// for.
#[must_use]
pub fn generator_finds(generator: Generator) -> &'static str {
    pattern_generators_label(match generator {
        Generator::Length => GeneratorsLabel::LengthFinds,
        Generator::Number => GeneratorsLabel::NumberFinds,
        Generator::Date => GeneratorsLabel::DateFinds,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every sentence with a place in it goes through a function that fills it,
    /// so a brace never reaches the window.
    #[test]
    fn every_place_is_filled() {
        for in_use in [true, false] {
            let with = made_order(in_use, Some("Alt+Shift+N"));
            assert!(with.contains("Alt+Shift+N"), "{with}");
            for said in [with, made_order(in_use, None)] {
                assert!(!said.contains(['{', '}']), "{said}");
            }
        }
        // The canary: the same sentence asked for as a word would keep it.
        assert!(generators_label(GeneratorsLabel::OrderWithKeys).contains('{'));
    }
}
