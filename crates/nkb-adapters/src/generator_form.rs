//! The form of a generator (`D178`, `D217`): the rule a field states,
//! typed as two or three lines and one or two choices, and the values that
//! test it.
//!
//! # One form for three generators
//!
//! A length limit, a range of numbers and a range of days are typed, listed
//! and used the same way, so they are one form with other lines and other
//! choices, not three forms (`GUI` rule 2). [`Generator`] says which one it
//! is. The window draws the lines, the choices and the rows it is given and
//! knows nothing of what they mean.
//!
//! # What is typed here, and why there is no text field
//!
//! For the reason the pack search has none (`query.rs`, `OBS-145`): a text
//! field of the toolkit copies and pastes on its own. The window hands every
//! key press to the line that has the keyboard ([`GeneratorForm::press`]) and
//! draws the text back.
//!
//! # The list follows what is typed
//!
//! Every press that changes a line, and every other choice, makes the list
//! again, so the tester sees what the rule gives before using it. It is made
//! from recipes (`nkb_core::boundary`): the largest limit is listed without
//! building one of its values.
//!
//! # No toolkit here
//!
//! GUI rule 15. The palette's window and the extension's panel draw the same
//! form (`D209`), and it is tested without either.

use nkb_core::boundary::date::DateProblem;
use nkb_core::boundary::number::NumberProblem;
use nkb_core::boundary::{
    self, Content, DateNotation, DateRange, FieldRule, Generator, Limit, LimitProblem, MadeValue,
    NumberRange, Separator, Side, Unit,
};

use crate::boundary_text::value_name;
use crate::i18n;
use crate::query::{KeyPress, Pressed};

mod typed;

use typed::{Line, Takes, Typed, day_text, number_text};

/// What the lines of `generator` take, in the order they stand.
const fn lines_of(generator: Generator) -> &'static [Takes] {
    match generator {
        // The most first: a specification that names one number names that.
        Generator::Length => &[Takes::Length, Takes::Length],
        Generator::Number => &[Takes::Number, Takes::Number, Takes::Step],
        Generator::Date => &[Takes::Day, Takes::Day],
    }
}

/// How many options each choice of `generator` has.
const fn choices_of(generator: Generator) -> &'static [usize] {
    const LENGTH: [usize; 2] = [Unit::ALL.len(), Content::ALL.len()];
    const NUMBER: [usize; 1] = [Separator::ALL.len()];
    const DATE: [usize; 1] = [DateNotation::ALL.len()];
    match generator {
        Generator::Length => &LENGTH,
        Generator::Number => &NUMBER,
        Generator::Date => &DATE,
    }
}

/// What the window opens with: a generator, and the rule to change from there,
/// which is the one in use, the one the field in the page declares, or the one the
/// tester typed in the search of the extension's panel. `None` opens it empty.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Opening {
    pub generator: Generator,
    pub rule: Option<FieldRule>,
}

/// Why what is typed gives no values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormProblem {
    Length(LimitProblem),
    Number(NumberProblem),
    Date(DateProblem),
    /// A minus with no digit after it.
    NumberUnfinished,
    /// A day without all of its eight digits.
    DayUnfinished,
    /// The day in the line of this index is in no calendar.
    NoSuchDay(usize),
}

/// One line to type into, as finished words and facts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypedLine {
    pub label: &'static str,
    /// What is typed so far, as the line shows it.
    pub text: String,
    /// It stands in the way of a list. Nothing typed at all is no fault of
    /// any line, and neither is a text not finished yet.
    pub at_fault: bool,
}

/// One choice among a few, as finished words and one fact.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice {
    pub label: &'static str,
    pub options: Vec<String>,
    /// The place of the option in effect.
    pub chosen: usize,
}

/// One value of the list, as finished words and one fact.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValueLine {
    /// What the value is called - in a ticket too.
    pub name: String,
    /// How long it is, counted the way the limit is - or, of a number or a
    /// day, the text itself.
    pub detail: String,
    /// What a field that keeps to the rule does with it, in words.
    pub side: &'static str,
    /// A field that keeps to the rule does not take it.
    pub refused: bool,
}

/// What the window's main action hands on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Use {
    pub rule: FieldRule,
    /// The value to start from, by identifier - `None` for the first, where a
    /// set starts anyway.
    pub start: Option<String>,
}

/// The lines, the choices, and what they give.
#[derive(Debug, Clone)]
pub struct GeneratorForm {
    generator: Generator,
    lines: Vec<Line>,
    /// The option in effect of each choice, by place.
    chosen: Vec<usize>,
    /// The values of the rule the form says now - or why it says none.
    made: Result<(FieldRule, Vec<MadeValue>), FormProblem>,
    /// The row the walk starts from. Always a row of the list.
    selected: usize,
}

impl GeneratorForm {
    #[must_use]
    pub fn new(opening: Opening) -> Self {
        let Opening { generator, rule } = opening;
        let (texts, chosen) = rule.map_or_else(|| (Vec::new(), Vec::new()), typed_for);
        let texts: Vec<&str> = texts.iter().map(String::as_str).collect();
        Self::typed(generator, &texts, &chosen)
    }

    /// The form with these texts typed and these options chosen, in the order
    /// the lines and the choices stand - what a window that keeps itself as
    /// text reads back (`D209`). A text or an option too many is left out, and
    /// one that is not there is an empty line or the first option.
    #[must_use]
    pub fn typed(generator: Generator, texts: &[&str], chosen: &[usize]) -> Self {
        let lines = lines_of(generator)
            .iter()
            .enumerate()
            .map(|(at, &takes)| Line::with(takes, texts.get(at).copied().unwrap_or_default()))
            .collect();
        let chosen = choices_of(generator)
            .iter()
            .enumerate()
            .map(|(at, &options)| {
                chosen
                    .get(at)
                    .copied()
                    .filter(|&one| one < options)
                    .unwrap_or(0)
            })
            .collect();
        let mut form = Self {
            generator,
            lines,
            chosen,
            made: Err(FormProblem::Length(LimitProblem::NoBound)),
            selected: 0,
        };
        form.make();
        form
    }

    /// Makes the list again from what is typed and chosen, and starts it from
    /// its first value: a row of another list is not this one's.
    fn make(&mut self) {
        self.made = self.rule().map(|rule| (rule, boundary::values(rule)));
        self.selected = 0;
    }

    /// The rule the lines and the choices say.
    fn rule(&self) -> Result<FieldRule, FormProblem> {
        match self.generator {
            Generator::Length => Limit::new(
                option_at(&Unit::ALL, self.chosen_at(0)),
                self.lines[1].length(),
                self.lines[0].length(),
            )
            .and_then(|limit| limit.of_content(option_at(&Content::ALL, self.chosen_at(1))))
            .map(FieldRule::Length)
            .map_err(FormProblem::Length),
            Generator::Number => {
                let number = |at: usize| match self.lines[at].number() {
                    Typed::Nothing => Ok(None),
                    Typed::Is(number) => Ok(Some(number)),
                    Typed::Unfinished | Typed::NoSuchThing => Err(FormProblem::NumberUnfinished),
                };
                NumberRange::new(number(0)?, number(1)?, number(2)?, self.separator())
                    .map(FieldRule::Number)
                    .map_err(FormProblem::Number)
            }
            Generator::Date => {
                let day = |at: usize| match self.lines[at].day() {
                    Typed::Nothing => Ok(None),
                    Typed::Is(day) => Ok(Some(day)),
                    Typed::Unfinished => Err(FormProblem::DayUnfinished),
                    Typed::NoSuchThing => Err(FormProblem::NoSuchDay(at)),
                };
                let notation = option_at(&DateNotation::ALL, self.chosen_at(0));
                DateRange::new(day(0)?, day(1)?, notation)
                    .map(FieldRule::Date)
                    .map_err(FormProblem::Date)
            }
        }
    }

    fn chosen_at(&self, choice: usize) -> usize {
        self.chosen.get(choice).copied().unwrap_or(0)
    }

    /// The decimal sign a number is shown with: the one chosen for the field.
    fn separator(&self) -> Separator {
        match self.generator {
            Generator::Number => option_at(&Separator::ALL, self.chosen_at(0)),
            Generator::Length | Generator::Date => Separator::Dot,
        }
    }

    #[must_use]
    pub const fn generator(&self) -> Generator {
        self.generator
    }

    /// Applies one key press to the line at `line`. The answer says whether
    /// the press was the line's.
    pub fn press(&mut self, line: usize, press: KeyPress<'_>) -> Pressed {
        let Some(line) = self.lines.get_mut(line) else {
            return Pressed::NotOurs;
        };
        let pressed = line.press(press);
        if pressed == Pressed::Changed {
            self.make();
        }
        pressed
    }

    /// Takes the option at `option` of the choice at `choice`. `false` when
    /// that is the one in effect already, or there is none.
    pub fn choose(&mut self, choice: usize, option: usize) -> bool {
        let options = choices_of(self.generator).get(choice).copied().unwrap_or(0);
        match self.chosen.get_mut(choice) {
            Some(chosen) if option < options && *chosen != option => {
                *chosen = option;
                self.make();
                true
            }
            _ => false,
        }
    }

    /// The option one step along the choice at `choice`. Stays at either end
    /// rather than wrapping, as the list does.
    pub fn step(&mut self, choice: usize, forward: bool) -> bool {
        let at = self.chosen_at(choice);
        let to = if forward {
            at.saturating_add(1)
        } else {
            at.saturating_sub(1)
        };
        self.choose(choice, to)
    }

    /// Moves the start one value down. Stays on the last.
    pub fn next(&mut self) {
        if self.selected + 1 < self.values().len() {
            self.selected += 1;
        }
    }

    /// Moves the start one value up. Stays on the first.
    pub const fn previous(&mut self) {
        self.selected = self.selected.saturating_sub(1);
    }

    /// Starts from row `row` of the list - a click on it. A row the list does
    /// not have changes nothing.
    pub fn select(&mut self, row: usize) {
        if row < self.values().len() {
            self.selected = row;
        }
    }

    /// The lines to type into, in the order they stand.
    #[must_use]
    pub fn typed_lines(&self) -> Vec<TypedLine> {
        let labels = i18n::generator_lines(self.generator);
        let at_fault = self.line_at_fault();
        self.lines
            .iter()
            .zip(labels)
            .enumerate()
            .map(|(at, (line, &label))| TypedLine {
                label: i18n::generator_label(label),
                text: line.shown(self.separator()),
                at_fault: at_fault == Some(at),
            })
            .collect()
    }

    /// What was typed into each line, for a window that keeps itself as text:
    /// [`GeneratorForm::typed`] reads it back.
    #[must_use]
    pub fn texts(&self) -> Vec<&str> {
        self.lines.iter().map(Line::text).collect()
    }

    /// The option in effect of each choice, for the same.
    #[must_use]
    pub fn chosen_options(&self) -> &[usize] {
        &self.chosen
    }

    /// The choices, in the order they stand.
    #[must_use]
    pub fn choices(&self) -> Vec<Choice> {
        i18n::generator_choices(self.generator)
            .into_iter()
            .enumerate()
            .map(|(at, (label, options))| Choice {
                label: i18n::generator_label(label),
                options,
                chosen: self.chosen_at(at),
            })
            .collect()
    }

    /// The line that stands in the way of a list, if one does.
    fn line_at_fault(&self) -> Option<usize> {
        match self.made.as_ref().err()? {
            FormProblem::Length(problem) => match problem {
                LimitProblem::NoBound => None,
                LimitProblem::MaxOutOfRange => Some(0),
                LimitProblem::MinOutOfRange | LimitProblem::MinAboveMax => Some(1),
                LimitProblem::TooShortFor(_) => Some(usize::from(self.lines[0].is_empty())),
            },
            FormProblem::Number(problem) => match problem {
                NumberProblem::NoBound => None,
                NumberProblem::MinAboveMax => Some(1),
                NumberProblem::StepNotPositive => Some(2),
            },
            FormProblem::Date(problem) => match problem {
                DateProblem::NoBound => None,
                DateProblem::FirstAfterLast => Some(1),
            },
            FormProblem::NumberUnfinished | FormProblem::DayUnfinished => None,
            FormProblem::NoSuchDay(line) => Some(*line),
        }
    }

    pub(crate) fn values(&self) -> &[MadeValue] {
        self.made.as_ref().map_or(&[], |(_, values)| values)
    }

    /// The list: every value with its name, what it is and its side.
    #[must_use]
    pub fn rows(&self) -> Vec<ValueLine> {
        self.values()
            .iter()
            .map(|value| ValueLine {
                name: value_name(value),
                detail: match value {
                    MadeValue::Length(made) => i18n::generator_length(
                        option_at(&Unit::ALL, self.chosen_at(0)),
                        made.length(),
                    ),
                    MadeValue::Number(made) => made.text().to_owned(),
                    MadeValue::Date(made) => made.text().to_owned(),
                },
                side: i18n::made_side(self.generator, value.side()),
                refused: value.side() == Side::Refused,
            })
            .collect()
    }

    /// How many values there are.
    #[must_use]
    pub fn count(&self) -> usize {
        self.values().len()
    }

    /// The row of the value called `id`, when it is one of them.
    #[must_use]
    pub fn row_of(&self, id: &str) -> Option<usize> {
        self.values().iter().position(|value| value.id() == id)
    }

    /// The row the walk starts from, or `None` while the list is empty.
    #[must_use]
    pub fn selected(&self) -> Option<usize> {
        (!self.values().is_empty()).then_some(self.selected)
    }

    /// How many values there are - and of a length limit how much they come to
    /// together, in the words of `nkb boundary`'s own account. Empty while
    /// there are none.
    #[must_use]
    pub fn account(&self) -> String {
        let values = self.values();
        match self.generator {
            _ if values.is_empty() => String::new(),
            Generator::Length => i18n::length_account(values),
            Generator::Number | Generator::Date => i18n::generator_count(values.len()),
        }
    }

    /// What the list says in place of its rows. Empty while it has some.
    #[must_use]
    pub fn empty_text(&self) -> String {
        match self.made {
            Ok(_) => String::new(),
            Err(problem) => i18n::generator_problem(problem),
        }
    }

    /// What the main action hands on, or `None` while the form says no rule -
    /// the action is off then.
    #[must_use]
    pub fn chosen(&self) -> Option<Use> {
        let (rule, values) = self.made.as_ref().ok()?;
        let start = (self.selected > 0)
            .then(|| values.get(self.selected).map(MadeValue::id))
            .flatten();
        Some(Use { rule: *rule, start })
    }
}

/// The option at `at`. The form keeps every place inside its choice, so the
/// first stands in only for one that cannot be.
fn option_at<T: Copy, const N: usize>(options: &[T; N], at: usize) -> T {
    options.get(at).copied().unwrap_or(options[0])
}

/// What a tester would have typed and chosen to say `rule`.
fn typed_for(rule: FieldRule) -> (Vec<String>, Vec<usize>) {
    match rule {
        FieldRule::Length(limit) => {
            let digits = |bound: Option<u32>| bound.map_or_else(String::new, |at| at.to_string());
            (
                vec![digits(limit.max()), digits(limit.min())],
                vec![
                    place_of(&Unit::ALL, limit.unit()),
                    place_of(&Content::ALL, limit.content()),
                ],
            )
        }
        FieldRule::Number(range) => (
            [range.min(), range.max(), range.step()]
                .map(|number| number.map_or_else(String::new, number_text))
                .to_vec(),
            vec![place_of(&Separator::ALL, range.separator())],
        ),
        FieldRule::Date(range) => (
            [range.first(), range.last()]
                .map(|day| day.map_or_else(String::new, day_text))
                .to_vec(),
            vec![place_of(&DateNotation::ALL, range.notation())],
        ),
    }
}

fn place_of<T: PartialEq>(options: &[T], wanted: T) -> usize {
    options
        .iter()
        .position(|option| *option == wanted)
        .unwrap_or(0)
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use nkb_core::boundary::date::parse_day;
    use nkb_core::boundary::{Decimal, values};

    use super::*;
    use crate::query::BACKSPACE;

    const MOST: usize = 0;
    const LEAST: usize = 1;

    fn key(text: &str) -> KeyPress<'_> {
        KeyPress {
            text,
            control: false,
            alt: false,
            meta: false,
        }
    }

    fn empty(generator: Generator) -> GeneratorForm {
        GeneratorForm::new(Opening {
            generator,
            rule: None,
        })
    }

    fn type_in(form: &mut GeneratorForm, line: usize, text: &str) {
        let mut buffer = [0u8; 4];
        for character in text.chars() {
            form.press(line, key(character.encode_utf8(&mut buffer)));
        }
    }

    /// The form of a length with these numbers typed, counted in `unit`.
    fn length(most: &str, least: &str, unit: Unit) -> GeneratorForm {
        let mut form = empty(Generator::Length);
        form.choose(0, place_of(&Unit::ALL, unit));
        type_in(&mut form, MOST, most);
        type_in(&mut form, LEAST, least);
        form
    }

    fn typed(generator: Generator, texts: &[&str]) -> GeneratorForm {
        let mut form = empty(generator);
        for (line, text) in texts.iter().enumerate() {
            type_in(&mut form, line, text);
        }
        form
    }

    fn limit(unit: Unit, min: Option<u32>, max: Option<u32>) -> FieldRule {
        FieldRule::Length(Limit::new(unit, min, max).expect("a limit"))
    }

    fn at_fault(form: &GeneratorForm) -> Vec<bool> {
        form.typed_lines()
            .into_iter()
            .map(|line| line.at_fault)
            .collect()
    }

    fn rule_of(form: &GeneratorForm) -> Option<FieldRule> {
        form.chosen().map(|chosen| chosen.rule)
    }

    #[test]
    fn nothing_typed_is_an_invitation_and_no_fault() {
        for (generator, lines) in [
            (Generator::Length, vec!["At most", "At least"]),
            (Generator::Number, vec!["From", "To", "In steps of"]),
            (Generator::Date, vec!["First day", "Last day"]),
        ] {
            let form = empty(generator);
            assert!(form.rows().is_empty());
            assert_eq!(form.selected(), None);
            assert_eq!(form.chosen(), None);
            assert_eq!(form.account(), "");
            assert!(form.empty_text().starts_with("Type the "));
            let labels: Vec<_> = form.typed_lines().iter().map(|line| line.label).collect();
            assert_eq!(labels, lines);
            assert!(!at_fault(&form).contains(&true));
            assert!(form.choices().iter().all(|choice| choice.chosen == 0));
        }
    }

    /// The list is `nkb boundary`'s own: the same values in the same order
    /// under the same names, with the same account.
    #[test]
    fn digits_make_the_values_the_command_makes() {
        let form = length("50", "", Unit::Bytes);
        let rule = limit(Unit::Bytes, None, Some(50));
        let rows = form.rows();
        let names: Vec<String> = values(rule).iter().map(value_name).collect();
        assert_eq!(
            rows.iter().map(|row| row.name.clone()).collect::<Vec<_>>(),
            names
        );
        assert_eq!(
            rows[0],
            ValueLine {
                name: "Empty value".to_owned(),
                detail: "bytes: 0".to_owned(),
                side: "inside the limit",
                refused: false,
            }
        );
        let over = rows
            .iter()
            .find(|row| row.name == "51 x a")
            .expect("one letter over the limit");
        assert_eq!(over.detail, "bytes: 51");
        assert!(over.refused);
        assert_eq!(over.side, "outside the limit");
        assert_eq!(form.empty_text(), "");
        assert_eq!(
            form.account(),
            "values: 19 \u{b7} code points: 542 \u{b7} bytes: 900"
        );
        assert_eq!(form.chosen(), Some(Use { rule, start: None }));
    }

    #[test]
    fn a_least_alone_and_both_together_are_limits_too() {
        let least = length("", "8", Unit::Graphemes);
        assert_eq!(rule_of(&least), Some(limit(Unit::Graphemes, Some(8), None)));
        let both = length("50", "8", Unit::CodePoints);
        assert_eq!(
            rule_of(&both),
            Some(limit(Unit::CodePoints, Some(8), Some(50)))
        );
        assert!(both.rows().len() > least.rows().len());
    }

    /// A range of numbers as a Polish form states it: the comma typed and
    /// shown, and the values written with it.
    #[test]
    fn a_range_of_numbers_is_typed_and_listed_the_way_the_field_writes_it() {
        let mut form = typed(Generator::Number, &["0,01", "1000"]);
        let number = |text: &str| Decimal::parse(text).ok();
        let rule = |separator| {
            let range = NumberRange::new(number("0.01"), number("1000"), None, separator);
            Some(FieldRule::Number(range.expect("a range")))
        };
        assert_eq!(rule_of(&form), rule(Separator::Dot));
        assert_eq!(form.typed_lines()[0].text, "0.01");
        assert!(form.choose(0, 1));
        assert_eq!(rule_of(&form), rule(Separator::Comma));
        assert_eq!(form.typed_lines()[0].text, "0,01");
        let rows = form.rows();
        let named = |name: &str| {
            rows.iter()
                .find(|row| row.name == name)
                .unwrap_or_else(|| panic!("no value called {name}"))
        };
        assert_eq!(named("The least").detail, "0,01");
        assert_eq!(named("The least").side, "allowed");
        assert_eq!(named("Just over the most").side, "not allowed");
        assert_eq!(named("Empty value").side, "depends on the field");
        assert_eq!(form.account(), format!("values: {}", rows.len()));
        type_in(&mut form, 2, "0,5");
        assert!(matches!(
            rule_of(&form),
            Some(FieldRule::Number(range)) if range.step() == number("0.5")
        ));
    }

    #[test]
    fn a_range_of_days_is_typed_as_digits_and_listed_the_way_the_field_writes_it() {
        let mut form = typed(Generator::Date, &["20260101", "2026-12-31"]);
        assert_eq!(form.typed_lines()[0].text, "2026-01-01");
        assert!(form.choose(0, 1));
        let range = DateRange::new(
            parse_day("2026-01-01"),
            parse_day("2026-12-31"),
            DateNotation::Dotted,
        )
        .expect("a range");
        assert_eq!(rule_of(&form), Some(FieldRule::Date(range)));
        let rows = form.rows();
        let last = rows
            .iter()
            .find(|row| row.name == "The last day")
            .expect("the last day");
        assert_eq!(last.detail, "31.12.2026");
        assert_eq!(
            form.typed_lines()[1].text,
            "2026-12-31",
            "the line keeps the one notation nobody reads two ways"
        );
    }

    #[test]
    fn a_press_goes_to_its_line_and_no_other() {
        let mut form = empty(Generator::Length);
        for other in [
            "a", "-", ".", " ", "\t", "\n", "\u{1b}", "\u{F700}", "", "12",
        ] {
            assert_eq!(form.press(MOST, key(other)), Pressed::NotOurs, "{other:?}");
        }
        // An Arabic-Indic five is a digit to Unicode and not one of these.
        assert_eq!(form.press(MOST, key("\u{0665}")), Pressed::NotOurs);
        let with_control = KeyPress {
            control: true,
            ..key("5")
        };
        assert_eq!(form.press(MOST, with_control), Pressed::NotOurs);
        assert_eq!(form.texts(), ["", ""]);

        assert_eq!(form.press(MOST, key("5")), Pressed::Changed);
        assert_eq!(form.press(MOST, key("0")), Pressed::Changed);
        assert_eq!(form.texts(), ["50", ""], "the other number moved");
        assert_eq!(form.press(MOST, key(BACKSPACE)), Pressed::Changed);
        assert_eq!(form.press(MOST, key(BACKSPACE)), Pressed::Changed);
        assert_eq!(form.press(MOST, key(BACKSPACE)), Pressed::Unchanged);
        assert_eq!(form.chosen(), None);
        assert_eq!(form.press(2, key("5")), Pressed::NotOurs, "no third line");
    }

    #[test]
    fn the_line_at_fault_is_named_and_the_action_is_off() {
        let cases = [
            (length("100001", "", Unit::Graphemes), vec![true, false]),
            (length("0", "", Unit::Graphemes), vec![true, false]),
            (length("", "999999", Unit::Graphemes), vec![false, true]),
            (length("8", "50", Unit::Graphemes), vec![false, true]),
            (
                typed(Generator::Number, &["5", "1"]),
                vec![false, true, false],
            ),
            (
                typed(Generator::Number, &["1", "5", "0"]),
                vec![false, false, true],
            ),
            (
                typed(Generator::Date, &["20261231", "20260101"]),
                vec![false, true],
            ),
            (typed(Generator::Date, &["20260230"]), vec![true, false]),
            // Not finished is no fault: the next digit may finish it.
            (typed(Generator::Number, &["-"]), vec![false, false, false]),
            (
                typed(Generator::Date, &["20260101", "2026"]),
                vec![false, false],
            ),
        ];
        for (form, faults) in cases {
            assert_eq!(at_fault(&form), faults, "{:?}", form.texts());
            assert_eq!(form.chosen(), None);
            assert!(form.rows().is_empty());
            assert_eq!(form.account(), "");
            assert!(form.empty_text().ends_with('.'));
        }
    }

    /// An address has a shortest length, and a limit under it says so at the
    /// number that would have to change.
    #[test]
    fn a_limit_too_short_for_an_address_says_how_long_one_is() {
        let mut form = length("10", "", Unit::Graphemes);
        assert!(form.choose(1, 1));
        assert_eq!(at_fault(&form), [true, false]);
        assert!(form.empty_text().contains("13"));
        type_in(&mut form, MOST, "0");
        assert!(rule_of(&form).is_some());
        assert!(
            form.rows()
                .iter()
                .any(|row| row.name == "E-mail address of 100")
        );
    }

    #[test]
    fn a_choice_steps_along_its_options_and_stops_at_its_ends() {
        let mut form = length("50", "", Unit::Graphemes);
        assert!(!form.step(0, false), "stepped before the first unit");
        assert!(!form.choose(0, 0), "the unit in effect is no change");
        assert!(form.step(0, true));
        assert_eq!(form.choices()[0].chosen, 1);
        assert_eq!(form.rows()[1].detail, "code points: 49");
        assert!(form.choose(0, 3));
        assert!(!form.step(0, true), "stepped past the last unit");
        assert!(!form.choose(0, 4), "there is no fifth unit");
        assert!(!form.choose(2, 0), "there is no third choice");
        assert!(form.step(1, true));
        assert_eq!(form.chosen_options(), [3, 1]);
    }

    #[test]
    fn the_start_moves_within_the_list_and_goes_back_to_the_top_with_a_new_one() {
        let mut form = length("50", "", Unit::Graphemes);
        let count = form.rows().len();
        assert_eq!(form.selected(), Some(0));
        form.previous();
        assert_eq!(form.selected(), Some(0), "moved above the first");
        form.next();
        form.next();
        assert_eq!(form.selected(), Some(2));
        let rule = limit(Unit::Graphemes, None, Some(50));
        assert_eq!(
            form.chosen(),
            Some(Use {
                rule,
                start: Some(values(rule)[2].id()),
            })
        );
        form.select(count);
        assert_eq!(form.selected(), Some(2), "a row the list does not have");
        form.select(count - 1);
        form.next();
        assert_eq!(form.selected(), Some(count - 1), "moved below the last");

        type_in(&mut form, MOST, "0");
        assert_eq!(form.selected(), Some(0), "the start outlived its list");
        form.next();
        form.choose(0, 3);
        assert_eq!(form.selected(), Some(0));
    }

    /// The window opens on the rule it is given, whichever it is, and hands
    /// back the same one - also when it kept itself as text in between.
    #[test]
    fn it_opens_on_the_rule_it_is_given_and_gives_it_back() {
        let number = |text: &str| Decimal::parse(text).ok();
        let mut rules = vec![limit(Unit::Utf16, Some(8), Some(50))];
        for content in Content::ALL {
            let of = Limit::new(Unit::Bytes, None, Some(300))
                .and_then(|limit| limit.of_content(content))
                .expect("a limit");
            rules.push(FieldRule::Length(of));
        }
        for separator in Separator::ALL {
            let range = NumberRange::new(
                number("-1.50"),
                number("99999999999999999999.25"),
                number("0.0000000001"),
                separator,
            );
            rules.push(FieldRule::Number(range.expect("a range")));
        }
        for notation in DateNotation::ALL {
            let range = DateRange::new(parse_day("2024-02-29"), None, notation);
            rules.push(FieldRule::Date(range.expect("a range")));
        }
        for rule in rules {
            let form = GeneratorForm::new(Opening {
                generator: Generator::of(rule),
                rule: Some(rule),
            });
            assert_eq!(rule_of(&form), Some(rule));
            let again =
                GeneratorForm::typed(form.generator(), &form.texts(), form.chosen_options());
            assert_eq!(rule_of(&again), Some(rule), "lost as text");
        }
    }

    /// What a panel hands back is a text of its own making, and still nothing
    /// in it may fail: too many lines, options that are none, any characters.
    #[test]
    fn a_form_read_from_anything_is_a_form() {
        let odd = [
            "\u{0665}",
            "9".repeat(400).leak() as &str,
            "--..//",
            "2026-13-99",
        ];
        for generator in Generator::ALL {
            for first in odd {
                for second in odd {
                    let form = GeneratorForm::typed(
                        generator,
                        &[first, second, first, second],
                        &[usize::MAX, 7, 1],
                    );
                    assert_eq!(form.texts().len(), lines_of(generator).len());
                    assert_eq!(form.chosen_options().len(), choices_of(generator).len());
                    let _ = (form.rows(), form.account(), form.empty_text());
                }
            }
        }
    }

    /// The largest limit in the unit that makes the largest values: the list
    /// is made from recipes, so this is arithmetic and not megabytes of text.
    #[test]
    fn the_largest_limit_is_listed_without_building_a_value() {
        let started = std::time::Instant::now();
        let form = length("100000", "1", Unit::Graphemes);
        assert!(!form.rows().is_empty());
        assert!(form.account().starts_with("values: "));
        assert!(
            started.elapsed() < std::time::Duration::from_secs(1),
            "took {:?}",
            started.elapsed()
        );
    }
}
