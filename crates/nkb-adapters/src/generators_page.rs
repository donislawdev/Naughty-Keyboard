//! The page of the generators: which of them is shown, what is typed into its
//! form and what comes of it, with no window (`D228`).
//!
//! The form itself is `generator_form`, which the extension walks too. This file
//! adds what a page of the main window has around it: the list of generators
//! with its search, one form for each of them - what is typed into one stays
//! there while a person looks at another - and what the shortcuts work with now.

use nkb_core::boundary::{FieldRule, Fill, Generator, MadeValue, Recipe};

use crate::generator_form::{GeneratorForm, Opening, Use};
use crate::i18n::{self, GeneratorsLabel, generators_label};
use crate::page::{Changed, Head, Step};
use crate::query::{KeyPress, Pressed};
use crate::side_list::{Icon, Line};
use crate::thing_list::{Group, Thing, ThingList};

/// What the shortcuts work with, as far as this page shows it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Now {
    /// The rule the values in use were made for, and the one of them the next
    /// press types - none at the end, or while a pack is in use.
    pub rule: Option<FieldRule>,
    pub next: Option<String>,
    /// The shortcut that types the next value, as this system writes it.
    pub keys: Option<String>,
}

/// One question of the form: a line to type into, or a choice.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Field {
    pub name: String,
    /// What is typed. Empty for a choice.
    pub text: String,
    /// In place of a text, what an empty line means.
    pub hint: String,
    /// What is typed here stands in the way of a list.
    pub at_fault: bool,
    /// What a choice is between. Empty for a line to type into.
    pub options: Vec<String>,
    pub chosen: usize,
    /// What a person has to know to answer, or empty.
    pub note: String,
}

/// One value of the set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MadeLine {
    pub name: String,
    /// How long it is, or the text itself of a number or a day.
    pub what: String,
    /// What a field that keeps to the rule does with it.
    pub side: &'static str,
    /// The two in one line, for a list with no room for columns.
    pub both: String,
    pub refused: bool,
    /// The shortcut types this one next.
    pub next: bool,
}

/// The page.
#[derive(Debug, Clone)]
pub struct GeneratorsPage {
    list: ThingList,
    /// One for each of [`Generator::ALL`], in that order.
    forms: Vec<GeneratorForm>,
    now: Now,
}

impl GeneratorsPage {
    /// The page opens on the rule in use, to change from there, or on the first
    /// generator with nothing typed.
    #[must_use]
    pub fn new(now: Now) -> Self {
        let in_use = now.rule.map(Generator::of);
        let forms = Generator::ALL.map(|generator| {
            let rule = now.rule.filter(|_| in_use == Some(generator));
            GeneratorForm::new(Opening { generator, rule })
        });
        let shown = in_use.map_or(0, place_of);
        Self {
            list: ThingList::new(groups(), shown),
            forms: forms.into(),
            now,
        }
    }

    fn form(&self) -> &GeneratorForm {
        &self.forms[self.list.chosen()]
    }

    fn form_mut(&mut self) -> &mut GeneratorForm {
        &mut self.forms[self.list.chosen()]
    }

    // The list, with the search over it.

    /// A key press for the search. The answer says whether it was one, and what
    /// changed.
    pub fn press(&mut self, press: KeyPress<'_>) -> (bool, Changed) {
        self.list.press(press)
    }

    /// Clears the search. The answer says whether there was one.
    pub fn wipe(&mut self) -> bool {
        self.list.wipe()
    }

    /// A click on a line of the list.
    pub fn pick(&mut self, row: usize) -> Changed {
        self.list.pick(row)
    }

    /// Moves in the list.
    pub fn step(&mut self, step: Step) -> Changed {
        self.list.step(step)
    }

    /// Enter in the list: `None` when it goes to the form that is shown.
    pub fn enter(&mut self) -> Option<Changed> {
        self.list.enter()
    }

    // The form.

    /// A key press in the line `field` of the form. The answer says whether it
    /// was the line's, and what changed.
    pub fn typed(&mut self, field: usize, press: KeyPress<'_>) -> (bool, Changed) {
        match self.form_mut().press(field, press) {
            Pressed::NotOurs => (false, Changed::NOTHING),
            Pressed::Unchanged => (true, Changed::NOTHING),
            Pressed::Changed => (true, Changed::VALUE),
        }
    }

    /// Takes the option at `option` of the question at `field`.
    pub fn choose(&mut self, field: usize, option: usize) -> Changed {
        let lines = self.form().texts().len();
        let took = field
            .checked_sub(lines)
            .is_some_and(|choice| self.form_mut().choose(choice, option));
        if took {
            Changed::VALUE
        } else {
            Changed::NOTHING
        }
    }

    /// Starts from the value at `row` - a click on it.
    pub fn start_at(&mut self, row: usize) -> Changed {
        let before = self.start();
        self.form_mut().select(row);
        if self.start() == before {
            Changed::NOTHING
        } else {
            Changed::VALUE
        }
    }

    /// Moves the value the set starts from.
    pub fn step_start(&mut self, step: Step) -> Changed {
        let Some(last) = self.made_count().checked_sub(1) else {
            return Changed::NOTHING;
        };
        self.start_at(step.from(self.start().unwrap_or(0), last))
    }

    /// What the button hands to the shortcut, or `None` while there are no
    /// values.
    #[must_use]
    pub fn chosen(&self) -> Option<Use> {
        self.form().chosen()
    }

    // From outside.

    /// The shortcuts work with something else now, or went on to another value.
    pub fn told(&mut self, now: Now) -> Changed {
        if now == self.now {
            return Changed::NOTHING;
        }
        let list = now.rule.map(Generator::of) != self.now.rule.map(Generator::of);
        self.now = now;
        Changed {
            list,
            ..Changed::VALUE
        }
    }

    /// The windows speak another language now.
    pub fn reword(&mut self) -> Changed {
        self.list.reword(groups());
        Changed::ALL
    }

    // What the window draws.

    #[must_use]
    pub fn list(&self) -> &ThingList {
        &self.list
    }

    #[must_use]
    pub fn lines(&self) -> Vec<Line> {
        self.list
            .lines(self.now.rule.map(|rule| place_of(Generator::of(rule))))
    }

    #[must_use]
    pub fn head(&self) -> Head {
        let generator = self.form().generator();
        Head {
            name: i18n::generator_heading(generator).to_owned(),
            about: i18n::generator_detail(generator, false).to_owned(),
            count: match self.made_count() {
                0 => String::new(),
                values => i18n::generator_count(values),
            },
            ..Head::default()
        }
    }

    /// The questions, the lines before the choices.
    #[must_use]
    pub fn fields(&self) -> Vec<Field> {
        let form = self.form();
        let lines = form.typed_lines().into_iter().enumerate();
        let lines = lines.map(|(at, line)| Field {
            name: line.label.to_owned(),
            text: line.text,
            hint: hint(form.generator(), at).to_owned(),
            at_fault: line.at_fault,
            ..Field::default()
        });
        let choices = form.choices().into_iter().enumerate();
        let choices = choices.map(|(at, choice)| Field {
            name: choice.label.to_owned(),
            options: choice.options,
            chosen: choice.chosen,
            note: note(form.generator(), at).to_owned(),
            ..Field::default()
        });
        lines.chain(choices).collect()
    }

    /// The values, the one the shortcut types next marked where they are the
    /// ones in use.
    #[must_use]
    pub fn made(&self) -> Vec<MadeLine> {
        let form = self.form();
        let next = self.next_row();
        let rows = form.rows().into_iter().zip(form.values()).enumerate();
        rows.map(|(at, (row, value))| {
            let nothing = nothing_typed(value);
            MadeLine {
                both: beside(row.side, nothing.unwrap_or(&row.detail)),
                name: with_sign(row.name, value),
                what: match value {
                    MadeValue::Length(made) => {
                        beside(&made.length().to_string(), nothing.unwrap_or_default())
                    }
                    _ => nothing.map_or(row.detail, str::to_owned),
                },
                side: row.side,
                refused: row.refused,
                next: next == Some(at),
            }
        })
        .collect()
    }

    /// The value the shortcut types next, where these are the ones in use.
    fn next_row(&self) -> Option<usize> {
        let next = self.now.next.as_deref()?;
        self.form().row_of(next).filter(|_| self.is_in_use())
    }

    fn made_count(&self) -> usize {
        self.form().count()
    }

    /// The form says the rule the values in use were made for.
    fn is_in_use(&self) -> bool {
        let chosen = self.chosen().map(|chosen| chosen.rule);
        chosen.is_some() && chosen == self.now.rule
    }

    /// The value the set starts from.
    #[must_use]
    pub fn start(&self) -> Option<usize> {
        self.form().selected()
    }

    /// The next press types the value the set starts from, so the button has
    /// nothing left to do.
    #[must_use]
    pub fn is_ready(&self) -> bool {
        self.next_row().is_some() && self.next_row() == self.start()
    }

    /// Beside the button: what a press of it does, or why there is nothing to
    /// press it for. In its place once it is done, what to do then.
    #[must_use]
    pub fn said(&self) -> String {
        if self.made_count() == 0 {
            return self.form().empty_text();
        }
        i18n::made_order(self.is_ready(), self.now.keys.as_deref())
    }

    /// What a person has to know to read the list: what a counterstring is,
    /// where it has one. Empty where it has none.
    #[must_use]
    pub fn aside(&self) -> &'static str {
        if self.form().values().iter().any(counts_itself) {
            generators_label(GeneratorsLabel::Counterstring)
        } else {
            ""
        }
    }

    /// What stands over the second column of the values: what a length is
    /// counted in, and of a number or a day that this is what is typed.
    #[must_use]
    pub fn column(&self) -> String {
        let form = self.form();
        let units = form.choices().into_iter().next();
        units
            .filter(|_| form.generator() == Generator::Length)
            .and_then(|unit| unit.options.into_iter().nth(unit.chosen))
            .unwrap_or_else(|| generators_label(GeneratorsLabel::Typed).to_owned())
    }
}

/// Of a value with no character in it, the words for that.
fn nothing_typed(value: &MadeValue) -> Option<&'static str> {
    (value.sizes().code_points == 0).then(|| generators_label(GeneratorsLabel::NothingTyped))
}

fn counts_itself(value: &MadeValue) -> bool {
    matches!(value, MadeValue::Length(made) if made.fill() == Some(Fill::Counterstring))
}

/// The name of a value, and after it the character that the name has only as a
/// code: the name goes into tickets and is ASCII there.
fn with_sign(name: String, value: &MadeValue) -> String {
    let MadeValue::Length(value) = value else {
        return name;
    };
    match value.recipe() {
        Recipe::Repeated { character, .. } | Recipe::Url { character, .. }
            if !character.is_ascii() =>
        {
            format!("{name} ({character})")
        }
        _ => name,
    }
}

/// Two short texts in one line, or the one of them there is.
fn beside(first: &str, second: &str) -> String {
    let both = [first, second].into_iter().filter(|text| !text.is_empty());
    both.collect::<Vec<_>>().join(" \u{b7} ")
}

/// The place of `generator` in the list and among the forms.
fn place_of(generator: Generator) -> usize {
    Generator::ALL
        .iter()
        .position(|one| *one == generator)
        .unwrap_or(0)
}

/// The list as a table. A generator added to the core stands here by itself, in
/// the only group there is so far.
fn groups() -> Vec<Group> {
    vec![Group {
        name: generators_label(GeneratorsLabel::Limits).to_owned(),
        icon: Icon::Ruler,
        things: Generator::ALL
            .into_iter()
            .map(|generator| Thing {
                name: i18n::generator_heading(generator).to_owned(),
                about: i18n::generator_finds(generator).to_owned(),
                ..Thing::default()
            })
            .collect(),
    }]
}

/// What the line at `at` means while nothing is typed in it. A bound left empty
/// is no bound, and a step left empty is one the field does not state.
fn hint(generator: Generator, at: usize) -> &'static str {
    match (generator, at) {
        (Generator::Number, 2) => generators_label(GeneratorsLabel::NotStated),
        _ => generators_label(GeneratorsLabel::NoLimit),
    }
}

/// What a person has to know to answer the choice at `at`.
fn note(generator: Generator, at: usize) -> &'static str {
    match (generator, at) {
        (Generator::Length, 0) => generators_label(GeneratorsLabel::UnitNote),
        _ => "",
    }
}

#[cfg(test)]
mod tests;
