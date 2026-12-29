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
    /// Over the columns of the values: the name of each, how long it is or what
    /// it is, and what the rule says about it.
    Value,
    Length,
    Typed,
    RuleSays,
    /// Beside the button, before it is pressed: with the shortcut and without.
    OrderWithKeys,
    OrderWithoutKeys,
    /// The same once these are the values in use.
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
            "A grapheme is what a person sees as one character. Many sites count UTF-16 units instead, and there one emoji counts as 2 or more."
        }
        GeneratorsLabel::TypeThese => "Type these next",
        GeneratorsLabel::Value => "Value",
        GeneratorsLabel::Length => "Length",
        GeneratorsLabel::Typed => "What is typed",
        GeneratorsLabel::RuleSays => "The rule says",
        GeneratorsLabel::OrderWithKeys => {
            "They are typed in this order from the marked one, one with every press of {keys}."
        }
        GeneratorsLabel::OrderWithoutKeys => {
            "They are typed in this order from the marked one, one with every press of the shortcut that types the next value."
        }
        GeneratorsLabel::InUseWithKeys => {
            "In use now. Click a field in any app and press {keys}. Every press types the next value."
        }
        GeneratorsLabel::InUseWithoutKeys => {
            "In use now. Click a field in any app and use the shortcut that types the next value."
        }
    })
}

/// A word of the page that carries nothing, ready to show.
#[must_use]
pub fn generators_label(label: GeneratorsLabel) -> &'static str {
    pattern_generators_label(label)
}

/// Beside the button that hands the values to the shortcut: what a press of it
/// does, or - `in_use` - that it is done. `keys` is the shortcut, where the
/// desktop said which it is.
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

/// What stands over the second column of the values of `generator`: a length is
/// counted, and a number or a day is written as it is typed.
#[must_use]
pub fn made_column(generator: Generator) -> &'static str {
    pattern_generators_label(match generator {
        Generator::Length => GeneratorsLabel::Length,
        Generator::Number | Generator::Date => GeneratorsLabel::Typed,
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
